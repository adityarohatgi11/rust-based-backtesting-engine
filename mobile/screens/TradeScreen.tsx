// Placeholder screens for React Native app

import React from 'react';
import { View, Text, StyleSheet } from 'react-native';

export function TradeScreen() {
    return (
        <View style={styles.container}>
            <Text style={styles.title}>Trade</Text>
            <Text style={styles.subtitle}>Trading terminal coming soon...</Text>
        </View>
    );
}

export function PortfolioScreen() {
    return (
        <View style={styles.container}>
            <Text style={styles.title}>Portfolio</Text>
            <Text style={styles.subtitle}>Portfolio details coming soon...</Text>
        </View>
    );
}

export function ChatScreen() {
    return (
        <View style={styles.container}>
            <Text style={styles.title}>AI Assistant</Text>
            <Text style={styles.subtitle}>Chat interface coming soon...</Text>
        </View>
    );
}

export function ProfileScreen() {
    return (
        <View style={styles.container}>
            <Text style={styles.title}>Profile</Text>
            <Text style={styles.subtitle}>Profile settings coming soon...</Text>
        </View>
    );
}

const styles = StyleSheet.create({
    container: {
        flex: 1,
        backgroundColor: '#030712',
        justifyContent: 'center',
        alignItems: 'center',
    },
    title: {
        fontSize: 24,
        fontWeight: 'bold',
        color: '#fff',
        marginBottom: 8,
    },
    subtitle: {
        fontSize: 16,
        color: '#6b7280',
    },
});
