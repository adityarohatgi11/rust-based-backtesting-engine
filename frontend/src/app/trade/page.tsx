"use client";

import { useState } from "react";
import { DashboardLayout } from "@/components/layout";
import { Card, CardHeader, CardTitle, CardContent } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import {
    TrendingUp,
    TrendingDown,
    ArrowUpRight,
    ArrowDownRight,
} from "lucide-react";
import { formatCurrency, formatPercent, cn } from "@/lib/utils";

// Mock order book data
const orderBook = {
    bids: [
        { price: 150.20, quantity: 500 },
        { price: 150.15, quantity: 1200 },
        { price: 150.10, quantity: 800 },
        { price: 150.05, quantity: 2500 },
        { price: 150.00, quantity: 3000 },
    ],
    asks: [
        { price: 150.25, quantity: 450 },
        { price: 150.30, quantity: 900 },
        { price: 150.35, quantity: 600 },
        { price: 150.40, quantity: 1800 },
        { price: 150.45, quantity: 2200 },
    ],
};

const recentTrades = [
    { price: 150.25, quantity: 100, side: "buy", time: "10:42:15" },
    { price: 150.24, quantity: 250, side: "sell", time: "10:42:12" },
    { price: 150.25, quantity: 50, side: "buy", time: "10:42:08" },
    { price: 150.23, quantity: 175, side: "sell", time: "10:42:05" },
    { price: 150.24, quantity: 300, side: "buy", time: "10:42:01" },
];

export default function TradePage() {
    const [symbol, setSymbol] = useState("AAPL");
    const [side, setSide] = useState<"buy" | "sell">("buy");
    const [orderType, setOrderType] = useState<"market" | "limit">("market");
    const [quantity, setQuantity] = useState("");
    const [limitPrice, setLimitPrice] = useState("");

    const currentQuote = {
        symbol: "AAPL",
        name: "Apple Inc.",
        price: 150.25,
        change: 2.35,
        changePercent: 1.59,
        high: 152.00,
        low: 148.50,
        volume: "52.3M",
    };

    const handleSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        // Would submit order to API
        alert(
            `Order submitted: ${side.toUpperCase()} ${quantity} ${symbol} at ${orderType === "market" ? "Market" : `$${limitPrice}`
            }`
        );
    };

    return (
        <DashboardLayout>
            <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
                {/* Main trading area */}
                <div className="lg:col-span-2 space-y-6">
                    {/* Symbol header */}
                    <Card>
                        <CardContent className="py-4">
                            <div className="flex items-center justify-between">
                                <div className="flex items-center gap-4">
                                    <div className="h-12 w-12 rounded-xl bg-dark-700 flex items-center justify-center text-lg font-bold text-dark-200">
                                        {symbol.slice(0, 2)}
                                    </div>
                                    <div>
                                        <h1 className="text-2xl font-bold text-dark-100">{symbol}</h1>
                                        <p className="text-dark-400">{currentQuote.name}</p>
                                    </div>
                                </div>
                                <div className="text-right">
                                    <p className="text-3xl font-bold text-dark-100">
                                        {formatCurrency(currentQuote.price)}
                                    </p>
                                    <div
                                        className={cn(
                                            "flex items-center justify-end gap-1",
                                            currentQuote.change >= 0 ? "text-green-400" : "text-red-400"
                                        )}
                                    >
                                        {currentQuote.change >= 0 ? (
                                            <ArrowUpRight className="h-4 w-4" />
                                        ) : (
                                            <ArrowDownRight className="h-4 w-4" />
                                        )}
                                        <span>{formatPercent(currentQuote.changePercent)}</span>
                                        <span className="text-dark-400 ml-1">
                                            ({currentQuote.change >= 0 ? "+" : ""}
                                            {formatCurrency(currentQuote.change)})
                                        </span>
                                    </div>
                                </div>
                            </div>
                            <div className="grid grid-cols-3 gap-4 mt-4 pt-4 border-t border-dark-700">
                                <div>
                                    <p className="text-xs text-dark-500">Day High</p>
                                    <p className="text-dark-200">{formatCurrency(currentQuote.high)}</p>
                                </div>
                                <div>
                                    <p className="text-xs text-dark-500">Day Low</p>
                                    <p className="text-dark-200">{formatCurrency(currentQuote.low)}</p>
                                </div>
                                <div>
                                    <p className="text-xs text-dark-500">Volume</p>
                                    <p className="text-dark-200">{currentQuote.volume}</p>
                                </div>
                            </div>
                        </CardContent>
                    </Card>

                    {/* Chart placeholder */}
                    <Card className="h-80">
                        <CardHeader>
                            <CardTitle>Price Chart</CardTitle>
                        </CardHeader>
                        <CardContent className="h-full flex items-center justify-center">
                            <div className="text-center text-dark-500">
                                <TrendingUp className="h-16 w-16 mx-auto mb-4 opacity-50" />
                                <p>TradingView Chart would render here</p>
                                <p className="text-sm">Using lightweight-charts library</p>
                            </div>
                        </CardContent>
                    </Card>

                    {/* Order book and trades */}
                    <div className="grid grid-cols-2 gap-6">
                        <Card>
                            <CardHeader>
                                <CardTitle>Order Book</CardTitle>
                            </CardHeader>
                            <CardContent>
                                <div className="space-y-1 mb-4">
                                    {orderBook.asks.reverse().map((ask, i) => (
                                        <div key={i} className="flex justify-between text-sm">
                                            <span className="text-red-400">{formatCurrency(ask.price)}</span>
                                            <span className="text-dark-400">{ask.quantity}</span>
                                        </div>
                                    ))}
                                </div>
                                <div className="py-2 text-center border-y border-dark-700">
                                    <span className="text-lg font-bold text-dark-100">
                                        {formatCurrency(currentQuote.price)}
                                    </span>
                                </div>
                                <div className="space-y-1 mt-4">
                                    {orderBook.bids.map((bid, i) => (
                                        <div key={i} className="flex justify-between text-sm">
                                            <span className="text-green-400">{formatCurrency(bid.price)}</span>
                                            <span className="text-dark-400">{bid.quantity}</span>
                                        </div>
                                    ))}
                                </div>
                            </CardContent>
                        </Card>

                        <Card>
                            <CardHeader>
                                <CardTitle>Recent Trades</CardTitle>
                            </CardHeader>
                            <CardContent>
                                <div className="space-y-2">
                                    {recentTrades.map((trade, i) => (
                                        <div key={i} className="flex justify-between text-sm">
                                            <span
                                                className={
                                                    trade.side === "buy" ? "text-green-400" : "text-red-400"
                                                }
                                            >
                                                {formatCurrency(trade.price)}
                                            </span>
                                            <span className="text-dark-400">{trade.quantity}</span>
                                            <span className="text-dark-500">{trade.time}</span>
                                        </div>
                                    ))}
                                </div>
                            </CardContent>
                        </Card>
                    </div>
                </div>

                {/* Order form */}
                <div>
                    <Card>
                        <CardHeader>
                            <CardTitle>Place Order</CardTitle>
                        </CardHeader>
                        <CardContent>
                            <form onSubmit={handleSubmit} className="space-y-4">
                                {/* Buy/Sell toggle */}
                                <div className="grid grid-cols-2 gap-2">
                                    <button
                                        type="button"
                                        onClick={() => setSide("buy")}
                                        className={cn(
                                            "py-3 rounded-lg font-medium transition-all",
                                            side === "buy"
                                                ? "bg-green-500 text-white shadow-lg shadow-green-500/30"
                                                : "bg-dark-700 text-dark-400 hover:bg-dark-600"
                                        )}
                                    >
                                        Buy
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() => setSide("sell")}
                                        className={cn(
                                            "py-3 rounded-lg font-medium transition-all",
                                            side === "sell"
                                                ? "bg-red-500 text-white shadow-lg shadow-red-500/30"
                                                : "bg-dark-700 text-dark-400 hover:bg-dark-600"
                                        )}
                                    >
                                        Sell
                                    </button>
                                </div>

                                {/* Order type */}
                                <div className="grid grid-cols-2 gap-2">
                                    <button
                                        type="button"
                                        onClick={() => setOrderType("market")}
                                        className={cn(
                                            "py-2 rounded-lg text-sm font-medium transition-all",
                                            orderType === "market"
                                                ? "bg-primary-500/20 text-primary-400 border border-primary-500/50"
                                                : "bg-dark-700 text-dark-400 border border-dark-700"
                                        )}
                                    >
                                        Market
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() => setOrderType("limit")}
                                        className={cn(
                                            "py-2 rounded-lg text-sm font-medium transition-all",
                                            orderType === "limit"
                                                ? "bg-primary-500/20 text-primary-400 border border-primary-500/50"
                                                : "bg-dark-700 text-dark-400 border border-dark-700"
                                        )}
                                    >
                                        Limit
                                    </button>
                                </div>

                                <Input
                                    label="Quantity"
                                    type="number"
                                    placeholder="0"
                                    value={quantity}
                                    onChange={(e) => setQuantity(e.target.value)}
                                />

                                {orderType === "limit" && (
                                    <Input
                                        label="Limit Price"
                                        type="number"
                                        step="0.01"
                                        placeholder="0.00"
                                        value={limitPrice}
                                        onChange={(e) => setLimitPrice(e.target.value)}
                                    />
                                )}

                                {/* Order summary */}
                                <div className="p-4 bg-dark-700/50 rounded-lg space-y-2">
                                    <div className="flex justify-between text-sm">
                                        <span className="text-dark-400">Estimated Total</span>
                                        <span className="text-dark-100">
                                            {formatCurrency(
                                                Number(quantity) *
                                                (orderType === "limit"
                                                    ? Number(limitPrice) || currentQuote.price
                                                    : currentQuote.price)
                                            )}
                                        </span>
                                    </div>
                                    <div className="flex justify-between text-sm">
                                        <span className="text-dark-400">Available Cash</span>
                                        <span className="text-dark-100">{formatCurrency(25000)}</span>
                                    </div>
                                </div>

                                <Button
                                    type="submit"
                                    className="w-full"
                                    variant={side === "buy" ? "success" : "danger"}
                                    disabled={!quantity}
                                >
                                    {side === "buy" ? "Buy" : "Sell"} {symbol}
                                </Button>

                                <p className="text-xs text-dark-500 text-center">
                                    Paper trading only - no real money involved
                                </p>
                            </form>
                        </CardContent>
                    </Card>
                </div>
            </div>
        </DashboardLayout>
    );
}
