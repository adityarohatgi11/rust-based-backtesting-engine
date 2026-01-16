"use client";

import { cn } from "@/lib/utils";
import { forwardRef, InputHTMLAttributes } from "react";

interface InputProps extends InputHTMLAttributes<HTMLInputElement> {
    label?: string;
    error?: string;
}

export const Input = forwardRef<HTMLInputElement, InputProps>(
    ({ className, label, error, ...props }, ref) => {
        return (
            <div className="space-y-1.5">
                {label && (
                    <label className="text-sm font-medium text-dark-300">{label}</label>
                )}
                <input
                    className={cn(
                        "w-full px-4 py-2.5 bg-dark-800/50 border border-dark-700 rounded-lg text-dark-100 placeholder-dark-500",
                        "focus:outline-none focus:border-primary-500/50 focus:ring-1 focus:ring-primary-500/25",
                        "transition-all duration-200",
                        error && "border-red-500 focus:border-red-500 focus:ring-red-500/25",
                        className
                    )}
                    ref={ref}
                    {...props}
                />
                {error && <p className="text-xs text-red-400">{error}</p>}
            </div>
        );
    }
);

Input.displayName = "Input";
