'use client';

import { createContext, useContext, useEffect, useRef, useState, useCallback, ReactNode } from 'react';
import { useAuthStore } from '@/lib/store';

// WebSocket message types
interface WsMessage {
    type: 'subscribe' | 'unsubscribe' | 'ping';
    channel?: string;
    symbol?: string;
}

interface WsPriceUpdate {
    type: 'price';
    symbol: string;
    price: string;
    change: string;
    changePercent: string;
    volume: string;
    timestamp: number;
}

interface WsOrderUpdate {
    type: 'order';
    orderId: string;
    status: string;
    filledQuantity: string;
    message?: string;
}

interface WsTradeUpdate {
    type: 'trade';
    tradeId: string;
    symbol: string;
    side: string;
    quantity: string;
    price: string;
    timestamp: number;
}

type WsData = WsPriceUpdate | WsOrderUpdate | WsTradeUpdate;

interface WebSocketContextType {
    isConnected: boolean;
    subscribe: (channel: string, symbol?: string) => void;
    unsubscribe: (channel: string, symbol?: string) => void;
    lastPrices: Map<string, WsPriceUpdate>;
    lastOrder: WsOrderUpdate | null;
    lastTrade: WsTradeUpdate | null;
}

const WebSocketContext = createContext<WebSocketContextType | null>(null);

const WS_URL = process.env.NEXT_PUBLIC_WS_URL || 'ws://localhost:8080/ws';
const RECONNECT_DELAY = 3000;
const PING_INTERVAL = 30000;

export function WebSocketProvider({ children }: { children: ReactNode }) {
    const [isConnected, setIsConnected] = useState(false);
    const [lastPrices, setLastPrices] = useState<Map<string, WsPriceUpdate>>(new Map());
    const [lastOrder, setLastOrder] = useState<WsOrderUpdate | null>(null);
    const [lastTrade, setLastTrade] = useState<WsTradeUpdate | null>(null);

    const wsRef = useRef<WebSocket | null>(null);
    const reconnectTimeoutRef = useRef<NodeJS.Timeout | null>(null);
    const pingIntervalRef = useRef<NodeJS.Timeout | null>(null);
    const subscriptionsRef = useRef<Set<string>>(new Set());

    const { accessToken, isAuthenticated } = useAuthStore();

    const connect = useCallback(() => {
        if (wsRef.current?.readyState === WebSocket.OPEN) return;

        try {
            // Add token as query param if authenticated
            const url = accessToken ? `${WS_URL}?token=${accessToken}` : WS_URL;
            const ws = new WebSocket(url);

            ws.onopen = () => {
                console.log('[WS] Connected');
                setIsConnected(true);

                // Resubscribe to previous subscriptions
                subscriptionsRef.current.forEach((sub) => {
                    const [channel, symbol] = sub.split(':');
                    const msg: WsMessage = { type: 'subscribe', channel };
                    if (symbol) msg.symbol = symbol;
                    ws.send(JSON.stringify(msg));
                });

                // Start ping interval
                pingIntervalRef.current = setInterval(() => {
                    if (ws.readyState === WebSocket.OPEN) {
                        ws.send(JSON.stringify({ type: 'ping' }));
                    }
                }, PING_INTERVAL);
            };

            ws.onclose = () => {
                console.log('[WS] Disconnected');
                setIsConnected(false);
                wsRef.current = null;

                if (pingIntervalRef.current) {
                    clearInterval(pingIntervalRef.current);
                }

                // Attempt reconnect
                reconnectTimeoutRef.current = setTimeout(connect, RECONNECT_DELAY);
            };

            ws.onerror = (error) => {
                console.error('[WS] Error:', error);
            };

            ws.onmessage = (event) => {
                try {
                    const data: WsData = JSON.parse(event.data);

                    switch (data.type) {
                        case 'price':
                            setLastPrices((prev) => {
                                const updated = new Map(prev);
                                updated.set(data.symbol, data);
                                return updated;
                            });
                            break;
                        case 'order':
                            setLastOrder(data);
                            break;
                        case 'trade':
                            setLastTrade(data);
                            break;
                    }
                } catch (e) {
                    console.error('[WS] Parse error:', e);
                }
            };

            wsRef.current = ws;
        } catch (error) {
            console.error('[WS] Connection error:', error);
            reconnectTimeoutRef.current = setTimeout(connect, RECONNECT_DELAY);
        }
    }, [accessToken]);

    const subscribe = useCallback((channel: string, symbol?: string) => {
        const key = symbol ? `${channel}:${symbol}` : channel;
        subscriptionsRef.current.add(key);

        if (wsRef.current?.readyState === WebSocket.OPEN) {
            const msg: WsMessage = { type: 'subscribe', channel };
            if (symbol) msg.symbol = symbol;
            wsRef.current.send(JSON.stringify(msg));
        }
    }, []);

    const unsubscribe = useCallback((channel: string, symbol?: string) => {
        const key = symbol ? `${channel}:${symbol}` : channel;
        subscriptionsRef.current.delete(key);

        if (wsRef.current?.readyState === WebSocket.OPEN) {
            const msg: WsMessage = { type: 'unsubscribe', channel };
            if (symbol) msg.symbol = symbol;
            wsRef.current.send(JSON.stringify(msg));
        }
    }, []);

    useEffect(() => {
        connect();

        return () => {
            if (reconnectTimeoutRef.current) {
                clearTimeout(reconnectTimeoutRef.current);
            }
            if (pingIntervalRef.current) {
                clearInterval(pingIntervalRef.current);
            }
            if (wsRef.current) {
                wsRef.current.close();
            }
        };
    }, [connect]);

    return (
        <WebSocketContext.Provider
            value={{
                isConnected,
                subscribe,
                unsubscribe,
                lastPrices,
                lastOrder,
                lastTrade,
            }}
        >
            {children}
        </WebSocketContext.Provider>
    );
}

export function useWebSocket() {
    const context = useContext(WebSocketContext);
    if (!context) {
        throw new Error('useWebSocket must be used within a WebSocketProvider');
    }
    return context;
}

// Hook for subscribing to price updates
export function usePriceSubscription(symbol: string) {
    const { subscribe, unsubscribe, lastPrices, isConnected } = useWebSocket();

    useEffect(() => {
        if (symbol) {
            subscribe('prices', symbol);
            return () => unsubscribe('prices', symbol);
        }
    }, [symbol, subscribe, unsubscribe]);

    return {
        price: lastPrices.get(symbol),
        isConnected,
    };
}

// Hook for subscribing to order updates
export function useOrderUpdates() {
    const { subscribe, unsubscribe, lastOrder, isConnected } = useWebSocket();

    useEffect(() => {
        subscribe('orders');
        return () => unsubscribe('orders');
    }, [subscribe, unsubscribe]);

    return {
        order: lastOrder,
        isConnected,
    };
}

// Hook for subscribing to trade updates
export function useTradeUpdates() {
    const { subscribe, unsubscribe, lastTrade, isConnected } = useWebSocket();

    useEffect(() => {
        subscribe('trades');
        return () => unsubscribe('trades');
    }, [subscribe, unsubscribe]);

    return {
        trade: lastTrade,
        isConnected,
    };
}
