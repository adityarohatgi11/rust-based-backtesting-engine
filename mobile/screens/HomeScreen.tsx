import React from 'react';
import {
    View,
    Text,
    StyleSheet,
    ScrollView,
    RefreshControl,
    TouchableOpacity,
} from 'react-native';
import { useQuery } from '@tanstack/react-query';
import { Ionicons } from '@expo/vector-icons';
import axios from 'axios';

const API_URL = process.env.EXPO_PUBLIC_API_URL || 'http://localhost:8080/api/v1';

interface WatchlistItem {
    symbol: string;
    price: string;
    change: string;
    changePercent: string;
}

export function HomeScreen() {
    const { data: portfolio, refetch, isRefetching } = useQuery({
        queryKey: ['portfolio'],
        queryFn: async () => {
            const res = await axios.get(`${API_URL}/portfolio`);
            return res.data;
        },
    });

    const { data: watchlist } = useQuery({
        queryKey: ['watchlist'],
        queryFn: async () => {
            // Mock data for now
            return [
                { symbol: 'AAPL', price: '185.50', change: '+2.30', changePercent: '+1.25%' },
                { symbol: 'GOOGL', price: '141.20', change: '-0.80', changePercent: '-0.56%' },
                { symbol: 'BTC', price: '42,350', change: '+850', changePercent: '+2.05%' },
                { symbol: 'ETH', price: '2,280', change: '+45', changePercent: '+2.01%' },
            ] as WatchlistItem[];
        },
    });

    return (
        <ScrollView
            style={styles.container}
            refreshControl={
                <RefreshControl
                    refreshing={isRefetching}
                    onRefresh={refetch}
                    tintColor="#6366f1"
                />
            }
        >
            {/* Portfolio Summary */}
            <View style={styles.card}>
                <Text style={styles.cardTitle}>Portfolio Value</Text>
                <Text style={styles.portfolioValue}>
                    ${portfolio?.total_value?.toLocaleString() || '100,000.00'}
                </Text>
                <View style={styles.pnlRow}>
                    <Text
                        style={[
                            styles.pnlText,
                            { color: (portfolio?.day_pnl || 0) >= 0 ? '#10b981' : '#ef4444' },
                        ]}
                    >
                        {portfolio?.day_pnl >= 0 ? '+' : ''}
                        ${portfolio?.day_pnl?.toFixed(2) || '0.00'}
                    </Text>
                    <Text
                        style={[
                            styles.pnlPercent,
                            { color: (portfolio?.day_pnl_percent || 0) >= 0 ? '#10b981' : '#ef4444' },
                        ]}
                    >
                        ({portfolio?.day_pnl_percent >= 0 ? '+' : ''}
                        {portfolio?.day_pnl_percent?.toFixed(2) || '0.00'}%)
                    </Text>
                </View>
            </View>

            {/* Quick Actions */}
            <View style={styles.actionsRow}>
                <TouchableOpacity style={styles.actionButton}>
                    <Ionicons name="add-circle" size={24} color="#6366f1" />
                    <Text style={styles.actionText}>Buy</Text>
                </TouchableOpacity>
                <TouchableOpacity style={styles.actionButton}>
                    <Ionicons name="remove-circle" size={24} color="#ef4444" />
                    <Text style={styles.actionText}>Sell</Text>
                </TouchableOpacity>
                <TouchableOpacity style={styles.actionButton}>
                    <Ionicons name="swap-horizontal" size={24} color="#10b981" />
                    <Text style={styles.actionText}>Transfer</Text>
                </TouchableOpacity>
                <TouchableOpacity style={styles.actionButton}>
                    <Ionicons name="analytics" size={24} color="#f59e0b" />
                    <Text style={styles.actionText}>Analysis</Text>
                </TouchableOpacity>
            </View>

            {/* Watchlist */}
            <View style={styles.card}>
                <Text style={styles.cardTitle}>Watchlist</Text>
                {watchlist?.map((item) => (
                    <TouchableOpacity key={item.symbol} style={styles.watchlistItem}>
                        <View>
                            <Text style={styles.symbolText}>{item.symbol}</Text>
                        </View>
                        <View style={styles.priceSection}>
                            <Text style={styles.priceText}>${item.price}</Text>
                            <Text
                                style={[
                                    styles.changeText,
                                    {
                                        color: item.change.startsWith('+')
                                            ? '#10b981'
                                            : '#ef4444',
                                    },
                                ]}
                            >
                                {item.changePercent}
                            </Text>
                        </View>
                    </TouchableOpacity>
                ))}
            </View>

            {/* Market Movers */}
            <View style={styles.card}>
                <Text style={styles.cardTitle}>Top Movers</Text>
                <Text style={styles.placeholderText}>Coming soon...</Text>
            </View>
        </ScrollView>
    );
}

const styles = StyleSheet.create({
    container: {
        flex: 1,
        backgroundColor: '#030712',
        padding: 16,
    },
    card: {
        backgroundColor: '#111827',
        borderRadius: 12,
        padding: 16,
        marginBottom: 16,
    },
    cardTitle: {
        color: '#9ca3af',
        fontSize: 14,
        marginBottom: 8,
    },
    portfolioValue: {
        color: '#fff',
        fontSize: 32,
        fontWeight: 'bold',
    },
    pnlRow: {
        flexDirection: 'row',
        marginTop: 4,
    },
    pnlText: {
        fontSize: 16,
        fontWeight: '600',
    },
    pnlPercent: {
        fontSize: 16,
        marginLeft: 8,
    },
    actionsRow: {
        flexDirection: 'row',
        justifyContent: 'space-between',
        marginBottom: 16,
    },
    actionButton: {
        backgroundColor: '#111827',
        borderRadius: 12,
        padding: 16,
        alignItems: 'center',
        flex: 1,
        marginHorizontal: 4,
    },
    actionText: {
        color: '#9ca3af',
        fontSize: 12,
        marginTop: 4,
    },
    watchlistItem: {
        flexDirection: 'row',
        justifyContent: 'space-between',
        alignItems: 'center',
        paddingVertical: 12,
        borderBottomWidth: 1,
        borderBottomColor: '#1f2937',
    },
    symbolText: {
        color: '#fff',
        fontSize: 16,
        fontWeight: '600',
    },
    priceSection: {
        alignItems: 'flex-end',
    },
    priceText: {
        color: '#fff',
        fontSize: 16,
    },
    changeText: {
        fontSize: 14,
    },
    placeholderText: {
        color: '#6b7280',
        fontSize: 14,
    },
});
