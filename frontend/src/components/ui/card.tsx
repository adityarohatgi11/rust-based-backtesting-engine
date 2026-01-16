"use client";

import { cn } from "@/lib/utils";
import { ReactNode } from "react";

interface CardProps {
    children: ReactNode;
    className?: string;
    hover?: boolean;
}

export function Card({ children, className, hover = false }: CardProps) {
    return (
        <div
            className={cn(
                "glass rounded-xl p-5",
                hover && "hover:border-primary-500/30 transition-all duration-200",
                className
            )}
        >
            {children}
        </div>
    );
}

export function CardHeader({
    children,
    className,
}: {
    children: ReactNode;
    className?: string;
}) {
    return (
        <div className={cn("mb-4 flex items-center justify-between", className)}>
            {children}
        </div>
    );
}

export function CardTitle({
    children,
    className,
}: {
    children: ReactNode;
    className?: string;
}) {
    return (
        <h3 className={cn("text-lg font-semibold text-dark-100", className)}>
            {children}
        </h3>
    );
}

export function CardContent({
    children,
    className,
}: {
    children: ReactNode;
    className?: string;
}) {
    return <div className={cn("", className)}>{children}</div>;
}
