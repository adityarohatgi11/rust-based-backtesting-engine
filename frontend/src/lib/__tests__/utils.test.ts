// Frontend Unit Tests - Utilities

import { formatCurrency, formatNumber, formatPercent, formatCompactNumber, cn } from '@/lib/utils';

describe('Utils', () => {
    describe('formatCurrency', () => {
        it('formats USD correctly', () => {
            expect(formatCurrency(1234.56)).toBe('$1,234.56');
        });

        it('formats large numbers', () => {
            expect(formatCurrency(1000000)).toBe('$1,000,000.00');
        });

        it('formats zero', () => {
            expect(formatCurrency(0)).toBe('$0.00');
        });

        it('formats negative numbers', () => {
            expect(formatCurrency(-500.50)).toBe('-$500.50');
        });
    });

    describe('formatNumber', () => {
        it('formats with default decimals', () => {
            expect(formatNumber(1234.5678)).toBe('1,234.57');
        });

        it('formats with custom decimals', () => {
            expect(formatNumber(1234.5678, 4)).toBe('1,234.5678');
        });

        it('formats integers', () => {
            expect(formatNumber(1000)).toBe('1,000.00');
        });
    });

    describe('formatPercent', () => {
        it('formats positive percent', () => {
            expect(formatPercent(5.25)).toBe('+5.25%');
        });

        it('formats negative percent', () => {
            expect(formatPercent(-3.50)).toBe('-3.50%');
        });

        it('formats zero', () => {
            expect(formatPercent(0)).toBe('+0.00%');
        });
    });

    describe('formatCompactNumber', () => {
        it('formats thousands', () => {
            const result = formatCompactNumber(1500);
            expect(result).toMatch(/1\.5K/i);
        });

        it('formats millions', () => {
            const result = formatCompactNumber(2500000);
            expect(result).toMatch(/2\.5M/i);
        });

        it('formats billions', () => {
            const result = formatCompactNumber(1000000000);
            expect(result).toMatch(/1B/i);
        });
    });

    describe('cn', () => {
        it('merges class names', () => {
            const result = cn('foo', 'bar');
            expect(result).toBe('foo bar');
        });

        it('handles conditional classes', () => {
            const isActive = true;
            const result = cn('base', isActive && 'active');
            expect(result).toBe('base active');
        });

        it('handles falsy values', () => {
            const result = cn('base', false && 'hidden', null, undefined);
            expect(result).toBe('base');
        });

        it('merges tailwind conflicts', () => {
            const result = cn('p-4', 'p-2');
            expect(result).toBe('p-2');
        });
    });
});
