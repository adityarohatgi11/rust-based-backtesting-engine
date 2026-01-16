'use client';

import { useEffect, useRef, memo } from 'react';

interface TradingViewChartProps {
    symbol: string;
    interval?: string;
    theme?: 'light' | 'dark';
    height?: number;
    autosize?: boolean;
}

function TradingViewChartComponent({
    symbol,
    interval = 'D',
    theme = 'dark',
    height = 500,
    autosize = true,
}: TradingViewChartProps) {
    const containerRef = useRef<HTMLDivElement>(null);
    const widgetRef = useRef<any>(null);

    useEffect(() => {
        if (!containerRef.current) return;

        // Clear container before adding new widget
        containerRef.current.innerHTML = '';

        // Convert symbol format (e.g., "AAPL" -> "NASDAQ:AAPL", "BTC" -> "BINANCE:BTCUSDT")
        const getFormattedSymbol = (sym: string): string => {
            const cryptoSymbols = ['BTC', 'ETH', 'SOL', 'XRP', 'ADA', 'DOGE', 'DOT', 'AVAX'];
            if (cryptoSymbols.includes(sym.toUpperCase())) {
                return `BINANCE:${sym.toUpperCase()}USDT`;
            }
            // Default to NASDAQ for stocks
            return `NASDAQ:${sym.toUpperCase()}`;
        };

        const script = document.createElement('script');
        script.src = 'https://s3.tradingview.com/external-embedding/embed-widget-advanced-chart.js';
        script.type = 'text/javascript';
        script.async = true;
        script.innerHTML = JSON.stringify({
            symbol: getFormattedSymbol(symbol),
            interval: interval,
            timezone: 'exchange',
            theme: theme,
            style: '1',
            locale: 'en',
            enable_publishing: false,
            hide_top_toolbar: false,
            hide_legend: false,
            save_image: true,
            calendar: false,
            hide_volume: false,
            support_host: 'https://www.tradingview.com',
            height: autosize ? '100%' : height,
            width: '100%',
        });

        containerRef.current.appendChild(script);

        return () => {
            if (containerRef.current) {
                containerRef.current.innerHTML = '';
            }
        };
    }, [symbol, interval, theme, height, autosize]);

    return (
        <div className="tradingview-widget-container h-full w-full overflow-hidden">
            <div
                ref={containerRef}
                id={`tradingview_${symbol.replace(/[^a-zA-Z0-9]/g, '')}_${Date.now()}`}
                className="h-full w-full"
            />
        </div>
    );
}

export const TradingViewChart = memo(TradingViewChartComponent);

// Mini chart widget for dashboard/watchlist
interface MiniChartProps {
    symbol: string;
    theme?: 'light' | 'dark';
    height?: number;
}

function MiniChartComponent({ symbol, theme = 'dark', height = 200 }: MiniChartProps) {
    const containerRef = useRef<HTMLDivElement>(null);

    useEffect(() => {
        if (!containerRef.current) return;

        const getFormattedSymbol = (sym: string): string => {
            const cryptoSymbols = ['BTC', 'ETH', 'SOL', 'XRP', 'ADA'];
            if (cryptoSymbols.includes(sym.toUpperCase())) {
                return `BINANCE:${sym.toUpperCase()}USDT`;
            }
            return `NASDAQ:${sym.toUpperCase()}`;
        };

        const script = document.createElement('script');
        script.src = 'https://s3.tradingview.com/external-embedding/embed-widget-mini-symbol-overview.js';
        script.type = 'text/javascript';
        script.async = true;
        script.innerHTML = JSON.stringify({
            symbol: getFormattedSymbol(symbol),
            width: '100%',
            height: height,
            locale: 'en',
            dateRange: '1D',
            colorTheme: theme,
            isTransparent: true,
            autosize: false,
            largeChartUrl: '',
        });

        containerRef.current.innerHTML = '';
        containerRef.current.appendChild(script);

        return () => {
            if (containerRef.current) {
                containerRef.current.innerHTML = '';
            }
        };
    }, [symbol, theme, height]);

    return (
        <div
            ref={containerRef}
            className="tradingview-widget-container"
            style={{ height }}
        />
    );
}

export const MiniChart = memo(MiniChartComponent);

// Ticker tape widget
interface TickerTapeProps {
    symbols?: string[];
    theme?: 'light' | 'dark';
}

export function TickerTape({
    symbols = ['AAPL', 'GOOGL', 'MSFT', 'AMZN', 'TSLA', 'BTC', 'ETH'],
    theme = 'dark'
}: TickerTapeProps) {
    const containerRef = useRef<HTMLDivElement>(null);

    useEffect(() => {
        if (!containerRef.current) return;

        const formattedSymbols = symbols.map(sym => {
            const cryptoSymbols = ['BTC', 'ETH', 'SOL', 'XRP', 'ADA'];
            if (cryptoSymbols.includes(sym.toUpperCase())) {
                return { proName: `BINANCE:${sym}USDT`, title: sym };
            }
            return { proName: `NASDAQ:${sym}`, title: sym };
        });

        const script = document.createElement('script');
        script.src = 'https://s3.tradingview.com/external-embedding/embed-widget-ticker-tape.js';
        script.type = 'text/javascript';
        script.async = true;
        script.innerHTML = JSON.stringify({
            symbols: formattedSymbols,
            showSymbolLogo: true,
            colorTheme: theme,
            isTransparent: true,
            displayMode: 'adaptive',
            locale: 'en',
        });

        containerRef.current.innerHTML = '';
        containerRef.current.appendChild(script);

        return () => {
            if (containerRef.current) {
                containerRef.current.innerHTML = '';
            }
        };
    }, [symbols, theme]);

    return <div ref={containerRef} className="tradingview-widget-container" />;
}
