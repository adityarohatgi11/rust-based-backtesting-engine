"""
Example Trading Strategy Template

This is a template for writing Python strategies that can be executed by the Rust trading engine.

Usage:
    from trading_engine import StrategyRunner, Candle
    
    runner = StrategyRunner()
    runner.load_file("strategies/example_strategy.py")
    runner.set_params({"sma_period": 20, "rsi_period": 14})
    
    signals = runner.run(candles)
"""

from typing import Dict, Any
from collections import deque


class Strategy:
    """
    Base strategy class.
    
    Your strategy must have:
    - __init__(self, params: dict) - Initialize with parameters
    - on_candle(self, candle: dict) -> str - Return "BUY", "SELL", or "HOLD"
    """
    
    def __init__(self, params: Dict[str, Any]):
        """
        Initialize strategy with parameters.
        
        Args:
            params: Dictionary of strategy parameters
        """
        # Strategy parameters
        self.sma_short = params.get("sma_short", 10)
        self.sma_long = params.get("sma_long", 20)
        self.rsi_period = params.get("rsi_period", 14)
        self.rsi_overbought = params.get("rsi_overbought", 70)
        self.rsi_oversold = params.get("rsi_oversold", 30)
        
        # State
        self.prices = deque(maxlen=max(self.sma_long, self.rsi_period) + 1)
        self.position = None  # "LONG", "SHORT", or None
        
    def on_candle(self, candle: Dict[str, Any]) -> str:
        """
        Process a new candle and return a trading signal.
        
        Args:
            candle: Dictionary with keys: timestamp, open, high, low, close, volume
            
        Returns:
            "BUY", "SELL", or "HOLD"
        """
        close = candle["close"]
        self.prices.append(close)
        
        # Need enough data for indicators
        if len(self.prices) < self.sma_long:
            return "HOLD"
        
        # Calculate indicators
        sma_short = self._calculate_sma(self.sma_short)
        sma_long = self._calculate_sma(self.sma_long)
        rsi = self._calculate_rsi()
        
        # Trading logic: SMA crossover with RSI filter
        if sma_short > sma_long and rsi < self.rsi_overbought:
            if self.position != "LONG":
                self.position = "LONG"
                return "BUY"
        elif sma_short < sma_long and rsi > self.rsi_oversold:
            if self.position != "SHORT":
                self.position = "SHORT"
                return "SELL"
        
        return "HOLD"
    
    def _calculate_sma(self, period: int) -> float:
        """Calculate Simple Moving Average."""
        if len(self.prices) < period:
            return 0.0
        return sum(list(self.prices)[-period:]) / period
    
    def _calculate_rsi(self) -> float:
        """Calculate Relative Strength Index."""
        if len(self.prices) < self.rsi_period + 1:
            return 50.0
        
        prices = list(self.prices)
        gains = []
        losses = []
        
        for i in range(-self.rsi_period, 0):
            change = prices[i] - prices[i - 1]
            if change > 0:
                gains.append(change)
                losses.append(0)
            else:
                gains.append(0)
                losses.append(abs(change))
        
        avg_gain = sum(gains) / self.rsi_period
        avg_loss = sum(losses) / self.rsi_period
        
        if avg_loss == 0:
            return 100.0
        
        rs = avg_gain / avg_loss
        return 100 - (100 / (1 + rs))


# Simpler example strategies

class MomentumStrategy:
    """Simple momentum strategy."""
    
    def __init__(self, params: Dict[str, Any]):
        self.lookback = params.get("lookback", 10)
        self.threshold = params.get("threshold", 0.02)
        self.prices = deque(maxlen=self.lookback + 1)
        
    def on_candle(self, candle: Dict[str, Any]) -> str:
        self.prices.append(candle["close"])
        
        if len(self.prices) <= self.lookback:
            return "HOLD"
        
        returns = (self.prices[-1] - self.prices[0]) / self.prices[0]
        
        if returns > self.threshold:
            return "BUY"
        elif returns < -self.threshold:
            return "SELL"
        return "HOLD"


class MeanReversionStrategy:
    """Mean reversion strategy using Bollinger Bands."""
    
    def __init__(self, params: Dict[str, Any]):
        self.period = params.get("period", 20)
        self.num_std = params.get("num_std", 2.0)
        self.prices = deque(maxlen=self.period)
        
    def on_candle(self, candle: Dict[str, Any]) -> str:
        self.prices.append(candle["close"])
        
        if len(self.prices) < self.period:
            return "HOLD"
        
        prices = list(self.prices)
        mean = sum(prices) / len(prices)
        variance = sum((p - mean) ** 2 for p in prices) / len(prices)
        std = variance ** 0.5
        
        upper = mean + self.num_std * std
        lower = mean - self.num_std * std
        
        current = prices[-1]
        
        if current < lower:
            return "BUY"  # Price below lower band, expect reversion up
        elif current > upper:
            return "SELL"  # Price above upper band, expect reversion down
        return "HOLD"
