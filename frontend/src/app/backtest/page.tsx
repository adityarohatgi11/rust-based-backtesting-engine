'use client';

import React, { useState, useEffect } from 'react';

interface StrategyParameter {
    name: string;
    param_type: string;
    default_value: number;
    description: string;
}

interface Strategy {
    id: string;
    name: string;
    description: string;
    parameters: StrategyParameter[];
}

interface EquityPoint {
    timestamp: number;
    equity: number;
    drawdown: number;
}

interface Trade {
    timestamp: number;
    side: string;
    quantity: number;
    price: number;
    pnl: number;
}

interface BacktestResult {
    strategy: string;
    symbol: string;
    initial_capital: number;
    final_value: number;
    total_pnl: number;
    total_pnl_percent: number;
    sharpe_ratio: number;
    max_drawdown: number;
    max_drawdown_percent: number;
    total_trades: number;
    winning_trades: number;
    losing_trades: number;
    win_rate: number;
    equity_curve: EquityPoint[];
    trades: Trade[];
}

const API_URL = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8080';

const SYMBOLS = [
    { value: 'AAPL', label: 'Apple (AAPL)', category: 'Stock' },
    { value: 'GOOGL', label: 'Alphabet (GOOGL)', category: 'Stock' },
    { value: 'MSFT', label: 'Microsoft (MSFT)', category: 'Stock' },
    { value: 'TSLA', label: 'Tesla (TSLA)', category: 'Stock' },
    { value: 'NVDA', label: 'NVIDIA (NVDA)', category: 'Stock' },
    { value: 'BTC', label: 'Bitcoin (BTC)', category: 'Crypto' },
    { value: 'ETH', label: 'Ethereum (ETH)', category: 'Crypto' },
];

export default function BacktestPage() {
    const [strategies, setStrategies] = useState<Strategy[]>([]);
    const [selectedStrategy, setSelectedStrategy] = useState<string>('sma_crossover');
    const [selectedSymbol, setSelectedSymbol] = useState<string>('AAPL');
    const [params, setParams] = useState<Record<string, number>>({});
    const [initialCapital, setInitialCapital] = useState<number>(10000);
    const [result, setResult] = useState<BacktestResult | null>(null);
    const [loading, setLoading] = useState<boolean>(false);
    const [error, setError] = useState<string | null>(null);

    // Fetch strategies on mount
    useEffect(() => {
        fetch(`${API_URL}/api/v1/backtest/strategies`)
            .then(res => res.json())
            .then((data: Strategy[]) => {
                setStrategies(data);
                // Set default params for first strategy
                if (data.length > 0) {
                    const defaultParams: Record<string, number> = {};
                    data[0].parameters.forEach(p => {
                        defaultParams[p.name] = p.default_value;
                    });
                    setParams(defaultParams);
                }
            })
            .catch(err => console.error('Failed to fetch strategies:', err));
    }, []);

    // Update params when strategy changes
    useEffect(() => {
        const strategy = strategies.find(s => s.id === selectedStrategy);
        if (strategy) {
            const newParams: Record<string, number> = {};
            strategy.parameters.forEach(p => {
                newParams[p.name] = params[p.name] ?? p.default_value;
            });
            setParams(newParams);
        }
    }, [selectedStrategy, strategies]);

    const runBacktest = async () => {
        setLoading(true);
        setError(null);
        setResult(null);

        try {
            const response = await fetch(`${API_URL}/api/v1/backtest/run`, {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({
                    symbol: selectedSymbol,
                    strategy: selectedStrategy,
                    params: {
                        ...params,
                        initial_capital: initialCapital,
                    },
                }),
            });

            if (!response.ok) {
                throw new Error('Backtest failed');
            }

            const data = await response.json();
            setResult(data);
        } catch (err) {
            setError(err instanceof Error ? err.message : 'An error occurred');
        } finally {
            setLoading(false);
        }
    };

    const formatNumber = (n: number, decimals = 2) => {
        return n.toLocaleString(undefined, {
            minimumFractionDigits: decimals,
            maximumFractionDigits: decimals
        });
    };

    const formatCurrency = (n: number) => {
        return '$' + formatNumber(n, 2);
    };

    const formatPercent = (n: number) => {
        return formatNumber(n, 2) + '%';
    };

    const currentStrategy = strategies.find(s => s.id === selectedStrategy);

    return (
        <div style={{
            minHeight: '100vh',
            background: 'linear-gradient(135deg, #0a0a0f 0%, #1a1a2e 50%, #16213e 100%)',
            color: '#fff',
            padding: '24px',
        }}>
            <div style={{ maxWidth: '1400px', margin: '0 auto' }}>
                {/* Header */}
                <div style={{ marginBottom: '32px' }}>
                    <h1 style={{
                        fontSize: '32px',
                        fontWeight: '700',
                        background: 'linear-gradient(90deg, #00d9ff, #00ff88)',
                        WebkitBackgroundClip: 'text',
                        WebkitTextFillColor: 'transparent',
                        marginBottom: '8px',
                    }}>
                        📊 Strategy Backtester
                    </h1>
                    <p style={{ color: '#888', fontSize: '14px' }}>
                        Test trading strategies on historical data
                    </p>
                </div>

                <div style={{ display: 'grid', gridTemplateColumns: '380px 1fr', gap: '24px' }}>
                    {/* Configuration Panel */}
                    <div style={{
                        background: 'rgba(255,255,255,0.03)',
                        border: '1px solid rgba(255,255,255,0.08)',
                        borderRadius: '16px',
                        padding: '24px',
                    }}>
                        <h2 style={{ fontSize: '18px', marginBottom: '20px', color: '#00d9ff' }}>
                            Configuration
                        </h2>

                        {/* Symbol Selector */}
                        <div style={{ marginBottom: '20px' }}>
                            <label style={{ display: 'block', marginBottom: '8px', fontSize: '14px', color: '#888' }}>
                                Symbol
                            </label>
                            <select
                                value={selectedSymbol}
                                onChange={(e) => setSelectedSymbol(e.target.value)}
                                style={{
                                    width: '100%',
                                    padding: '12px',
                                    background: 'rgba(0,0,0,0.3)',
                                    border: '1px solid rgba(255,255,255,0.1)',
                                    borderRadius: '8px',
                                    color: '#fff',
                                    fontSize: '14px',
                                }}
                            >
                                {SYMBOLS.map(s => (
                                    <option key={s.value} value={s.value}>
                                        {s.label}
                                    </option>
                                ))}
                            </select>
                        </div>

                        {/* Strategy Selector */}
                        <div style={{ marginBottom: '20px' }}>
                            <label style={{ display: 'block', marginBottom: '8px', fontSize: '14px', color: '#888' }}>
                                Strategy
                            </label>
                            <select
                                value={selectedStrategy}
                                onChange={(e) => setSelectedStrategy(e.target.value)}
                                style={{
                                    width: '100%',
                                    padding: '12px',
                                    background: 'rgba(0,0,0,0.3)',
                                    border: '1px solid rgba(255,255,255,0.1)',
                                    borderRadius: '8px',
                                    color: '#fff',
                                    fontSize: '14px',
                                }}
                            >
                                {strategies.map(s => (
                                    <option key={s.id} value={s.id}>
                                        {s.name}
                                    </option>
                                ))}
                            </select>
                            {currentStrategy && (
                                <p style={{ marginTop: '8px', fontSize: '12px', color: '#666' }}>
                                    {currentStrategy.description}
                                </p>
                            )}
                        </div>

                        {/* Initial Capital */}
                        <div style={{ marginBottom: '20px' }}>
                            <label style={{ display: 'block', marginBottom: '8px', fontSize: '14px', color: '#888' }}>
                                Initial Capital ($)
                            </label>
                            <input
                                type="number"
                                value={initialCapital}
                                onChange={(e) => setInitialCapital(Number(e.target.value))}
                                style={{
                                    width: '100%',
                                    padding: '12px',
                                    background: 'rgba(0,0,0,0.3)',
                                    border: '1px solid rgba(255,255,255,0.1)',
                                    borderRadius: '8px',
                                    color: '#fff',
                                    fontSize: '14px',
                                }}
                            />
                        </div>

                        {/* Strategy Parameters */}
                        {currentStrategy && currentStrategy.parameters.length > 0 && (
                            <div style={{ marginBottom: '20px' }}>
                                <h3 style={{ fontSize: '14px', marginBottom: '12px', color: '#00ff88' }}>
                                    Strategy Parameters
                                </h3>
                                {currentStrategy.parameters.map(param => (
                                    <div key={param.name} style={{ marginBottom: '12px' }}>
                                        <label style={{ display: 'block', marginBottom: '4px', fontSize: '12px', color: '#888' }}>
                                            {param.description}
                                        </label>
                                        <input
                                            type="number"
                                            value={params[param.name] ?? param.default_value}
                                            onChange={(e) => setParams({ ...params, [param.name]: Number(e.target.value) })}
                                            style={{
                                                width: '100%',
                                                padding: '10px',
                                                background: 'rgba(0,0,0,0.3)',
                                                border: '1px solid rgba(255,255,255,0.1)',
                                                borderRadius: '6px',
                                                color: '#fff',
                                                fontSize: '14px',
                                            }}
                                        />
                                    </div>
                                ))}
                            </div>
                        )}

                        {/* Run Button */}
                        <button
                            onClick={runBacktest}
                            disabled={loading}
                            style={{
                                width: '100%',
                                padding: '14px',
                                background: loading
                                    ? 'rgba(0,217,255,0.3)'
                                    : 'linear-gradient(90deg, #00d9ff, #00ff88)',
                                border: 'none',
                                borderRadius: '8px',
                                color: loading ? '#888' : '#000',
                                fontSize: '16px',
                                fontWeight: '600',
                                cursor: loading ? 'not-allowed' : 'pointer',
                                transition: 'all 0.2s ease',
                            }}
                        >
                            {loading ? '⏳ Running Backtest...' : '🚀 Run Backtest'}
                        </button>

                        {error && (
                            <div style={{
                                marginTop: '16px',
                                padding: '12px',
                                background: 'rgba(255,0,0,0.1)',
                                border: '1px solid rgba(255,0,0,0.3)',
                                borderRadius: '8px',
                                color: '#ff6b6b',
                                fontSize: '14px',
                            }}>
                                {error}
                            </div>
                        )}
                    </div>

                    {/* Results Panel */}
                    <div style={{
                        background: 'rgba(255,255,255,0.03)',
                        border: '1px solid rgba(255,255,255,0.08)',
                        borderRadius: '16px',
                        padding: '24px',
                    }}>
                        {!result ? (
                            <div style={{
                                display: 'flex',
                                flexDirection: 'column',
                                alignItems: 'center',
                                justifyContent: 'center',
                                height: '400px',
                                color: '#666',
                            }}>
                                <div style={{ fontSize: '48px', marginBottom: '16px' }}>📈</div>
                                <p>Configure a strategy and click Run Backtest to see results</p>
                            </div>
                        ) : (
                            <>
                                {/* Summary Cards */}
                                <div style={{
                                    display: 'grid',
                                    gridTemplateColumns: 'repeat(4, 1fr)',
                                    gap: '16px',
                                    marginBottom: '24px',
                                }}>
                                    <div style={{
                                        background: result.total_pnl >= 0
                                            ? 'linear-gradient(135deg, rgba(0,255,136,0.1), rgba(0,255,136,0.02))'
                                            : 'linear-gradient(135deg, rgba(255,107,107,0.1), rgba(255,107,107,0.02))',
                                        border: `1px solid ${result.total_pnl >= 0 ? 'rgba(0,255,136,0.2)' : 'rgba(255,107,107,0.2)'}`,
                                        borderRadius: '12px',
                                        padding: '16px',
                                    }}>
                                        <div style={{ fontSize: '12px', color: '#888', marginBottom: '4px' }}>Total P&L</div>
                                        <div style={{
                                            fontSize: '24px',
                                            fontWeight: '700',
                                            color: result.total_pnl >= 0 ? '#00ff88' : '#ff6b6b',
                                        }}>
                                            {formatCurrency(result.total_pnl)}
                                        </div>
                                        <div style={{
                                            fontSize: '14px',
                                            color: result.total_pnl >= 0 ? '#00ff88' : '#ff6b6b',
                                        }}>
                                            {result.total_pnl >= 0 ? '+' : ''}{formatPercent(result.total_pnl_percent)}
                                        </div>
                                    </div>

                                    <div style={{
                                        background: 'rgba(0,217,255,0.05)',
                                        border: '1px solid rgba(0,217,255,0.2)',
                                        borderRadius: '12px',
                                        padding: '16px',
                                    }}>
                                        <div style={{ fontSize: '12px', color: '#888', marginBottom: '4px' }}>Sharpe Ratio</div>
                                        <div style={{ fontSize: '24px', fontWeight: '700', color: '#00d9ff' }}>
                                            {formatNumber(result.sharpe_ratio)}
                                        </div>
                                        <div style={{ fontSize: '12px', color: '#666' }}>Annualized</div>
                                    </div>

                                    <div style={{
                                        background: 'rgba(255,193,7,0.05)',
                                        border: '1px solid rgba(255,193,7,0.2)',
                                        borderRadius: '12px',
                                        padding: '16px',
                                    }}>
                                        <div style={{ fontSize: '12px', color: '#888', marginBottom: '4px' }}>Max Drawdown</div>
                                        <div style={{ fontSize: '24px', fontWeight: '700', color: '#ffc107' }}>
                                            {formatPercent(result.max_drawdown_percent)}
                                        </div>
                                        <div style={{ fontSize: '12px', color: '#666' }}>{formatCurrency(result.max_drawdown)}</div>
                                    </div>

                                    <div style={{
                                        background: 'rgba(156,39,176,0.05)',
                                        border: '1px solid rgba(156,39,176,0.2)',
                                        borderRadius: '12px',
                                        padding: '16px',
                                    }}>
                                        <div style={{ fontSize: '12px', color: '#888', marginBottom: '4px' }}>Win Rate</div>
                                        <div style={{ fontSize: '24px', fontWeight: '700', color: '#9c27b0' }}>
                                            {formatPercent(result.win_rate)}
                                        </div>
                                        <div style={{ fontSize: '12px', color: '#666' }}>
                                            {result.winning_trades}W / {result.losing_trades}L
                                        </div>
                                    </div>
                                </div>

                                {/* Equity Curve */}
                                <div style={{
                                    background: 'rgba(0,0,0,0.2)',
                                    borderRadius: '12px',
                                    padding: '16px',
                                    marginBottom: '24px',
                                }}>
                                    <h3 style={{ fontSize: '14px', marginBottom: '16px', color: '#00d9ff' }}>
                                        Equity Curve
                                    </h3>
                                    <div style={{ height: '200px', position: 'relative' }}>
                                        {result.equity_curve.length > 0 && (
                                            <svg width="100%" height="100%" viewBox="0 0 1000 200" preserveAspectRatio="none">
                                                {/* Grid lines */}
                                                <line x1="0" y1="50" x2="1000" y2="50" stroke="rgba(255,255,255,0.05)" />
                                                <line x1="0" y1="100" x2="1000" y2="100" stroke="rgba(255,255,255,0.05)" />
                                                <line x1="0" y1="150" x2="1000" y2="150" stroke="rgba(255,255,255,0.05)" />

                                                {/* Equity line */}
                                                <path
                                                    d={(() => {
                                                        const minEquity = Math.min(...result.equity_curve.map(e => e.equity));
                                                        const maxEquity = Math.max(...result.equity_curve.map(e => e.equity));
                                                        const range = maxEquity - minEquity || 1;

                                                        return result.equity_curve
                                                            .map((point, i) => {
                                                                const x = (i / (result.equity_curve.length - 1)) * 1000;
                                                                const y = 190 - ((point.equity - minEquity) / range) * 180;
                                                                return `${i === 0 ? 'M' : 'L'} ${x} ${y}`;
                                                            })
                                                            .join(' ');
                                                    })()}
                                                    fill="none"
                                                    stroke="url(#equityGradient)"
                                                    strokeWidth="2"
                                                />

                                                {/* Gradient definition */}
                                                <defs>
                                                    <linearGradient id="equityGradient" x1="0%" y1="0%" x2="100%" y2="0%">
                                                        <stop offset="0%" stopColor="#00d9ff" />
                                                        <stop offset="100%" stopColor="#00ff88" />
                                                    </linearGradient>
                                                </defs>
                                            </svg>
                                        )}

                                        {/* Labels */}
                                        <div style={{
                                            position: 'absolute',
                                            top: '0',
                                            right: '8px',
                                            fontSize: '11px',
                                            color: '#666',
                                        }}>
                                            {formatCurrency(Math.max(...result.equity_curve.map(e => e.equity)))}
                                        </div>
                                        <div style={{
                                            position: 'absolute',
                                            bottom: '0',
                                            right: '8px',
                                            fontSize: '11px',
                                            color: '#666',
                                        }}>
                                            {formatCurrency(Math.min(...result.equity_curve.map(e => e.equity)))}
                                        </div>
                                    </div>
                                </div>

                                {/* Trade Log */}
                                <div>
                                    <h3 style={{ fontSize: '14px', marginBottom: '12px', color: '#00d9ff' }}>
                                        Trade Log ({result.trades.length} trades)
                                    </h3>
                                    <div style={{
                                        maxHeight: '200px',
                                        overflowY: 'auto',
                                        background: 'rgba(0,0,0,0.2)',
                                        borderRadius: '8px',
                                    }}>
                                        <table style={{ width: '100%', borderCollapse: 'collapse', fontSize: '13px' }}>
                                            <thead>
                                                <tr style={{ borderBottom: '1px solid rgba(255,255,255,0.1)' }}>
                                                    <th style={{ padding: '10px', textAlign: 'left', color: '#888' }}>Date</th>
                                                    <th style={{ padding: '10px', textAlign: 'left', color: '#888' }}>Side</th>
                                                    <th style={{ padding: '10px', textAlign: 'right', color: '#888' }}>Qty</th>
                                                    <th style={{ padding: '10px', textAlign: 'right', color: '#888' }}>Price</th>
                                                    <th style={{ padding: '10px', textAlign: 'right', color: '#888' }}>P&L</th>
                                                </tr>
                                            </thead>
                                            <tbody>
                                                {result.trades.map((trade, i) => (
                                                    <tr key={i} style={{ borderBottom: '1px solid rgba(255,255,255,0.05)' }}>
                                                        <td style={{ padding: '10px' }}>
                                                            {new Date(trade.timestamp * 1000).toLocaleDateString()}
                                                        </td>
                                                        <td style={{
                                                            padding: '10px',
                                                            color: trade.side === 'BUY' ? '#00ff88' : '#ff6b6b',
                                                        }}>
                                                            {trade.side}
                                                        </td>
                                                        <td style={{ padding: '10px', textAlign: 'right' }}>
                                                            {formatNumber(trade.quantity, 4)}
                                                        </td>
                                                        <td style={{ padding: '10px', textAlign: 'right' }}>
                                                            {formatCurrency(trade.price)}
                                                        </td>
                                                        <td style={{
                                                            padding: '10px',
                                                            textAlign: 'right',
                                                            color: trade.pnl > 0 ? '#00ff88' : trade.pnl < 0 ? '#ff6b6b' : '#888',
                                                        }}>
                                                            {trade.pnl !== 0 ? formatCurrency(trade.pnl) : '-'}
                                                        </td>
                                                    </tr>
                                                ))}
                                            </tbody>
                                        </table>
                                    </div>
                                </div>
                            </>
                        )}
                    </div>
                </div>
            </div>
        </div>
    );
}
