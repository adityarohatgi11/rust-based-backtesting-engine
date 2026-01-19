# Trading Engine Python Bindings

Python bindings for the Rust Trading Engine using PyO3.

## Installation

### Development (editable install)

```bash
# Install maturin
pip install maturin

# Build and install in development mode
cd crates/python-bindings
maturin develop
```

### Production

```bash
maturin build --release
pip install target/wheels/trading_engine-*.whl
```

## Usage

### Core Types

```python
from trading_engine import Symbol, Order, Candle

# Create symbols
aapl = Symbol.stock("AAPL")
btc = Symbol.crypto("BTC", "USD")

# Create orders
order = Order("AAPL", "buy", 100, order_type="limit", limit_price=150.0)
print(order)  # Order(symbol='AAPL', side='buy', qty=100, type='limit')

# Create candles
candle = Candle(
    timestamp=1705600000,
    open=150.0,
    high=152.5,
    low=149.0,
    close=151.0,
    volume=1000000
)
```

### Backtesting

```python
from trading_engine import BacktestEngine, Candle

# Create engine
engine = BacktestEngine(initial_capital=100000, commission=0.001)

# Prepare data (list of Candle objects)
candles = [...]

# Run backtest
result = engine.run_backtest(
    symbol="AAPL",
    strategy="sma_crossover",
    candles=candles,
    params={"short_period": 10, "long_period": 20}
)

print(result)  # BacktestResult(return=15.23%, sharpe=1.45, max_dd=8.2%, trades=42)
print(result.sharpe_ratio)  # 1.45
```

### Python Strategy Plugins

```python
from trading_engine import StrategyRunner, Candle

# Load strategy from file
runner = StrategyRunner()
runner.load_file("strategies/my_strategy.py")
runner.set_params({"sma_period": 20})

# Run on candles
signals = runner.run(candles)  # ["HOLD", "BUY", "HOLD", "SELL", ...]

# Hot reload
runner.reload()
```

### Real-time IPC

```python
from trading_engine import TradingClient

client = TradingClient()
client.connect()

# Publish order
client.publish("orders", {
    "symbol": "AAPL",
    "side": "buy",
    "quantity": 100
})

# Subscribe and receive
client.subscribe("market_data")
message = client.receive(timeout_ms=5000)
```

## Writing Strategies

Create a Python file with a `Strategy` class:

```python
# my_strategy.py
class Strategy:
    def __init__(self, params):
        self.period = params.get("period", 20)
        self.prices = []
    
    def on_candle(self, candle) -> str:
        self.prices.append(candle["close"])
        
        if len(self.prices) < self.period:
            return "HOLD"
        
        sma = sum(self.prices[-self.period:]) / self.period
        
        if candle["close"] > sma * 1.02:
            return "BUY"
        elif candle["close"] < sma * 0.98:
            return "SELL"
        return "HOLD"
```
