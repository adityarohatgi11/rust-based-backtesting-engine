// Frontend Unit Tests - Store

import { useAuthStore, usePortfolioStore, useWatchlistStore } from '@/lib/store';

// Reset stores before each test
beforeEach(() => {
    useAuthStore.setState({
        user: null,
        accessToken: null,
        refreshToken: null,
        isAuthenticated: false,
    });

    usePortfolioStore.setState({
        totalValue: 0,
        cashBalance: 0,
        positionsValue: 0,
        dayPnl: 0,
        dayPnlPercent: 0,
        positions: [],
    });

    useWatchlistStore.setState({
        symbols: ['AAPL', 'GOOGL', 'MSFT', 'BTC', 'ETH'],
    });
});

describe('AuthStore', () => {
    it('starts unauthenticated', () => {
        const state = useAuthStore.getState();
        expect(state.isAuthenticated).toBe(false);
        expect(state.user).toBeNull();
    });

    it('login sets user and tokens', () => {
        const user = { id: '123', email: 'test@example.com' };
        const accessToken = 'access_token';
        const refreshToken = 'refresh_token';

        useAuthStore.getState().login(user, accessToken, refreshToken);

        const state = useAuthStore.getState();
        expect(state.isAuthenticated).toBe(true);
        expect(state.user).toEqual(user);
        expect(state.accessToken).toBe(accessToken);
        expect(state.refreshToken).toBe(refreshToken);
    });

    it('logout clears state', () => {
        // Login first
        useAuthStore.getState().login(
            { id: '123', email: 'test@example.com' },
            'token',
            'refresh'
        );

        // Logout
        useAuthStore.getState().logout();

        const state = useAuthStore.getState();
        expect(state.isAuthenticated).toBe(false);
        expect(state.user).toBeNull();
        expect(state.accessToken).toBeNull();
    });

    it('setTokens updates tokens', () => {
        useAuthStore.getState().setTokens('new_access', 'new_refresh');

        const state = useAuthStore.getState();
        expect(state.accessToken).toBe('new_access');
        expect(state.refreshToken).toBe('new_refresh');
    });
});

describe('PortfolioStore', () => {
    it('starts with zero values', () => {
        const state = usePortfolioStore.getState();
        expect(state.totalValue).toBe(0);
        expect(state.positions).toEqual([]);
    });

    it('setPortfolio updates state', () => {
        usePortfolioStore.getState().setPortfolio({
            totalValue: 100000,
            cashBalance: 25000,
            positionsValue: 75000,
        });

        const state = usePortfolioStore.getState();
        expect(state.totalValue).toBe(100000);
        expect(state.cashBalance).toBe(25000);
    });

    it('setPortfolio merges partial updates', () => {
        // Set initial state
        usePortfolioStore.getState().setPortfolio({
            totalValue: 100000,
            cashBalance: 25000,
        });

        // Update only cash
        usePortfolioStore.getState().setPortfolio({
            cashBalance: 30000,
        });

        const state = usePortfolioStore.getState();
        expect(state.totalValue).toBe(100000); // Unchanged
        expect(state.cashBalance).toBe(30000); // Updated
    });
});

describe('WatchlistStore', () => {
    it('has default symbols', () => {
        const state = useWatchlistStore.getState();
        expect(state.symbols).toContain('AAPL');
        expect(state.symbols).toContain('BTC');
    });

    it('addSymbol adds new symbol', () => {
        useWatchlistStore.getState().addSymbol('TSLA');

        const state = useWatchlistStore.getState();
        expect(state.symbols).toContain('TSLA');
    });

    it('addSymbol uppercases symbol', () => {
        useWatchlistStore.getState().addSymbol('tsla');

        const state = useWatchlistStore.getState();
        expect(state.symbols).toContain('TSLA');
    });

    it('addSymbol prevents duplicates', () => {
        const initialLength = useWatchlistStore.getState().symbols.length;

        useWatchlistStore.getState().addSymbol('AAPL'); // Already exists

        expect(useWatchlistStore.getState().symbols.length).toBe(initialLength);
    });

    it('removeSymbol removes symbol', () => {
        useWatchlistStore.getState().removeSymbol('AAPL');

        const state = useWatchlistStore.getState();
        expect(state.symbols).not.toContain('AAPL');
    });

    it('setSymbols replaces all symbols', () => {
        useWatchlistStore.getState().setSymbols(['NEW1', 'NEW2']);

        const state = useWatchlistStore.getState();
        expect(state.symbols).toEqual(['NEW1', 'NEW2']);
    });
});
