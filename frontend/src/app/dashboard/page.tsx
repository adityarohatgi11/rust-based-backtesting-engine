"use client";

import { DashboardLayout } from "@/components/layout";
import { Card, CardHeader, CardTitle, CardContent } from "@/components/ui/card";
import {
    TrendingUp,
    TrendingDown,
    DollarSign,
    PieChart,
    BarChart3,
    ArrowUpRight,
    ArrowDownRight,
    Search,
    RefreshCw,
} from "lucide-react";
import { formatCurrency, formatPercent, cn } from "@/lib/utils";
import { useEffect, useState } from "react";

const API_BASE = "http://localhost:8080";

// Types
interface WatchlistItem {
    symbol: string;
    price: string | number;
    change: string | number;
    change_percent: string | number;
}

interface SymbolData {
    total_count: number;
    sp500_count: number;
    etf_count: number;
    sp500: string[];
    etfs: string[];
}

// Mock portfolio data
const portfolioSummary = {
    totalValue: 125000,
    cashBalance: 25000,
    positionsValue: 100000,
    dayPnl: 1250,
    dayPnlPercent: 1.01,
    totalPnl: 25000,
    totalPnlPercent: 25.0,
};

const positions = [
    { symbol: "AAPL", name: "Apple Inc.", quantity: 100, value: 15025, pnl: 525, pnlPercent: 3.62 },
    { symbol: "GOOGL", name: "Alphabet Inc.", quantity: 50, value: 7125, pnl: 125, pnlPercent: 1.79 },
    { symbol: "MSFT", name: "Microsoft Corp.", quantity: 75, value: 28875, pnl: 875, pnlPercent: 3.12 },
    { symbol: "NVDA", name: "NVIDIA Corp.", quantity: 25, value: 22500, pnl: 2500, pnlPercent: 12.5 },
    { symbol: "SPY", name: "S&P 500 ETF", quantity: 10, value: 6877, pnl: 250, pnlPercent: 3.77 },
];

export default function DashboardPage() {
    const [watchlist, setWatchlist] = useState<WatchlistItem[]>([]);
    const [allSymbols, setAllSymbols] = useState<SymbolData | null>(null);
    const [loading, setLoading] = useState(true);
    const [searchTerm, setSearchTerm] = useState("");
    const [activeTab, setActiveTab] = useState<"watchlist" | "sp500" | "etfs">("watchlist");
    const [symbolPrices, setSymbolPrices] = useState<Record<string, WatchlistItem>>({});
    const [loadingSymbol, setLoadingSymbol] = useState<string | null>(null);

    // Fetch watchlist on mount
    useEffect(() => {
        fetchWatchlist();
        fetchAllSymbols();
    }, []);

    const fetchWatchlist = async () => {
        try {
            const res = await fetch(`${API_BASE}/api/v1/market/watchlist`);
            const data = await res.json();
            setWatchlist(data);
        } catch (err) {
            console.error("Failed to fetch watchlist:", err);
        } finally {
            setLoading(false);
        }
    };

    const fetchAllSymbols = async () => {
        try {
            const res = await fetch(`${API_BASE}/api/v1/market/symbols`);
            const data = await res.json();
            setAllSymbols(data);
        } catch (err) {
            console.error("Failed to fetch symbols:", err);
        }
    };

    const fetchLivePrice = async (symbol: string) => {
        setLoadingSymbol(symbol);
        try {
            const res = await fetch(`${API_BASE}/api/v1/market/live/${symbol}`);
            const data = await res.json();
            setSymbolPrices(prev => ({ ...prev, [symbol]: data }));
        } catch (err) {
            console.error(`Failed to fetch price for ${symbol}:`, err);
        } finally {
            setLoadingSymbol(null);
        }
    };

    const filteredSymbols = () => {
        if (!allSymbols) return [];
        let symbols: string[] = [];
        if (activeTab === "sp500") symbols = allSymbols.sp500;
        else if (activeTab === "etfs") symbols = allSymbols.etfs;
        else return watchlist;

        if (searchTerm) {
            return symbols.filter(s => s.toLowerCase().includes(searchTerm.toLowerCase()));
        }
        return symbols;
    };

    return (
        <DashboardLayout>
            <div className="space-y-6">
                {/* Page header */}
                <div>
                    <h1 className="text-2xl font-bold text-dark-100">Dashboard</h1>
                    <p className="text-dark-400 mt-1">Welcome back! Here's your portfolio overview.</p>
                </div>

                {/* Stats cards */}
                <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
                    <Card>
                        <CardContent>
                            <div className="flex items-center justify-between">
                                <div>
                                    <p className="text-sm text-dark-400">Total Value</p>
                                    <p className="text-2xl font-bold text-dark-100">
                                        {formatCurrency(portfolioSummary.totalValue)}
                                    </p>
                                </div>
                                <div className="h-12 w-12 rounded-xl bg-primary-500/20 flex items-center justify-center">
                                    <DollarSign className="h-6 w-6 text-primary-500" />
                                </div>
                            </div>
                        </CardContent>
                    </Card>

                    <Card>
                        <CardContent>
                            <div className="flex items-center justify-between">
                                <div>
                                    <p className="text-sm text-dark-400">Day P&L</p>
                                    <p className={cn(
                                        "text-2xl font-bold",
                                        portfolioSummary.dayPnl >= 0 ? "text-green-400" : "text-red-400"
                                    )}>
                                        {formatCurrency(portfolioSummary.dayPnl)}
                                    </p>
                                    <p className={cn(
                                        "text-sm",
                                        portfolioSummary.dayPnlPercent >= 0 ? "text-green-400" : "text-red-400"
                                    )}>
                                        {formatPercent(portfolioSummary.dayPnlPercent)}
                                    </p>
                                </div>
                                <div className={cn(
                                    "h-12 w-12 rounded-xl flex items-center justify-center",
                                    portfolioSummary.dayPnl >= 0 ? "bg-green-500/20" : "bg-red-500/20"
                                )}>
                                    {portfolioSummary.dayPnl >= 0 ? (
                                        <TrendingUp className="h-6 w-6 text-green-500" />
                                    ) : (
                                        <TrendingDown className="h-6 w-6 text-red-500" />
                                    )}
                                </div>
                            </div>
                        </CardContent>
                    </Card>

                    <Card>
                        <CardContent>
                            <div className="flex items-center justify-between">
                                <div>
                                    <p className="text-sm text-dark-400">Available Symbols</p>
                                    <p className="text-2xl font-bold text-dark-100">
                                        {allSymbols?.total_count || 0}
                                    </p>
                                    <p className="text-sm text-dark-400">
                                        {allSymbols?.sp500_count || 0} stocks, {allSymbols?.etf_count || 0} ETFs
                                    </p>
                                </div>
                                <div className="h-12 w-12 rounded-xl bg-blue-500/20 flex items-center justify-center">
                                    <BarChart3 className="h-6 w-6 text-blue-500" />
                                </div>
                            </div>
                        </CardContent>
                    </Card>

                    <Card>
                        <CardContent>
                            <div className="flex items-center justify-between">
                                <div>
                                    <p className="text-sm text-dark-400">Total P&L</p>
                                    <p className={cn(
                                        "text-2xl font-bold",
                                        portfolioSummary.totalPnl >= 0 ? "text-green-400" : "text-red-400"
                                    )}>
                                        {formatCurrency(portfolioSummary.totalPnl)}
                                    </p>
                                    <p className={cn(
                                        "text-sm",
                                        portfolioSummary.totalPnlPercent >= 0 ? "text-green-400" : "text-red-400"
                                    )}>
                                        {formatPercent(portfolioSummary.totalPnlPercent)}
                                    </p>
                                </div>
                                <div className="h-12 w-12 rounded-xl bg-purple-500/20 flex items-center justify-center">
                                    <PieChart className="h-6 w-6 text-purple-500" />
                                </div>
                            </div>
                        </CardContent>
                    </Card>
                </div>

                <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
                    {/* Positions */}
                    <Card className="lg:col-span-2">
                        <CardHeader>
                            <CardTitle>Positions</CardTitle>
                        </CardHeader>
                        <CardContent>
                            <div className="overflow-x-auto">
                                <table className="w-full">
                                    <thead>
                                        <tr className="border-b border-dark-700">
                                            <th className="text-left text-xs font-medium text-dark-400 pb-3">Symbol</th>
                                            <th className="text-right text-xs font-medium text-dark-400 pb-3">Qty</th>
                                            <th className="text-right text-xs font-medium text-dark-400 pb-3">Value</th>
                                            <th className="text-right text-xs font-medium text-dark-400 pb-3">P&L</th>
                                        </tr>
                                    </thead>
                                    <tbody className="divide-y divide-dark-700/50">
                                        {positions.map((pos) => (
                                            <tr key={pos.symbol} className="hover:bg-dark-700/30 transition-colors">
                                                <td className="py-3">
                                                    <div className="flex items-center gap-3">
                                                        <div className="h-8 w-8 rounded-lg bg-dark-700 flex items-center justify-center text-xs font-bold text-dark-200">
                                                            {pos.symbol.slice(0, 2)}
                                                        </div>
                                                        <div>
                                                            <p className="font-medium text-dark-100">{pos.symbol}</p>
                                                            <p className="text-xs text-dark-500">{pos.name}</p>
                                                        </div>
                                                    </div>
                                                </td>
                                                <td className="text-right text-dark-200">{pos.quantity}</td>
                                                <td className="text-right text-dark-200">{formatCurrency(pos.value)}</td>
                                                <td className="text-right">
                                                    <div className={cn(
                                                        "flex items-center justify-end gap-1",
                                                        pos.pnl >= 0 ? "text-green-400" : "text-red-400"
                                                    )}>
                                                        {pos.pnl >= 0 ? (
                                                            <ArrowUpRight className="h-4 w-4" />
                                                        ) : (
                                                            <ArrowDownRight className="h-4 w-4" />
                                                        )}
                                                        <span>{formatPercent(pos.pnlPercent)}</span>
                                                    </div>
                                                </td>
                                            </tr>
                                        ))}
                                    </tbody>
                                </table>
                            </div>
                        </CardContent>
                    </Card>

                    {/* Market Data */}
                    <Card>
                        <CardHeader>
                            <div className="flex items-center justify-between">
                                <CardTitle>Market Data</CardTitle>
                                <button
                                    onClick={fetchWatchlist}
                                    className="p-2 hover:bg-dark-700 rounded-lg transition-colors"
                                >
                                    <RefreshCw className={cn("h-4 w-4 text-dark-400", loading && "animate-spin")} />
                                </button>
                            </div>
                        </CardHeader>
                        <CardContent>
                            {/* Tabs */}
                            <div className="flex gap-2 mb-4">
                                {["watchlist", "sp500", "etfs"].map((tab) => (
                                    <button
                                        key={tab}
                                        onClick={() => setActiveTab(tab as typeof activeTab)}
                                        className={cn(
                                            "px-3 py-1 text-xs rounded-lg transition-colors",
                                            activeTab === tab
                                                ? "bg-primary-500 text-white"
                                                : "bg-dark-700 text-dark-300 hover:bg-dark-600"
                                        )}
                                    >
                                        {tab === "watchlist" ? "Live" : tab === "sp500" ? "S&P 500" : "ETFs"}
                                    </button>
                                ))}
                            </div>

                            {/* Search */}
                            {activeTab !== "watchlist" && (
                                <div className="relative mb-4">
                                    <Search className="absolute left-3 top-1/2 -translate-y-1/2 h-4 w-4 text-dark-400" />
                                    <input
                                        type="text"
                                        placeholder="Search symbols..."
                                        value={searchTerm}
                                        onChange={(e) => setSearchTerm(e.target.value)}
                                        className="w-full pl-10 pr-4 py-2 bg-dark-700 border border-dark-600 rounded-lg text-dark-100 text-sm focus:outline-none focus:border-primary-500"
                                    />
                                </div>
                            )}

                            {/* Symbol list */}
                            <div className="space-y-2 max-h-80 overflow-y-auto">
                                {loading && activeTab === "watchlist" ? (
                                    <p className="text-dark-400 text-sm">Loading live data...</p>
                                ) : activeTab === "watchlist" ? (
                                    watchlist.map((item) => (
                                        <div
                                            key={item.symbol}
                                            className="flex items-center justify-between p-3 rounded-lg bg-dark-700/30 hover:bg-dark-700/50 transition-colors cursor-pointer"
                                        >
                                            <div>
                                                <p className="font-medium text-dark-100">{item.symbol}</p>
                                                <p className="text-sm text-dark-400">
                                                    ${parseFloat(String(item.price)).toFixed(2)}
                                                </p>
                                            </div>
                                            <div className={cn(
                                                "text-right",
                                                parseFloat(String(item.change)) >= 0 ? "text-green-400" : "text-red-400"
                                            )}>
                                                <p className="font-medium">
                                                    {parseFloat(String(item.change_percent)).toFixed(2)}%
                                                </p>
                                            </div>
                                        </div>
                                    ))
                                ) : (
                                    filteredSymbols().slice(0, 50).map((symbol) => {
                                        const sym = symbol as string;
                                        const priceData = symbolPrices[sym];
                                        const isLoading = loadingSymbol === sym;
                                        return (
                                            <div
                                                key={sym}
                                                onClick={() => fetchLivePrice(sym)}
                                                className="flex items-center justify-between p-3 rounded-lg bg-dark-700/30 hover:bg-dark-700/50 transition-colors cursor-pointer"
                                            >
                                                <div>
                                                    <p className="font-medium text-dark-100">{sym}</p>
                                                    {priceData && (
                                                        <p className="text-sm text-dark-400">
                                                            ${parseFloat(String(priceData.price)).toFixed(2)}
                                                        </p>
                                                    )}
                                                </div>
                                                <div className="text-right">
                                                    {isLoading ? (
                                                        <p className="text-xs text-primary-400">Loading...</p>
                                                    ) : priceData ? (
                                                        <p className={cn(
                                                            "font-medium",
                                                            parseFloat(String(priceData.change)) >= 0 ? "text-green-400" : "text-red-400"
                                                        )}>
                                                            {parseFloat(String(priceData.change_percent)).toFixed(2)}%
                                                        </p>
                                                    ) : (
                                                        <p className="text-xs text-primary-400">Click for price</p>
                                                    )}
                                                </div>
                                            </div>
                                        );
                                    })
                                )}
                                {activeTab !== "watchlist" && filteredSymbols().length > 50 && (
                                    <p className="text-center text-dark-400 text-sm py-2">
                                        +{filteredSymbols().length - 50} more symbols (use search to find more)
                                    </p>
                                )}
                            </div>
                        </CardContent>
                    </Card>
                </div>
            </div>
        </DashboardLayout>
    );
}
