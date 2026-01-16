"use client";

import { Bell, Search, User } from "lucide-react";
import { useAuthStore } from "@/lib/store";

export function Header() {
    const user = useAuthStore((state) => state.user);

    return (
        <header className="h-16 glass-dark border-b border-dark-700 flex items-center justify-between px-6">
            {/* Search */}
            <div className="flex items-center gap-4 flex-1 max-w-xl">
                <div className="relative flex-1">
                    <Search className="absolute left-3 top-1/2 -translate-y-1/2 h-4 w-4 text-dark-500" />
                    <input
                        type="text"
                        placeholder="Search symbols, news, or commands..."
                        className="w-full pl-10 pr-4 py-2 bg-dark-800/50 border border-dark-700 rounded-lg text-sm text-dark-200 placeholder-dark-500 focus:outline-none focus:border-primary-500/50 focus:ring-1 focus:ring-primary-500/25 transition-all"
                    />
                </div>
            </div>

            {/* Right section */}
            <div className="flex items-center gap-4">
                {/* Notifications */}
                <button className="relative p-2 rounded-lg hover:bg-dark-700/50 transition-colors">
                    <Bell className="h-5 w-5 text-dark-400" />
                    <span className="absolute top-1 right-1 h-2 w-2 bg-primary-500 rounded-full"></span>
                </button>

                {/* User menu */}
                <div className="flex items-center gap-3 pl-4 border-l border-dark-700">
                    <div className="h-8 w-8 rounded-full bg-gradient-to-br from-primary-500 to-primary-700 flex items-center justify-center">
                        <User className="h-4 w-4 text-white" />
                    </div>
                    <div className="hidden sm:block">
                        <p className="text-sm font-medium text-dark-200">
                            {user?.email || "Guest"}
                        </p>
                        <p className="text-xs text-dark-500">Paper Trading</p>
                    </div>
                </div>
            </div>
        </header>
    );
}
