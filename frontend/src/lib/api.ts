import axios, { AxiosError, InternalAxiosRequestConfig } from "axios";
import { useAuthStore } from "./store";

const API_URL = process.env.NEXT_PUBLIC_API_URL || "/api/v1";

export const api = axios.create({
    baseURL: API_URL,
    headers: {
        "Content-Type": "application/json",
    },
});

// Request interceptor to add auth token
api.interceptors.request.use(
    (config: InternalAxiosRequestConfig) => {
        const token = useAuthStore.getState().accessToken;
        if (token) {
            config.headers.Authorization = `Bearer ${token}`;
        }
        return config;
    },
    (error) => Promise.reject(error)
);

// Response interceptor for token refresh
api.interceptors.response.use(
    (response) => response,
    async (error: AxiosError) => {
        const originalRequest = error.config as InternalAxiosRequestConfig & {
            _retry?: boolean;
        };

        if (error.response?.status === 401 && !originalRequest._retry) {
            originalRequest._retry = true;

            const refreshToken = useAuthStore.getState().refreshToken;

            if (refreshToken) {
                try {
                    const response = await axios.post(`${API_URL}/auth/refresh`, {
                        refresh_token: refreshToken,
                    });

                    const { access_token, refresh_token } = response.data;
                    useAuthStore.getState().setTokens(access_token, refresh_token);

                    originalRequest.headers.Authorization = `Bearer ${access_token}`;
                    return api(originalRequest);
                } catch {
                    useAuthStore.getState().logout();
                    window.location.href = "/login";
                }
            }
        }

        return Promise.reject(error);
    }
);

// API functions
export const authApi = {
    register: async (data: {
        email: string;
        password: string;
        first_name?: string;
        last_name?: string;
    }) => {
        const response = await api.post("/auth/register", data);
        return response.data;
    },

    login: async (data: { email: string; password: string }) => {
        const response = await api.post("/auth/login", data);
        return response.data;
    },

    refresh: async (refreshToken: string) => {
        const response = await api.post("/auth/refresh", {
            refresh_token: refreshToken,
        });
        return response.data;
    },
};

export const marketApi = {
    getQuote: async (symbol: string) => {
        const response = await api.get(`/market/quote/${symbol}`);
        return response.data;
    },

    getQuotes: async (symbols: string[]) => {
        const response = await api.get(`/market/quotes?symbols=${symbols.join(",")}`);
        return response.data;
    },

    getOrderbook: async (symbol: string) => {
        const response = await api.get(`/market/orderbook/${symbol}`);
        return response.data;
    },

    getCandles: async (symbol: string, interval: string = "1d", limit: number = 100) => {
        const response = await api.get(
            `/market/candles/${symbol}?interval=${interval}&limit=${limit}`
        );
        return response.data;
    },
};

export const ordersApi = {
    list: async (limit: number = 50, offset: number = 0) => {
        const response = await api.get(`/orders?limit=${limit}&offset=${offset}`);
        return response.data;
    },

    listOpen: async () => {
        const response = await api.get("/orders/open");
        return response.data;
    },

    create: async (order: {
        symbol: string;
        side: string;
        quantity: number;
        order_type: string;
        limit_price?: number;
    }) => {
        const response = await api.post("/orders", order);
        return response.data;
    },

    cancel: async (orderId: string) => {
        const response = await api.delete(`/orders/${orderId}`);
        return response.data;
    },

    get: async (orderId: string) => {
        const response = await api.get(`/orders/${orderId}`);
        return response.data;
    },
};

export const portfolioApi = {
    get: async () => {
        const response = await api.get("/portfolio");
        return response.data;
    },

    getPositions: async () => {
        const response = await api.get("/portfolio/positions");
        return response.data;
    },

    getTrades: async () => {
        const response = await api.get("/portfolio/trades");
        return response.data;
    },

    getSummary: async () => {
        const response = await api.get("/portfolio/summary");
        return response.data;
    },
};

export const chatApi = {
    send: async (message: string) => {
        const response = await api.post("/chat", { message });
        return response.data;
    },

    getSession: async () => {
        const response = await api.get("/chat/session");
        return response.data;
    },

    clearSession: async () => {
        const response = await api.delete("/chat/session");
        return response.data;
    },
};
