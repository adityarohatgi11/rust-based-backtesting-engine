import Link from "next/link";
import { TrendingUp, ArrowRight, Zap, Shield, Bot, BarChart3 } from "lucide-react";
import { Button } from "@/components/ui/button";

export default function HomePage() {
    return (
        <div className="min-h-screen">
            {/* Hero Section */}
            <header className="relative overflow-hidden">
                {/* Gradient background */}
                <div className="absolute inset-0 bg-gradient-radial from-primary-500/20 via-transparent to-transparent" />

                <nav className="relative z-10 flex items-center justify-between p-6 max-w-7xl mx-auto">
                    <div className="flex items-center gap-2">
                        <TrendingUp className="h-8 w-8 text-primary-500" />
                        <span className="text-xl font-bold text-gradient">TradingAI</span>
                    </div>
                    <div className="flex items-center gap-4">
                        <Link href="/login">
                            <Button variant="ghost">Sign in</Button>
                        </Link>
                        <Link href="/register">
                            <Button>Get Started</Button>
                        </Link>
                    </div>
                </nav>

                <div className="relative z-10 max-w-7xl mx-auto px-6 py-24 text-center">
                    <div className="inline-flex items-center gap-2 px-4 py-2 rounded-full bg-primary-500/10 border border-primary-500/20 text-primary-400 text-sm mb-8">
                        <Zap className="h-4 w-4" />
                        AI-Powered Paper Trading Platform
                    </div>

                    <h1 className="text-5xl md:text-7xl font-bold text-dark-100 mb-6 leading-tight">
                        Trade Smarter with{" "}
                        <span className="text-gradient">AI Insights</span>
                    </h1>

                    <p className="text-xl text-dark-400 max-w-2xl mx-auto mb-10">
                        A high-performance trading simulator with real-time market data,
                        AI-powered analysis, and a beautiful interface. Practice trading
                        stocks and crypto risk-free.
                    </p>

                    <div className="flex items-center justify-center gap-4">
                        <Link href="/register">
                            <Button size="lg" className="gap-2">
                                Start Trading Free
                                <ArrowRight className="h-4 w-4" />
                            </Button>
                        </Link>
                        <Link href="/login">
                            <Button size="lg" variant="outline">
                                View Demo
                            </Button>
                        </Link>
                    </div>

                    {/* Stats */}
                    <div className="grid grid-cols-3 gap-8 max-w-2xl mx-auto mt-16">
                        <div>
                            <p className="text-3xl font-bold text-gradient">$0</p>
                            <p className="text-dark-400 text-sm">Forever Free</p>
                        </div>
                        <div>
                            <p className="text-3xl font-bold text-gradient">&lt;50ms</p>
                            <p className="text-dark-400 text-sm">API Latency</p>
                        </div>
                        <div>
                            <p className="text-3xl font-bold text-gradient">24/7</p>
                            <p className="text-dark-400 text-sm">Crypto Markets</p>
                        </div>
                    </div>
                </div>
            </header>

            {/* Features Section */}
            <section className="py-24 px-6">
                <div className="max-w-7xl mx-auto">
                    <h2 className="text-3xl font-bold text-center text-dark-100 mb-4">
                        Everything You Need to Trade
                    </h2>
                    <p className="text-dark-400 text-center max-w-2xl mx-auto mb-16">
                        Built with Rust for performance and React for a beautiful experience
                    </p>

                    <div className="grid md:grid-cols-3 gap-8">
                        <div className="glass rounded-2xl p-8 hover:border-primary-500/30 transition-all">
                            <div className="h-12 w-12 rounded-xl bg-primary-500/20 flex items-center justify-center mb-6">
                                <Bot className="h-6 w-6 text-primary-500" />
                            </div>
                            <h3 className="text-xl font-semibold text-dark-100 mb-3">
                                AI Trading Assistant
                            </h3>
                            <p className="text-dark-400">
                                Get real-time insights, market analysis, and trading suggestions
                                from our AI assistant powered by local LLMs.
                            </p>
                        </div>

                        <div className="glass rounded-2xl p-8 hover:border-primary-500/30 transition-all">
                            <div className="h-12 w-12 rounded-xl bg-blue-500/20 flex items-center justify-center mb-6">
                                <BarChart3 className="h-6 w-6 text-blue-500" />
                            </div>
                            <h3 className="text-xl font-semibold text-dark-100 mb-3">
                                Real-Time Data
                            </h3>
                            <p className="text-dark-400">
                                Live prices from Binance for crypto and Yahoo Finance for stocks.
                                Full order book and trade history.
                            </p>
                        </div>

                        <div className="glass rounded-2xl p-8 hover:border-primary-500/30 transition-all">
                            <div className="h-12 w-12 rounded-xl bg-purple-500/20 flex items-center justify-center mb-6">
                                <Shield className="h-6 w-6 text-purple-500" />
                            </div>
                            <h3 className="text-xl font-semibold text-dark-100 mb-3">
                                Safe Paper Trading
                            </h3>
                            <p className="text-dark-400">
                                Practice with $100,000 in virtual money. Test strategies
                                without risking real capital.
                            </p>
                        </div>
                    </div>
                </div>
            </section>

            {/* CTA Section */}
            <section className="py-24 px-6">
                <div className="max-w-4xl mx-auto glass rounded-3xl p-12 text-center relative overflow-hidden">
                    <div className="absolute inset-0 bg-gradient-glow opacity-50" />
                    <div className="relative z-10">
                        <h2 className="text-3xl font-bold text-dark-100 mb-4">
                            Ready to Start Trading?
                        </h2>
                        <p className="text-dark-400 mb-8">
                            Create a free account and get $100,000 in virtual money to practice with.
                        </p>
                        <Link href="/register">
                            <Button size="lg" className="gap-2">
                                Create Free Account
                                <ArrowRight className="h-4 w-4" />
                            </Button>
                        </Link>
                    </div>
                </div>
            </section>

            {/* Footer */}
            <footer className="py-8 px-6 border-t border-dark-800">
                <div className="max-w-7xl mx-auto flex items-center justify-between">
                    <div className="flex items-center gap-2">
                        <TrendingUp className="h-5 w-5 text-primary-500" />
                        <span className="font-semibold text-dark-300">TradingAI</span>
                    </div>
                    <p className="text-sm text-dark-500">
                        Paper trading only. Not financial advice.
                    </p>
                </div>
            </footer>
        </div>
    );
}
