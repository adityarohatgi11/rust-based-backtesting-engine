"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import { cn } from "@/lib/utils";
import { useAuthStore } from "@/lib/store";
import {
    LayoutDashboard,
    LineChart,
    Wallet,
    MessageSquare,
    Settings,
    LogOut,
    TrendingUp,
    BarChart3,
} from "lucide-react";

const navigation = [
    { name: "Dashboard", href: "/dashboard", icon: LayoutDashboard },
    { name: "Trade", href: "/trade", icon: TrendingUp },
    { name: "Portfolio", href: "/portfolio", icon: Wallet },
    { name: "Charts", href: "/charts", icon: LineChart },
    { name: "Backtest", href: "/backtest", icon: BarChart3 },
    { name: "AI Assistant", href: "/chat", icon: MessageSquare },
];

export function Sidebar() {
    const pathname = usePathname();
    const logout = useAuthStore((state) => state.logout);

    return (
        <div className="flex h-screen w-64 flex-col glass-dark">
            {/* Logo */}
            <div className="flex h-16 items-center px-6 border-b border-dark-700">
                <TrendingUp className="h-8 w-8 text-primary-500" />
                <span className="ml-3 text-xl font-bold text-gradient">TradingAI</span>
            </div>

            {/* Navigation */}
            <nav className="flex-1 space-y-1 px-3 py-4">
                {navigation.map((item) => {
                    const isActive = pathname === item.href;
                    return (
                        <Link
                            key={item.name}
                            href={item.href}
                            className={cn(
                                "flex items-center gap-3 rounded-lg px-3 py-2.5 text-sm font-medium transition-all duration-200",
                                isActive
                                    ? "bg-primary-500/20 text-primary-400 shadow-glow-sm"
                                    : "text-dark-400 hover:bg-dark-700/50 hover:text-dark-200"
                            )}
                        >
                            <item.icon className="h-5 w-5" />
                            {item.name}
                        </Link>
                    );
                })}
            </nav>

            {/* Bottom section */}
            <div className="border-t border-dark-700 p-3 space-y-1">
                <Link
                    href="/settings"
                    className="flex items-center gap-3 rounded-lg px-3 py-2.5 text-sm font-medium text-dark-400 hover:bg-dark-700/50 hover:text-dark-200 transition-all duration-200"
                >
                    <Settings className="h-5 w-5" />
                    Settings
                </Link>
                <button
                    onClick={() => {
                        logout();
                        window.location.href = "/login";
                    }}
                    className="flex w-full items-center gap-3 rounded-lg px-3 py-2.5 text-sm font-medium text-dark-400 hover:bg-red-500/10 hover:text-red-400 transition-all duration-200"
                >
                    <LogOut className="h-5 w-5" />
                    Logout
                </button>
            </div>
        </div>
    );
}
