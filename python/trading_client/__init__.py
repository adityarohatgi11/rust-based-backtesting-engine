"""
Trading Engine Python Client Library

Provides a high-level interface for interacting with the Rust trading engine
via Redis pub/sub for real-time communication.

Usage:
    from trading_client import TradingClient
    
    client = TradingClient()
    client.connect()
    
    # Subscribe to market data
    client.subscribe("market_data", callback=on_price_update)
    
    # Publish orders
    client.publish("orders", {"symbol": "AAPL", "side": "BUY", "quantity": 100})
"""

import json
import redis
import threading
from typing import Callable, Dict, Any, Optional, List
from dataclasses import dataclass
from datetime import datetime


@dataclass
class MarketData:
    """Market data update."""
    symbol: str
    price: float
    bid: float
    ask: float
    volume: float
    timestamp: datetime


@dataclass
class OrderUpdate:
    """Order status update."""
    order_id: str
    symbol: str
    status: str  # "pending", "filled", "cancelled"
    filled_quantity: float
    filled_price: Optional[float]


class TradingClient:
    """
    Client for real-time communication with the trading engine.
    
    Uses Redis pub/sub for bidirectional messaging.
    """
    
    CHANNELS = {
        "market_data": "trading:market_data",
        "orders": "trading:orders",
        "trades": "trading:trades",
        "signals": "trading:signals",
        "portfolio": "trading:portfolio",
    }
    
    def __init__(self, redis_url: str = "redis://localhost:6379"):
        """
        Initialize the trading client.
        
        Args:
            redis_url: Redis connection URL
        """
        self.redis_url = redis_url
        self.redis: Optional[redis.Redis] = None
        self.pubsub: Optional[redis.client.PubSub] = None
        self._callbacks: Dict[str, List[Callable]] = {}
        self._listener_thread: Optional[threading.Thread] = None
        self._running = False
        
    def connect(self) -> None:
        """Connect to Redis."""
        self.redis = redis.from_url(self.redis_url)
        self.pubsub = self.redis.pubsub()
        print(f"Connected to {self.redis_url}")
        
    def disconnect(self) -> None:
        """Disconnect from Redis."""
        self._running = False
        if self._listener_thread:
            self._listener_thread.join(timeout=1.0)
        if self.pubsub:
            self.pubsub.close()
        if self.redis:
            self.redis.close()
        print("Disconnected")
        
    def subscribe(self, channel: str, callback: Callable[[Dict[str, Any]], None]) -> None:
        """
        Subscribe to a channel with a callback.
        
        Args:
            channel: Channel name (market_data, orders, trades, signals, portfolio)
            callback: Function to call when message received
        """
        if channel not in self.CHANNELS:
            raise ValueError(f"Unknown channel: {channel}. Available: {list(self.CHANNELS.keys())}")
        
        redis_channel = self.CHANNELS[channel]
        
        if channel not in self._callbacks:
            self._callbacks[channel] = []
        self._callbacks[channel].append(callback)
        
        self.pubsub.subscribe(redis_channel)
        print(f"Subscribed to {channel}")
        
    def unsubscribe(self, channel: str) -> None:
        """Unsubscribe from a channel."""
        if channel in self.CHANNELS:
            self.pubsub.unsubscribe(self.CHANNELS[channel])
            self._callbacks.pop(channel, None)
            print(f"Unsubscribed from {channel}")
            
    def publish(self, channel: str, message: Dict[str, Any]) -> int:
        """
        Publish a message to a channel.
        
        Args:
            channel: Channel name
            message: Message dictionary
            
        Returns:
            Number of subscribers that received the message
        """
        if channel not in self.CHANNELS:
            raise ValueError(f"Unknown channel: {channel}")
            
        redis_channel = self.CHANNELS[channel]
        json_msg = json.dumps(message)
        return self.redis.publish(redis_channel, json_msg)
    
    def start_listening(self) -> None:
        """Start listening for messages in a background thread."""
        self._running = True
        self._listener_thread = threading.Thread(target=self._listen_loop, daemon=True)
        self._listener_thread.start()
        print("Started listening for messages")
        
    def _listen_loop(self) -> None:
        """Background message processing loop."""
        while self._running:
            try:
                message = self.pubsub.get_message(timeout=1.0)
                if message and message["type"] == "message":
                    channel = message["channel"].decode()
                    data = json.loads(message["data"])
                    
                    # Find matching callbacks
                    for name, redis_ch in self.CHANNELS.items():
                        if redis_ch == channel and name in self._callbacks:
                            for callback in self._callbacks[name]:
                                try:
                                    callback(data)
                                except Exception as e:
                                    print(f"Callback error: {e}")
            except Exception as e:
                if self._running:
                    print(f"Listener error: {e}")
                    
    # Convenience methods for common operations
    
    def submit_order(
        self,
        symbol: str,
        side: str,
        quantity: float,
        order_type: str = "market",
        limit_price: Optional[float] = None,
    ) -> str:
        """
        Submit a trading order.
        
        Args:
            symbol: Stock/crypto symbol
            side: "buy" or "sell"
            quantity: Order quantity
            order_type: "market" or "limit"
            limit_price: Required for limit orders
            
        Returns:
            Order ID (client-generated)
        """
        import uuid
        order_id = str(uuid.uuid4())
        
        order = {
            "order_id": order_id,
            "symbol": symbol,
            "side": side.lower(),
            "quantity": quantity,
            "order_type": order_type.lower(),
            "limit_price": limit_price,
            "timestamp": datetime.now().isoformat(),
        }
        
        self.publish("orders", order)
        return order_id
    
    def cancel_order(self, order_id: str) -> None:
        """Cancel an order."""
        self.publish("orders", {
            "action": "cancel",
            "order_id": order_id,
            "timestamp": datetime.now().isoformat(),
        })
        
    def send_signal(self, symbol: str, signal: str, confidence: float = 1.0) -> None:
        """
        Send a trading signal.
        
        Args:
            symbol: Symbol the signal is for
            signal: "BUY", "SELL", or "HOLD"
            confidence: Signal confidence (0.0 to 1.0)
        """
        self.publish("signals", {
            "symbol": symbol,
            "signal": signal.upper(),
            "confidence": confidence,
            "timestamp": datetime.now().isoformat(),
        })
        
    def get_portfolio(self) -> Dict[str, Any]:
        """Get current portfolio state (sync request)."""
        # Use a queue for request/response
        response_queue = f"trading:portfolio_response:{id(self)}"
        
        self.redis.rpush("trading:portfolio_requests", json.dumps({
            "response_queue": response_queue,
        }))
        
        # Wait for response
        result = self.redis.blpop(response_queue, timeout=5)
        if result:
            return json.loads(result[1])
        return {}


# Example usage
if __name__ == "__main__":
    def on_market_data(data):
        print(f"Price update: {data}")
    
    def on_trade(data):
        print(f"Trade executed: {data}")
    
    client = TradingClient()
    client.connect()
    
    client.subscribe("market_data", on_market_data)
    client.subscribe("trades", on_trade)
    
    client.start_listening()
    
    # Submit a test order
    order_id = client.submit_order("AAPL", "buy", 100)
    print(f"Order submitted: {order_id}")
    
    # Keep running
    try:
        import time
        while True:
            time.sleep(1)
    except KeyboardInterrupt:
        client.disconnect()
