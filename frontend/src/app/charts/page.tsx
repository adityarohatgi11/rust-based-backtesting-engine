'use client';

import { useState, useEffect } from 'react';
import { DashboardLayout } from '@/components/layout';
import { TradingViewChart, TickerTape } from '@/components/charts/tradingview';
import { TrendingUp, TrendingDown, Search, Star, Clock, Zap, BarChart3 } from 'lucide-react';

// Comprehensive stock list with categories
const STOCKS = {
    popular: [
        { symbol: 'AAPL', name: 'Apple Inc.', sector: 'Technology' },
        { symbol: 'MSFT', name: 'Microsoft Corp.', sector: 'Technology' },
        { symbol: 'GOOGL', name: 'Alphabet Inc.', sector: 'Technology' },
        { symbol: 'AMZN', name: 'Amazon.com', sector: 'Consumer' },
        { symbol: 'NVDA', name: 'NVIDIA Corp.', sector: 'Technology' },
        { symbol: 'META', name: 'Meta Platforms', sector: 'Technology' },
        { symbol: 'TSLA', name: 'Tesla Inc.', sector: 'Automotive' },
        { symbol: 'JPM', name: 'JPMorgan Chase', sector: 'Finance' },
    ],
    tech: [
        { symbol: 'AAPL', name: 'Apple', sector: 'Technology' },
        { symbol: 'MSFT', name: 'Microsoft', sector: 'Technology' },
        { symbol: 'GOOGL', name: 'Alphabet', sector: 'Technology' },
        { symbol: 'NVDA', name: 'NVIDIA', sector: 'Semiconductors' },
        { symbol: 'META', name: 'Meta', sector: 'Social Media' },
        { symbol: 'AMD', name: 'AMD', sector: 'Semiconductors' },
        { symbol: 'INTC', name: 'Intel', sector: 'Semiconductors' },
        { symbol: 'CRM', name: 'Salesforce', sector: 'Cloud' },
        { symbol: 'ORCL', name: 'Oracle', sector: 'Enterprise' },
        { symbol: 'ADBE', name: 'Adobe', sector: 'Software' },
        { symbol: 'NFLX', name: 'Netflix', sector: 'Streaming' },
        { symbol: 'PYPL', name: 'PayPal', sector: 'Fintech' },
    ],
    finance: [
        { symbol: 'JPM', name: 'JPMorgan', sector: 'Banking' },
        { symbol: 'BAC', name: 'Bank of America', sector: 'Banking' },
        { symbol: 'WFC', name: 'Wells Fargo', sector: 'Banking' },
        { symbol: 'GS', name: 'Goldman Sachs', sector: 'Investment' },
        { symbol: 'MS', name: 'Morgan Stanley', sector: 'Investment' },
        { symbol: 'V', name: 'Visa', sector: 'Payments' },
        { symbol: 'MA', name: 'Mastercard', sector: 'Payments' },
        { symbol: 'AXP', name: 'American Express', sector: 'Payments' },
    ],
    healthcare: [
        { symbol: 'JNJ', name: 'Johnson & Johnson', sector: 'Pharma' },
        { symbol: 'UNH', name: 'UnitedHealth', sector: 'Insurance' },
        { symbol: 'PFE', name: 'Pfizer', sector: 'Pharma' },
        { symbol: 'ABBV', name: 'AbbVie', sector: 'Biotech' },
        { symbol: 'MRK', name: 'Merck', sector: 'Pharma' },
        { symbol: 'LLY', name: 'Eli Lilly', sector: 'Pharma' },
    ],
    energy: [
        { symbol: 'XOM', name: 'Exxon Mobil', sector: 'Oil & Gas' },
        { symbol: 'CVX', name: 'Chevron', sector: 'Oil & Gas' },
        { symbol: 'COP', name: 'ConocoPhillips', sector: 'Oil & Gas' },
        { symbol: 'SLB', name: 'Schlumberger', sector: 'Services' },
    ],
    crypto: [
        { symbol: 'BTC', name: 'Bitcoin', sector: 'Cryptocurrency' },
        { symbol: 'ETH', name: 'Ethereum', sector: 'Smart Contracts' },
        { symbol: 'SOL', name: 'Solana', sector: 'Layer 1' },
        { symbol: 'XRP', name: 'Ripple', sector: 'Payments' },
        { symbol: 'ADA', name: 'Cardano', sector: 'Layer 1' },
        { symbol: 'DOGE', name: 'Dogecoin', sector: 'Meme' },
        { symbol: 'AVAX', name: 'Avalanche', sector: 'Layer 1' },
        { symbol: 'DOT', name: 'Polkadot', sector: 'Interoperability' },
        { symbol: 'MATIC', name: 'Polygon', sector: 'Layer 2' },
        { symbol: 'LINK', name: 'Chainlink', sector: 'Oracle' },
    ],
};

const INTERVALS = [
    { value: '1', label: '1m', full: '1 Minute' },
    { value: '5', label: '5m', full: '5 Minutes' },
    { value: '15', label: '15m', full: '15 Minutes' },
    { value: '30', label: '30m', full: '30 Minutes' },
    { value: '60', label: '1H', full: '1 Hour' },
    { value: '240', label: '4H', full: '4 Hours' },
    { value: 'D', label: '1D', full: 'Daily' },
    { value: 'W', label: '1W', full: 'Weekly' },
    { value: 'M', label: '1M', full: 'Monthly' },
];

const CATEGORIES = [
    { id: 'popular', name: 'Popular', icon: Star },
    { id: 'tech', name: 'Technology', icon: Zap },
    { id: 'finance', name: 'Finance', icon: BarChart3 },
    { id: 'crypto', name: 'Crypto', icon: TrendingUp },
];

// Mock price data for display
const MOCK_PRICES: Record<string, { price: number; change: number }> = {
    AAPL: { price: 185.50, change: 2.35 },
    MSFT: { price: 378.50, change: 1.82 },
    GOOGL: { price: 141.20, change: -0.56 },
    AMZN: { price: 178.25, change: 1.45 },
    NVDA: { price: 495.20, change: 4.28 },
    META: { price: 358.75, change: 2.15 },
    TSLA: { price: 248.50, change: -2.30 },
    JPM: { price: 172.30, change: 0.85 },
    BTC: { price: 42350.00, change: 2.05 },
    ETH: { price: 2280.00, change: 1.85 },
    SOL: { price: 98.50, change: 5.20 },
    XRP: { price: 0.62, change: 1.15 },
};

export default function ChartsPage() {
    const [selectedSymbol, setSelectedSymbol] = useState('AAPL');
    const [selectedInterval, setSelectedInterval] = useState('D');
    const [selectedCategory, setSelectedCategory] = useState('popular');
    const [searchQuery, setSearchQuery] = useState('');
    const [favorites, setFavorites] = useState<string[]>(['AAPL', 'BTC', 'NVDA']);
    const [recentSymbols, setRecentSymbols] = useState<string[]>([]);

    const currentStocks = STOCKS[selectedCategory as keyof typeof STOCKS] || STOCKS.popular;

    // Filter stocks based on search
    const filteredStocks = searchQuery
        ? Object.values(STOCKS)
            .flat()
            .filter((s, i, arr) => arr.findIndex(x => x.symbol === s.symbol) === i) // Remove duplicates
            .filter(s =>
                s.symbol.toLowerCase().includes(searchQuery.toLowerCase()) ||
                s.name.toLowerCase().includes(searchQuery.toLowerCase())
            )
        : currentStocks;

    const handleSymbolSelect = (symbol: string) => {
        setSelectedSymbol(symbol);
        setRecentSymbols(prev => {
            const updated = [symbol, ...prev.filter(s => s !== symbol)].slice(0, 5);
            return updated;
        });
    };

    const toggleFavorite = (symbol: string) => {
        setFavorites(prev =>
            prev.includes(symbol)
                ? prev.filter(s => s !== symbol)
                : [...prev, symbol]
        );
    };

    const getPrice = (symbol: string) => {
        return MOCK_PRICES[symbol] || { price: 100, change: 0 };
    };

    const selectedStock = Object.values(STOCKS).flat().find(s => s.symbol === selectedSymbol);

    return (
        <DashboardLayout>
            <div className="h-[calc(100vh-5rem)] flex flex-col">
                {/* Ticker Tape */}
                <div className="border-b border-dark-700/50 bg-dark-800/30 backdrop-blur-sm">
                    <TickerTape theme="dark" />
                </div>

                {/* Main Layout */}
                <div className="flex-1 flex overflow-hidden">
                    {/* Sidebar - Stock List */}
                    <div className="w-72 border-r border-dark-700/50 bg-dark-800/20 flex flex-col">
                        {/* Search */}
                        <div className="p-3 border-b border-dark-700/50">
                            <div className="relative">
                                <Search className="absolute left-3 top-1/2 -translate-y-1/2 h-4 w-4 text-white/30" />
                                <input
                                    type="text"
                                    value={searchQuery}
                                    onChange={(e) => setSearchQuery(e.target.value)}
                                    placeholder="Search stocks & crypto..."
                                    className="w-full pl-10 pr-4 py-2.5 bg-dark-700/50 border border-dark-600/50 rounded-xl text-sm text-white placeholder-white/30 focus:outline-none focus:border-primary-500/50"
                                />
                            </div>
                        </div>

                        {/* Categories */}
                        {!searchQuery && (
                            <div className="flex gap-1 p-2 border-b border-dark-700/50 overflow-x-auto">
                                {CATEGORIES.map((cat) => (
                                    <button
                                        key={cat.id}
                                        onClick={() => setSelectedCategory(cat.id)}
                                        className={`flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-medium whitespace-nowrap transition-all ${selectedCategory === cat.id
                                                ? 'bg-primary-500 text-white'
                                                : 'text-white/50 hover:text-white hover:bg-dark-700/50'
                                            }`}
                                    >
                                        <cat.icon className="h-3.5 w-3.5" />
                                        {cat.name}
                                    </button>
                                ))}
                            </div>
                        )}

                        {/* Recent */}
                        {recentSymbols.length > 0 && !searchQuery && (
                            <div className="p-2 border-b border-dark-700/50">
                                <p className="text-xs text-white/30 px-2 mb-1 flex items-center gap-1">
                                    <Clock className="h-3 w-3" /> Recent
                                </p>
                                <div className="flex gap-1 flex-wrap">
                                    {recentSymbols.map((sym) => (
                                        <button
                                            key={sym}
                                            onClick={() => handleSymbolSelect(sym)}
                                            className={`px-2 py-1 rounded-md text-xs ${selectedSymbol === sym
                                                    ? 'bg-primary-500/20 text-primary-400'
                                                    : 'bg-dark-700/30 text-white/60 hover:text-white'
                                                }`}
                                        >
                                            {sym}
                                        </button>
                                    ))}
                                </div>
                            </div>
                        )}

                        {/* Stock List */}
                        <div className="flex-1 overflow-y-auto">
                            {filteredStocks.map((stock) => {
                                const priceData = getPrice(stock.symbol);
                                const isPositive = priceData.change >= 0;
                                const isFavorite = favorites.includes(stock.symbol);

                                return (
                                    <button
                                        key={stock.symbol}
                                        onClick={() => handleSymbolSelect(stock.symbol)}
                                        className={`w-full p-3 flex items-center justify-between border-b border-dark-700/30 transition-all ${selectedSymbol === stock.symbol
                                                ? 'bg-primary-500/10 border-l-2 border-l-primary-500'
                                                : 'hover:bg-dark-700/30'
                                            }`}
                                    >
                                        <div className="flex items-center gap-3">
                                            <button
                                                onClick={(e) => {
                                                    e.stopPropagation();
                                                    toggleFavorite(stock.symbol);
                                                }}
                                                className={`${isFavorite ? 'text-yellow-500' : 'text-white/20 hover:text-white/50'}`}
                                            >
                                                <Star className={`h-4 w-4 ${isFavorite ? 'fill-current' : ''}`} />
                                            </button>
                                            <div className="text-left">
                                                <div className="font-semibold text-white text-sm">{stock.symbol}</div>
                                                <div className="text-xs text-white/40 truncate max-w-24">{stock.name}</div>
                                            </div>
                                        </div>
                                        <div className="text-right">
                                            <div className="text-sm font-medium text-white">
                                                ${priceData.price.toLocaleString(undefined, { minimumFractionDigits: 2 })}
                                            </div>
                                            <div className={`text-xs flex items-center justify-end gap-0.5 ${isPositive ? 'text-green-400' : 'text-red-400'}`}>
                                                {isPositive ? <TrendingUp className="h-3 w-3" /> : <TrendingDown className="h-3 w-3" />}
                                                {isPositive ? '+' : ''}{priceData.change.toFixed(2)}%
                                            </div>
                                        </div>
                                    </button>
                                );
                            })}
                        </div>
                    </div>

                    {/* Main Chart Area */}
                    <div className="flex-1 flex flex-col">
                        {/* Chart Header */}
                        <div className="p-4 border-b border-dark-700/50 bg-dark-800/30">
                            <div className="flex items-center justify-between">
                                <div className="flex items-center gap-4">
                                    <div>
                                        <div className="flex items-center gap-2">
                                            <h1 className="text-2xl font-bold text-white">{selectedSymbol}</h1>
                                            <span className="text-sm text-white/40">{selectedStock?.name}</span>
                                        </div>
                                        <div className="flex items-center gap-3 mt-1">
                                            <span className="text-xl font-semibold text-white">
                                                ${getPrice(selectedSymbol).price.toLocaleString(undefined, { minimumFractionDigits: 2 })}
                                            </span>
                                            <span className={`flex items-center gap-1 text-sm font-medium ${getPrice(selectedSymbol).change >= 0 ? 'text-green-400' : 'text-red-400'}`}>
                                                {getPrice(selectedSymbol).change >= 0 ? <TrendingUp className="h-4 w-4" /> : <TrendingDown className="h-4 w-4" />}
                                                {getPrice(selectedSymbol).change >= 0 ? '+' : ''}{getPrice(selectedSymbol).change.toFixed(2)}%
                                            </span>
                                        </div>
                                    </div>
                                </div>

                                {/* Interval Buttons */}
                                <div className="flex items-center gap-1 bg-dark-700/50 rounded-xl p-1">
                                    {INTERVALS.map((interval) => (
                                        <button
                                            key={interval.value}
                                            onClick={() => setSelectedInterval(interval.value)}
                                            title={interval.full}
                                            className={`px-3 py-1.5 rounded-lg text-xs font-medium transition-all ${selectedInterval === interval.value
                                                    ? 'bg-primary-500 text-white shadow-lg shadow-primary-500/25'
                                                    : 'text-white/50 hover:text-white hover:bg-dark-600/50'
                                                }`}
                                        >
                                            {interval.label}
                                        </button>
                                    ))}
                                </div>
                            </div>
                        </div>

                        {/* Chart Container - Full Height */}
                        <div className="flex-1 relative">
                            <div className="absolute inset-0">
                                <TradingViewChart
                                    symbol={selectedSymbol}
                                    interval={selectedInterval}
                                    theme="dark"
                                    height={800}
                                    autosize={true}
                                />
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </DashboardLayout>
    );
}
