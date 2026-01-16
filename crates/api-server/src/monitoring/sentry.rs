//! Sentry error monitoring integration

use sentry::{ClientOptions, Hub, IntoDsn};
use std::borrow::Cow;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

/// Sentry configuration
#[derive(Debug, Clone)]
pub struct SentryConfig {
    pub dsn: String,
    pub environment: String,
    pub release: String,
    pub sample_rate: f32,
    pub traces_sample_rate: f32,
}

impl SentryConfig {
    /// Load configuration from environment variables
    pub fn from_env() -> Option<Self> {
        let dsn = std::env::var("SENTRY_DSN").ok()?;
        
        Some(Self {
            dsn,
            environment: std::env::var("SENTRY_ENVIRONMENT")
                .unwrap_or_else(|_| "development".to_string()),
            release: std::env::var("SENTRY_RELEASE")
                .unwrap_or_else(|_| env!("CARGO_PKG_VERSION").to_string()),
            sample_rate: std::env::var("SENTRY_SAMPLE_RATE")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(1.0),
            traces_sample_rate: std::env::var("SENTRY_TRACES_SAMPLE_RATE")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(0.1),
        })
    }
}

/// Initialize Sentry SDK
pub fn init_sentry(config: SentryConfig) -> sentry::ClientInitGuard {
    let options = ClientOptions {
        dsn: config.dsn.into_dsn().expect("Invalid Sentry DSN"),
        environment: Some(Cow::Owned(config.environment)),
        release: Some(Cow::Owned(config.release)),
        sample_rate: config.sample_rate,
        traces_sample_rate: config.traces_sample_rate,
        attach_stacktrace: true,
        send_default_pii: false, // Don't send PII by default
        ..Default::default()
    };

    sentry::init(options)
}

/// Initialize logging with Sentry integration
pub fn init_logging_with_sentry() {
    let sentry_layer = sentry_tracing::layer();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .with(sentry_layer)
        .init();
}

/// Capture a message to Sentry
pub fn capture_message(message: &str, level: sentry::Level) {
    sentry::capture_message(message, level);
}

/// Capture an error to Sentry
pub fn capture_error<E: std::error::Error + ?Sized>(error: &E) {
    sentry::capture_error(error);
}

/// Set user context for the current scope
pub fn set_user(user_id: Option<String>, email: Option<String>) {
    sentry::configure_scope(|scope| {
        scope.set_user(Some(sentry::User {
            id: user_id,
            email,
            ..Default::default()
        }));
    });
}

/// Clear user context
pub fn clear_user() {
    sentry::configure_scope(|scope| {
        scope.set_user(None);
    });
}

/// Add breadcrumb for debugging
pub fn add_breadcrumb(category: &str, message: &str) {
    sentry::add_breadcrumb(sentry::Breadcrumb {
        category: Some(category.to_string()),
        message: Some(message.to_string()),
        ..Default::default()
    });
}

/// Set tag for the current scope
pub fn set_tag(key: &str, value: &str) {
    sentry::configure_scope(|scope| {
        scope.set_tag(key, value);
    });
}

/// Set extra context for the current scope
pub fn set_extra(key: &str, value: serde_json::Value) {
    sentry::configure_scope(|scope| {
        scope.set_extra(key, value);
    });
}

/// Wrap async operations with Sentry span
#[macro_export]
macro_rules! sentry_span {
    ($name:expr, $op:expr, $body:block) => {{
        let _span = sentry::start_transaction(sentry::TransactionContext::new($name, $op));
        let result = $body;
        _span.finish();
        result
    }};
}

/// Error reporting middleware for Axum
pub async fn error_reporting_middleware(
    request: axum::http::Request<axum::body::Body>,
    next: axum::middleware::Next,
) -> axum::response::Response {
    // Add request info to Sentry scope
    sentry::configure_scope(|scope| {
        scope.set_extra("request_path", request.uri().path().into());
        scope.set_extra("request_method", request.method().to_string().into());
    });

    let response = next.run(request).await;

    // Capture 5xx errors
    if response.status().is_server_error() {
        sentry::capture_message(
            &format!("HTTP {} error", response.status().as_u16()),
            sentry::Level::Error,
        );
    }

    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_defaults() {
        std::env::set_var("SENTRY_DSN", "https://test@sentry.io/123");
        let config = SentryConfig::from_env().unwrap();
        
        assert_eq!(config.environment, "development");
        assert_eq!(config.sample_rate, 1.0);
        
        std::env::remove_var("SENTRY_DSN");
    }
}
