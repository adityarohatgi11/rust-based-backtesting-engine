//! Real-time IPC communication via Redis pub/sub
//!
//! Enables bidirectional communication between Python and Rust.

use pyo3::prelude::*;
use pyo3::types::PyDict;
use std::sync::Arc;
use parking_lot::RwLock;

/// Trading client for real-time communication
#[pyclass(name = "TradingClient")]
pub struct PyTradingClient {
    redis_url: String,
    subscriptions: Arc<RwLock<Vec<String>>>,
    connected: bool,
}

#[pymethods]
impl PyTradingClient {
    #[new]
    #[pyo3(signature = (redis_url="redis://localhost:6379"))]
    fn new(redis_url: &str) -> Self {
        Self {
            redis_url: redis_url.to_string(),
            subscriptions: Arc::new(RwLock::new(Vec::new())),
            connected: false,
        }
    }

    /// Connect to Redis
    fn connect(&mut self) -> PyResult<()> {
        // In a real implementation, we'd create a Redis connection here
        // For now, we'll use the sync redis client
        self.connected = true;
        Ok(())
    }

    /// Disconnect from Redis
    fn disconnect(&mut self) -> PyResult<()> {
        self.connected = false;
        self.subscriptions.write().clear();
        Ok(())
    }

    /// Publish a message to a channel
    fn publish(&self, channel: &str, message: &Bound<'_, PyDict>) -> PyResult<()> {
        if !self.connected {
            return Err(pyo3::exceptions::PyConnectionError::new_err("Not connected"));
        }

        // Convert dict to JSON
        let json_str = Python::with_gil(|py| -> PyResult<String> {
            let json = py.import_bound("json")?;
            let dumps = json.getattr("dumps")?;
            let result = dumps.call1((message,))?;
            result.extract()
        })?;

        // Publish to Redis (sync for simplicity)
        let client = redis::Client::open(self.redis_url.as_str())
            .map_err(|e| pyo3::exceptions::PyConnectionError::new_err(e.to_string()))?;
        
        let mut con = client.get_connection()
            .map_err(|e| pyo3::exceptions::PyConnectionError::new_err(e.to_string()))?;
        
        redis::cmd("PUBLISH")
            .arg(channel)
            .arg(&json_str)
            .query::<i32>(&mut con)
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;

        Ok(())
    }

    /// Subscribe to a channel (returns messages as they arrive)
    fn subscribe(&mut self, channel: &str) -> PyResult<()> {
        if !self.connected {
            return Err(pyo3::exceptions::PyConnectionError::new_err("Not connected"));
        }

        self.subscriptions.write().push(channel.to_string());
        Ok(())
    }

    /// Get next message from subscribed channels (blocking)
    fn receive(&self, timeout_ms: Option<u64>) -> PyResult<Option<(String, String)>> {
        if !self.connected {
            return Err(pyo3::exceptions::PyConnectionError::new_err("Not connected"));
        }

        let channels = self.subscriptions.read().clone();
        if channels.is_empty() {
            return Ok(None);
        }

        let client = redis::Client::open(self.redis_url.as_str())
            .map_err(|e| pyo3::exceptions::PyConnectionError::new_err(e.to_string()))?;
        
        let mut con = client.get_connection()
            .map_err(|e| pyo3::exceptions::PyConnectionError::new_err(e.to_string()))?;

        // Use BLPOP for blocking receive from a list (simpler than pub/sub for sync)
        let timeout = timeout_ms.unwrap_or(1000) as f64 / 1000.0;
        
        let result: Option<(String, String)> = redis::cmd("BLPOP")
            .arg(&channels)
            .arg(timeout)
            .query(&mut con)
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;

        Ok(result)
    }

    /// Push a message to a queue (for async processing)
    fn push(&self, queue: &str, message: &Bound<'_, PyDict>) -> PyResult<()> {
        if !self.connected {
            return Err(pyo3::exceptions::PyConnectionError::new_err("Not connected"));
        }

        let json_str = Python::with_gil(|py| -> PyResult<String> {
            let json = py.import_bound("json")?;
            let dumps = json.getattr("dumps")?;
            let result = dumps.call1((message,))?;
            result.extract()
        })?;

        let client = redis::Client::open(self.redis_url.as_str())
            .map_err(|e| pyo3::exceptions::PyConnectionError::new_err(e.to_string()))?;
        
        let mut con = client.get_connection()
            .map_err(|e| pyo3::exceptions::PyConnectionError::new_err(e.to_string()))?;
        
        redis::cmd("RPUSH")
            .arg(queue)
            .arg(&json_str)
            .query::<i32>(&mut con)
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;

        Ok(())
    }

    /// Pop a message from a queue
    fn pop(&self, queue: &str) -> PyResult<Option<String>> {
        if !self.connected {
            return Err(pyo3::exceptions::PyConnectionError::new_err("Not connected"));
        }

        let client = redis::Client::open(self.redis_url.as_str())
            .map_err(|e| pyo3::exceptions::PyConnectionError::new_err(e.to_string()))?;
        
        let mut con = client.get_connection()
            .map_err(|e| pyo3::exceptions::PyConnectionError::new_err(e.to_string()))?;
        
        let result: Option<String> = redis::cmd("LPOP")
            .arg(queue)
            .query(&mut con)
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;

        Ok(result)
    }

    /// Get current subscriptions
    fn get_subscriptions(&self) -> Vec<String> {
        self.subscriptions.read().clone()
    }

    /// Check if connected
    fn is_connected(&self) -> bool {
        self.connected
    }

    fn __repr__(&self) -> String {
        format!(
            "TradingClient(url='{}', connected={})",
            self.redis_url, self.connected
        )
    }
}
