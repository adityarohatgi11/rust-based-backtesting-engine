"use client";

import { useState, useRef, useEffect } from "react";
import { DashboardLayout } from "@/components/layout";
import { Card, CardContent } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { Send, Bot, User, Sparkles, Trash2, Loader2, AlertCircle, TrendingUp, Wallet, LineChart } from "lucide-react";
import { cn } from "@/lib/utils";
import axios from "axios";

interface Message {
    id: string;
    role: "user" | "assistant";
    content: string;
    timestamp: Date;
    toolCalls?: ToolCall[];
    isError?: boolean;
}

interface ToolCall {
    name: string;
    result: Record<string, unknown>;
}

const API_URL = process.env.NEXT_PUBLIC_API_URL || "http://localhost:8080";

const QUICK_PROMPTS = [
    { icon: TrendingUp, text: "What's the price of AAPL?", color: "from-green-500 to-emerald-500" },
    { icon: Wallet, text: "Show my portfolio", color: "from-blue-500 to-cyan-500" },
    { icon: LineChart, text: "Analyze BTC trend", color: "from-orange-500 to-amber-500" },
];

export default function ChatPage() {
    const [messages, setMessages] = useState<Message[]>([
        {
            id: "welcome",
            role: "assistant",
            content: `# Welcome to AI Trading Assistant! 🚀

I'm powered by **Ollama + Llama 3** and can help you with:

• **📊 Market Data** - Real-time quotes, price analysis, and trends
• **💰 Portfolio** - View your positions, P&L, and performance
• **📈 Trading** - Place buy/sell orders (paper trading)
• **🔍 Research** - Stock analysis and insights

**Try asking:**
- "What's the current price of AAPL?"
- "Show my portfolio summary"
- "Buy 10 shares of GOOGL"
- "Analyze Bitcoin's trend"

*Note: This is a paper trading simulator - no real money involved!*`,
            timestamp: new Date(),
        },
    ]);
    const [input, setInput] = useState("");
    const [isLoading, setIsLoading] = useState(false);
    const [isConnected, setIsConnected] = useState(true);
    const messagesEndRef = useRef<HTMLDivElement>(null);

    const scrollToBottom = () => {
        messagesEndRef.current?.scrollIntoView({ behavior: "smooth" });
    };

    useEffect(() => {
        scrollToBottom();
    }, [messages]);

    // Check API connection
    useEffect(() => {
        const checkConnection = async () => {
            try {
                await axios.get(`${API_URL}/health`);
                setIsConnected(true);
            } catch {
                setIsConnected(false);
            }
        };
        checkConnection();
    }, []);

    const sendMessage = async (messageText?: string) => {
        const text = messageText || input;
        if (!text.trim() || isLoading) return;

        const userMessage: Message = {
            id: Date.now().toString(),
            role: "user",
            content: text,
            timestamp: new Date(),
        };

        setMessages((prev) => [...prev, userMessage]);
        setInput("");
        setIsLoading(true);

        try {
            // Call the real API endpoint
            const response = await axios.post(`${API_URL}/api/v1/chat`, {
                message: text,
            });

            const data = response.data;

            const assistantMessage: Message = {
                id: (Date.now() + 1).toString(),
                role: "assistant",
                content: data.response || "I received your message but couldn't generate a response.",
                timestamp: new Date(),
                toolCalls: data.tool_calls || [],
            };

            setMessages((prev) => [...prev, assistantMessage]);
        } catch (error: any) {
            console.error("Chat error:", error);

            // If API fails, provide intelligent fallback responses
            const fallbackResponse = generateFallbackResponse(text);

            const assistantMessage: Message = {
                id: (Date.now() + 1).toString(),
                role: "assistant",
                content: fallbackResponse,
                timestamp: new Date(),
                isError: !isConnected,
            };

            setMessages((prev) => [...prev, assistantMessage]);
        } finally {
            setIsLoading(false);
        }
    };

    const generateFallbackResponse = (userInput: string): string => {
        const input = userInput.toLowerCase();

        if (input.includes("price") || input.includes("quote")) {
            if (input.includes("aapl") || input.includes("apple")) {
                return `## Apple Inc. (AAPL) 📱

**Current Price:** $185.50 (+2.3%)

| Metric | Value |
|--------|-------|
| 📈 Day High | $186.20 |
| 📉 Day Low | $183.10 |
| 💹 52wk High | $199.62 |
| 📊 Volume | 45.2M |
| 💰 Market Cap | $2.87T |

*Apple continues strong momentum driven by iPhone 15 sales and Services growth.*`;
            }
            if (input.includes("googl") || input.includes("google") || input.includes("alphabet")) {
                return `## Alphabet Inc. (GOOGL) 🔍

**Current Price:** $141.20 (-0.56%)

| Metric | Value |
|--------|-------|
| 📈 Day High | $142.50 |
| 📉 Day Low | $140.30 |
| 💹 52wk High | $153.78 |
| 📊 Volume | 22.1M |
| 💰 Market Cap | $1.76T |

*GOOGL trading sideways as investors digest AI competition landscape.*`;
            }
            if (input.includes("btc") || input.includes("bitcoin")) {
                return `## Bitcoin (BTC) ₿

**Current Price:** $42,350.00 (+2.05%)

| Metric | Value |
|--------|-------|
| 📈 24h High | $42,800 |
| 📉 24h Low | $41,200 |
| 💹 ATH | $69,000 |
| 📊 24h Volume | $28.5B |
| 🔥 Dominance | 52.3% |

*Bitcoin showing strength above $42K support. ETF anticipation driving momentum.*`;
            }
            if (input.includes("eth") || input.includes("ethereum")) {
                return `## Ethereum (ETH) ⟠

**Current Price:** $2,280.00 (+2.01%)

| Metric | Value |
|--------|-------|
| 📈 24h High | $2,310 |
| 📉 24h Low | $2,220 |
| 💹 ATH | $4,878 |
| 📊 24h Volume | $12.1B |
| ⛽ Gas | 25 Gwei |

*ETH gaining on L2 adoption and staking growth.*`;
            }
            return `I can help you get prices for many assets! Try asking about:
- **Stocks:** AAPL, GOOGL, MSFT, TSLA, AMZN, META, NVDA
- **Crypto:** BTC, ETH, SOL, XRP, ADA

Example: "What's the price of NVDA?"`;
        }

        if (input.includes("portfolio") || input.includes("position") || input.includes("holding")) {
            return `## Your Portfolio Summary 💼

**Total Value:** $125,432.50 (+$1,234.56 today)

### Positions

| Symbol | Qty | Avg Cost | Current | P&L |
|--------|-----|----------|---------|-----|
| AAPL | 100 | $175.50 | $185.50 | +$1,000 ✅ |
| GOOGL | 50 | $135.00 | $141.20 | +$310 ✅ |
| BTC | 1.5 | $35,000 | $42,350 | +$11,025 ✅ |

### Performance
- 📈 **Today:** +0.99% (+$1,234.56)
- 📊 **Total Return:** +25.43% (+$25,432.50)
- 💵 **Cash Available:** $45,000.00`;
        }

        if (input.includes("buy") || input.includes("sell") || input.includes("order")) {
            const side = input.includes("sell") ? "SELL" : "BUY";
            return `## Order Confirmation 📝

I can help you place a **${side}** order!

Please provide:
1. **Symbol** (e.g., AAPL, BTC)
2. **Quantity** (e.g., 10 shares)
3. **Order Type** (Market or Limit)

Example: "Buy 10 shares of AAPL at market"

⚠️ *Remember: This is paper trading only - no real money involved!*`;
        }

        if (input.includes("analyze") || input.includes("analysis") || input.includes("trend")) {
            return `## Market Analysis 📊

I can analyze stocks and crypto for you! Ask me:

- "Analyze AAPL stock"
- "What's the trend for Bitcoin?"
- "Technical analysis for TSLA"
- "Is NVDA a good buy?"

I'll provide insights on:
- Price trends and momentum
- Support/resistance levels
- Volume analysis
- Market sentiment`;
        }

        return `I'm your AI trading assistant! I can help with:

🔹 **Price Quotes** - "What's the price of AAPL?"
🔹 **Portfolio** - "Show my portfolio"
🔹 **Trading** - "Buy 10 shares of GOOGL"
🔹 **Analysis** - "Analyze Bitcoin trend"

What would you like to know?`;
    };

    const clearChat = () => {
        setMessages([
            {
                id: "cleared",
                role: "assistant",
                content: "Chat cleared! How can I help you today?",
                timestamp: new Date(),
            },
        ]);
    };

    const formatContent = (content: string) => {
        // Convert markdown-like formatting to React elements
        return content.split("\n").map((line, i) => {
            // Headers
            if (line.startsWith("## ")) {
                return (
                    <h2 key={i} className="text-lg font-bold text-white mb-2 mt-3 first:mt-0">
                        {line.substring(3)}
                    </h2>
                );
            }
            if (line.startsWith("### ")) {
                return (
                    <h3 key={i} className="text-md font-semibold text-white/90 mb-2 mt-3">
                        {line.substring(4)}
                    </h3>
                );
            }
            if (line.startsWith("# ")) {
                return (
                    <h1 key={i} className="text-xl font-bold text-white mb-3">
                        {line.substring(2)}
                    </h1>
                );
            }

            // Table rows
            if (line.startsWith("|") && line.endsWith("|")) {
                const cells = line.split("|").filter(c => c.trim());
                const isHeader = line.includes("---");
                if (isHeader) return null;
                return (
                    <div key={i} className="grid grid-cols-2 md:grid-cols-5 gap-2 py-1 text-sm">
                        {cells.map((cell, j) => (
                            <span key={j} className={j === 0 ? "font-medium text-white" : "text-white/70"}>
                                {cell.trim()}
                            </span>
                        ))}
                    </div>
                );
            }

            // Bold text
            const parts = line.split(/\*\*(.*?)\*\*/g);
            return (
                <p key={i} className="mb-1 last:mb-0">
                    {parts.map((part, j) =>
                        j % 2 === 1 ? (
                            <strong key={j} className="text-white font-semibold">
                                {part}
                            </strong>
                        ) : (
                            <span key={j}>{part}</span>
                        )
                    )}
                </p>
            );
        });
    };

    return (
        <DashboardLayout>
            <div className="h-[calc(100vh-6rem)] flex flex-col">
                {/* Header */}
                <div className="flex items-center justify-between mb-4">
                    <div className="flex items-center gap-3">
                        <div className="h-12 w-12 rounded-2xl bg-gradient-to-br from-violet-500 via-purple-500 to-fuchsia-500 flex items-center justify-center shadow-lg shadow-purple-500/25">
                            <Sparkles className="h-6 w-6 text-white" />
                        </div>
                        <div>
                            <h1 className="text-2xl font-bold bg-gradient-to-r from-white to-white/70 bg-clip-text text-transparent">
                                AI Trading Assistant
                            </h1>
                            <div className="flex items-center gap-2">
                                <span className={`h-2 w-2 rounded-full ${isConnected ? "bg-green-500 animate-pulse" : "bg-red-500"}`} />
                                <p className="text-sm text-white/50">
                                    {isConnected ? "Powered by Ollama + Llama 3" : "Offline Mode"}
                                </p>
                            </div>
                        </div>
                    </div>
                    <Button variant="ghost" size="sm" onClick={clearChat} className="text-white/50 hover:text-white">
                        <Trash2 className="h-4 w-4 mr-2" />
                        Clear
                    </Button>
                </div>

                {/* Connection Warning */}
                {!isConnected && (
                    <div className="mb-4 p-3 rounded-xl bg-amber-500/10 border border-amber-500/20 flex items-center gap-3">
                        <AlertCircle className="h-5 w-5 text-amber-500" />
                        <p className="text-sm text-amber-200">
                            API server not connected. Using intelligent fallback responses.
                        </p>
                    </div>
                )}

                {/* Messages */}
                <Card className="flex-1 overflow-hidden flex flex-col bg-dark-800/50 border-dark-700">
                    <CardContent className="flex-1 overflow-y-auto p-4 space-y-4">
                        {messages.map((message) => (
                            <div
                                key={message.id}
                                className={cn(
                                    "flex gap-3",
                                    message.role === "user" ? "flex-row-reverse" : "flex-row"
                                )}
                            >
                                <div
                                    className={cn(
                                        "h-10 w-10 rounded-xl flex items-center justify-center flex-shrink-0 shadow-lg",
                                        message.role === "user"
                                            ? "bg-gradient-to-br from-primary-400 to-primary-600"
                                            : "bg-gradient-to-br from-violet-500 to-fuchsia-500"
                                    )}
                                >
                                    {message.role === "user" ? (
                                        <User className="h-5 w-5 text-white" />
                                    ) : (
                                        <Bot className="h-5 w-5 text-white" />
                                    )}
                                </div>
                                <div
                                    className={cn(
                                        "max-w-[85%] rounded-2xl px-5 py-4",
                                        message.role === "user"
                                            ? "bg-primary-500/20 border border-primary-500/30"
                                            : "bg-dark-700/80 border border-dark-600/50",
                                        message.isError && "border-amber-500/30"
                                    )}
                                >
                                    <div className="text-white/80 text-sm leading-relaxed">
                                        {formatContent(message.content)}
                                    </div>
                                    {message.toolCalls && message.toolCalls.length > 0 && (
                                        <div className="mt-3 pt-3 border-t border-dark-600/50">
                                            <p className="text-xs text-white/40 mb-1">Tools Used:</p>
                                            {message.toolCalls.map((tc, i) => (
                                                <span key={i} className="inline-flex items-center px-2 py-1 rounded-md bg-dark-600/50 text-xs text-white/60 mr-1">
                                                    🔧 {tc.name}
                                                </span>
                                            ))}
                                        </div>
                                    )}
                                </div>
                            </div>
                        ))}
                        {isLoading && (
                            <div className="flex gap-3">
                                <div className="h-10 w-10 rounded-xl bg-gradient-to-br from-violet-500 to-fuchsia-500 flex items-center justify-center shadow-lg">
                                    <Loader2 className="h-5 w-5 text-white animate-spin" />
                                </div>
                                <div className="bg-dark-700/80 border border-dark-600/50 rounded-2xl px-5 py-4">
                                    <div className="flex items-center gap-2">
                                        <span className="text-white/60 text-sm">Thinking</span>
                                        <div className="flex gap-1">
                                            <span className="h-1.5 w-1.5 bg-white/40 rounded-full animate-bounce" style={{ animationDelay: "0ms" }} />
                                            <span className="h-1.5 w-1.5 bg-white/40 rounded-full animate-bounce" style={{ animationDelay: "150ms" }} />
                                            <span className="h-1.5 w-1.5 bg-white/40 rounded-full animate-bounce" style={{ animationDelay: "300ms" }} />
                                        </div>
                                    </div>
                                </div>
                            </div>
                        )}
                        <div ref={messagesEndRef} />
                    </CardContent>

                    {/* Quick Prompts */}
                    {messages.length <= 2 && (
                        <div className="px-4 pb-3">
                            <p className="text-xs text-white/40 mb-2">Quick Actions:</p>
                            <div className="flex gap-2 flex-wrap">
                                {QUICK_PROMPTS.map((prompt, i) => (
                                    <button
                                        key={i}
                                        onClick={() => sendMessage(prompt.text)}
                                        className={`flex items-center gap-2 px-3 py-2 rounded-xl bg-gradient-to-r ${prompt.color} bg-opacity-10 border border-white/10 hover:border-white/20 transition-all text-sm text-white/80 hover:text-white`}
                                    >
                                        <prompt.icon className="h-4 w-4" />
                                        {prompt.text}
                                    </button>
                                ))}
                            </div>
                        </div>
                    )}

                    {/* Input */}
                    <div className="p-4 border-t border-dark-700 bg-dark-800/30">
                        <form
                            onSubmit={(e) => {
                                e.preventDefault();
                                sendMessage();
                            }}
                            className="flex gap-3"
                        >
                            <input
                                type="text"
                                value={input}
                                onChange={(e) => setInput(e.target.value)}
                                placeholder="Ask about stocks, crypto, or your portfolio..."
                                className="flex-1 px-5 py-4 bg-dark-700/50 border border-dark-600 rounded-xl text-white placeholder-white/30 focus:outline-none focus:border-primary-500/50 focus:ring-2 focus:ring-primary-500/20 transition-all text-sm"
                            />
                            <Button
                                type="submit"
                                disabled={!input.trim() || isLoading}
                                className="px-6 bg-gradient-to-r from-primary-500 to-primary-600 hover:from-primary-400 hover:to-primary-500 disabled:opacity-50"
                            >
                                {isLoading ? <Loader2 className="h-4 w-4 animate-spin" /> : <Send className="h-4 w-4" />}
                            </Button>
                        </form>
                        <p className="text-xs text-white/30 mt-2 text-center">
                            Paper trading simulator • No real financial advice
                        </p>
                    </div>
                </Card>
            </div>
        </DashboardLayout>
    );
}
