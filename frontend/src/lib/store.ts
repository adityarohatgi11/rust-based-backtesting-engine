import { create } from "zustand";
import { persist } from "zustand/middleware";

interface User {
    id: string;
    email: string;
}

interface AuthState {
    user: User | null;
    accessToken: string | null;
    refreshToken: string | null;
    isAuthenticated: boolean;
    login: (user: User, accessToken: string, refreshToken: string) => void;
    logout: () => void;
    setTokens: (accessToken: string, refreshToken: string) => void;
}

export const useAuthStore = create<AuthState>()(
    persist(
        (set) => ({
            user: null,
            accessToken: null,
            refreshToken: null,
            isAuthenticated: false,
            login: (user, accessToken, refreshToken) =>
                set({
                    user,
                    accessToken,
                    refreshToken,
                    isAuthenticated: true,
                }),
            logout: () =>
                set({
                    user: null,
                    accessToken: null,
                    refreshToken: null,
                    isAuthenticated: false,
                }),
            setTokens: (accessToken, refreshToken) =>
                set({ accessToken, refreshToken }),
        }),
        {
            name: "auth-storage",
            partialize: (state) => ({
                user: state.user,
                accessToken: state.accessToken,
                refreshToken: state.refreshToken,
                isAuthenticated: state.isAuthenticated,
            }),
        }
    )
);

// Portfolio store
interface Position {
    symbol: string;
    quantity: number;
    avgCost: number;
    currentPrice: number;
    pnl: number;
    pnlPercent: number;
}

interface PortfolioState {
    totalValue: number;
    cashBalance: number;
    positionsValue: number;
    dayPnl: number;
    dayPnlPercent: number;
    positions: Position[];
    setPortfolio: (data: Partial<PortfolioState>) => void;
}

export const usePortfolioStore = create<PortfolioState>((set) => ({
    totalValue: 0,
    cashBalance: 0,
    positionsValue: 0,
    dayPnl: 0,
    dayPnlPercent: 0,
    positions: [],
    setPortfolio: (data) => set((state) => ({ ...state, ...data })),
}));

// Watchlist store
interface WatchlistState {
    symbols: string[];
    addSymbol: (symbol: string) => void;
    removeSymbol: (symbol: string) => void;
    setSymbols: (symbols: string[]) => void;
}

export const useWatchlistStore = create<WatchlistState>()(
    persist(
        (set) => ({
            symbols: ["AAPL", "GOOGL", "MSFT", "BTC", "ETH"],
            addSymbol: (symbol) =>
                set((state) => ({
                    symbols: state.symbols.includes(symbol.toUpperCase())
                        ? state.symbols
                        : [...state.symbols, symbol.toUpperCase()],
                })),
            removeSymbol: (symbol) =>
                set((state) => ({
                    symbols: state.symbols.filter((s) => s !== symbol.toUpperCase()),
                })),
            setSymbols: (symbols) => set({ symbols }),
        }),
        {
            name: "watchlist-storage",
        }
    )
);
