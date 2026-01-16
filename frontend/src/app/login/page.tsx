"use client";

import { useState } from "react";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { z } from "zod";
import { TrendingUp } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { authApi } from "@/lib/api";
import { useAuthStore } from "@/lib/store";

const loginSchema = z.object({
    email: z.string().email("Invalid email address"),
    password: z.string().min(8, "Password must be at least 8 characters"),
});

type LoginForm = z.infer<typeof loginSchema>;

export default function LoginPage() {
    const router = useRouter();
    const login = useAuthStore((state) => state.login);
    const [error, setError] = useState<string | null>(null);
    const [isLoading, setIsLoading] = useState(false);

    const {
        register,
        handleSubmit,
        formState: { errors },
    } = useForm<LoginForm>({
        resolver: zodResolver(loginSchema),
    });

    const onSubmit = async (data: LoginForm) => {
        setIsLoading(true);
        setError(null);

        try {
            const response = await authApi.login(data);
            login(
                { id: response.user_id, email: response.email },
                response.access_token,
                response.refresh_token
            );
            router.push("/dashboard");
        } catch (err: any) {
            setError(err.response?.data?.message || "Login failed. Please try again.");
        } finally {
            setIsLoading(false);
        }
    };

    return (
        <div className="min-h-screen flex items-center justify-center p-4">
            <div className="w-full max-w-md">
                {/* Logo */}
                <div className="text-center mb-8">
                    <div className="inline-flex items-center justify-center h-16 w-16 rounded-2xl bg-gradient-to-br from-primary-500 to-primary-700 shadow-glow mb-4">
                        <TrendingUp className="h-8 w-8 text-white" />
                    </div>
                    <h1 className="text-3xl font-bold text-gradient">TradingAI</h1>
                    <p className="text-dark-400 mt-2">Sign in to your account</p>
                </div>

                {/* Form */}
                <div className="glass rounded-2xl p-8">
                    <form onSubmit={handleSubmit(onSubmit)} className="space-y-5">
                        {error && (
                            <div className="p-3 rounded-lg bg-red-500/10 border border-red-500/30 text-red-400 text-sm">
                                {error}
                            </div>
                        )}

                        <Input
                            label="Email"
                            type="email"
                            placeholder="you@example.com"
                            error={errors.email?.message}
                            {...register("email")}
                        />

                        <Input
                            label="Password"
                            type="password"
                            placeholder="••••••••"
                            error={errors.password?.message}
                            {...register("password")}
                        />

                        <div className="flex items-center justify-between">
                            <label className="flex items-center gap-2 text-sm text-dark-400">
                                <input
                                    type="checkbox"
                                    className="rounded border-dark-600 bg-dark-800 text-primary-500 focus:ring-primary-500"
                                />
                                Remember me
                            </label>
                            <Link
                                href="/forgot-password"
                                className="text-sm text-primary-400 hover:text-primary-300"
                            >
                                Forgot password?
                            </Link>
                        </div>

                        <Button type="submit" className="w-full" isLoading={isLoading}>
                            Sign in
                        </Button>
                    </form>

                    <div className="mt-6 text-center text-sm text-dark-400">
                        Don't have an account?{" "}
                        <Link
                            href="/register"
                            className="text-primary-400 hover:text-primary-300 font-medium"
                        >
                            Sign up
                        </Link>
                    </div>
                </div>

                {/* Demo credentials */}
                <div className="mt-6 glass rounded-xl p-4 text-center">
                    <p className="text-xs text-dark-500 mb-2">Demo Credentials</p>
                    <p className="text-sm text-dark-300">
                        Email: <span className="text-primary-400">test@example.com</span>
                    </p>
                    <p className="text-sm text-dark-300">
                        Password: <span className="text-primary-400">TestPassword123</span>
                    </p>
                </div>
            </div>
        </div>
    );
}
