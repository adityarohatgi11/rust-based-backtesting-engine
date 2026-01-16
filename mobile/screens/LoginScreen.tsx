import React, { useState } from 'react';
import {
    View,
    Text,
    TextInput,
    StyleSheet,
    TouchableOpacity,
    KeyboardAvoidingView,
    Platform,
    Alert,
} from 'react-native';
import { useAuth } from '../contexts/AuthContext';

export function LoginScreen() {
    const [email, setEmail] = useState('');
    const [password, setPassword] = useState('');
    const [isRegistering, setIsRegistering] = useState(false);
    const [isLoading, setIsLoading] = useState(false);

    const { login, register } = useAuth();

    const handleSubmit = async () => {
        if (!email || !password) {
            Alert.alert('Error', 'Please fill in all fields');
            return;
        }

        setIsLoading(true);
        try {
            if (isRegistering) {
                await register(email, password);
            } else {
                await login(email, password);
            }
        } catch (error: any) {
            Alert.alert(
                'Error',
                error.response?.data?.message || 'An error occurred'
            );
        } finally {
            setIsLoading(false);
        }
    };

    return (
        <KeyboardAvoidingView
            behavior={Platform.OS === 'ios' ? 'padding' : 'height'}
            style={styles.container}
        >
            <View style={styles.content}>
                {/* Header */}
                <View style={styles.header}>
                    <Text style={styles.title}>Trading Engine</Text>
                    <Text style={styles.subtitle}>
                        {isRegistering ? 'Create your account' : 'Welcome back'}
                    </Text>
                </View>

                {/* Form */}
                <View style={styles.form}>
                    <View style={styles.inputContainer}>
                        <Text style={styles.label}>Email</Text>
                        <TextInput
                            style={styles.input}
                            placeholder="you@example.com"
                            placeholderTextColor="#6b7280"
                            keyboardType="email-address"
                            autoCapitalize="none"
                            value={email}
                            onChangeText={setEmail}
                        />
                    </View>

                    <View style={styles.inputContainer}>
                        <Text style={styles.label}>Password</Text>
                        <TextInput
                            style={styles.input}
                            placeholder="••••••••"
                            placeholderTextColor="#6b7280"
                            secureTextEntry
                            value={password}
                            onChangeText={setPassword}
                        />
                    </View>

                    <TouchableOpacity
                        style={[styles.button, isLoading && styles.buttonDisabled]}
                        onPress={handleSubmit}
                        disabled={isLoading}
                    >
                        <Text style={styles.buttonText}>
                            {isLoading
                                ? 'Loading...'
                                : isRegistering
                                    ? 'Create Account'
                                    : 'Sign In'}
                        </Text>
                    </TouchableOpacity>

                    <TouchableOpacity
                        style={styles.switchButton}
                        onPress={() => setIsRegistering(!isRegistering)}
                    >
                        <Text style={styles.switchText}>
                            {isRegistering
                                ? 'Already have an account? Sign in'
                                : "Don't have an account? Sign up"}
                        </Text>
                    </TouchableOpacity>
                </View>

                {/* Demo credentials */}
                <View style={styles.demoContainer}>
                    <Text style={styles.demoTitle}>Demo Credentials</Text>
                    <Text style={styles.demoText}>Email: test@example.com</Text>
                    <Text style={styles.demoText}>Password: TestPassword123</Text>
                </View>
            </View>
        </KeyboardAvoidingView>
    );
}

const styles = StyleSheet.create({
    container: {
        flex: 1,
        backgroundColor: '#030712',
    },
    content: {
        flex: 1,
        justifyContent: 'center',
        padding: 24,
    },
    header: {
        marginBottom: 32,
    },
    title: {
        fontSize: 32,
        fontWeight: 'bold',
        color: '#fff',
        marginBottom: 8,
    },
    subtitle: {
        fontSize: 16,
        color: '#9ca3af',
    },
    form: {
        gap: 16,
    },
    inputContainer: {
        marginBottom: 16,
    },
    label: {
        color: '#9ca3af',
        fontSize: 14,
        marginBottom: 8,
    },
    input: {
        backgroundColor: '#111827',
        borderRadius: 8,
        padding: 16,
        color: '#fff',
        fontSize: 16,
        borderWidth: 1,
        borderColor: '#1f2937',
    },
    button: {
        backgroundColor: '#6366f1',
        borderRadius: 8,
        padding: 16,
        alignItems: 'center',
        marginTop: 8,
    },
    buttonDisabled: {
        opacity: 0.6,
    },
    buttonText: {
        color: '#fff',
        fontSize: 16,
        fontWeight: '600',
    },
    switchButton: {
        alignItems: 'center',
        marginTop: 16,
    },
    switchText: {
        color: '#6366f1',
        fontSize: 14,
    },
    demoContainer: {
        marginTop: 48,
        padding: 16,
        backgroundColor: '#111827',
        borderRadius: 8,
    },
    demoTitle: {
        color: '#9ca3af',
        fontSize: 14,
        marginBottom: 8,
    },
    demoText: {
        color: '#6b7280',
        fontSize: 12,
    },
});
