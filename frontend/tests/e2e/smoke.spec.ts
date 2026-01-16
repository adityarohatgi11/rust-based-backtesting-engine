// Simplified E2E Tests - No Backend Required
// These tests verify UI functionality without requiring the API

import { test, expect } from '@playwright/test';

const BASE_URL = process.env.BASE_URL || 'http://localhost:3000';

// =============================================================================
// Smoke Tests - Page Loading
// =============================================================================

test.describe('Smoke Tests', () => {
    test('landing page loads correctly', async ({ page }) => {
        await page.goto(BASE_URL);

        // Check page renders
        await expect(page).toHaveTitle(/Trading/i);

        // Check hero content
        await expect(page.locator('h1')).toContainText('Trade Smarter');

        // Check CTA buttons
        await expect(page.getByRole('link', { name: /sign in/i })).toBeVisible();
        await expect(page.getByRole('link', { name: /get started/i })).toBeVisible();
    });

    test('login page renders form elements', async ({ page }) => {
        await page.goto(`${BASE_URL}/login`);

        // Check form elements
        await expect(page.locator('input[type="email"]')).toBeVisible();
        await expect(page.locator('input[type="password"]')).toBeVisible();
        await expect(page.getByRole('button', { name: /sign in/i })).toBeVisible();

        // Check links
        await expect(page.getByRole('link', { name: /sign up/i })).toBeVisible();
    });

    test('register page renders form elements', async ({ page }) => {
        await page.goto(`${BASE_URL}/register`);

        // Check form elements
        await expect(page.locator('input[type="email"]')).toBeVisible();
        await expect(page.locator('input[type="password"]').first()).toBeVisible();
        await expect(page.getByRole('button', { name: /create account/i })).toBeVisible();
    });

    test('navigation links work', async ({ page }) => {
        await page.goto(BASE_URL);

        // Click Sign in
        await page.getByRole('link', { name: /sign in/i }).click();
        await expect(page).toHaveURL(/login/);

        // Go back and click Get Started
        await page.goto(BASE_URL);
        await page.getByRole('link', { name: /get started/i }).click();
        await expect(page).toHaveURL(/register/);
    });
});

// =============================================================================
// Form Validation Tests
// =============================================================================

test.describe('Form Validation', () => {
    test('login form shows validation errors', async ({ page }) => {
        await page.goto(`${BASE_URL}/login`);

        // Submit empty form
        await page.getByRole('button', { name: /sign in/i }).click();

        // Check for validation - form shouldn't submit (HTML5 validation)
        await expect(page).toHaveURL(/login/);
    });

    test('register form validates email format', async ({ page }) => {
        await page.goto(`${BASE_URL}/register`);

        // Enter invalid email
        await page.fill('input[type="email"]', 'notanemail');
        await page.fill('input[type="password"]', 'TestPassword123');

        // Try to submit
        await page.getByRole('button', { name: /create account/i }).click();

        // Should stay on register page
        await expect(page).toHaveURL(/register/);
    });

    test('login form accepts valid input', async ({ page }) => {
        await page.goto(`${BASE_URL}/login`);

        // Fill form with valid data
        await page.fill('input[type="email"]', 'test@example.com');
        await page.fill('input[type="password"]', 'TestPassword123');

        // Verify inputs are filled
        await expect(page.locator('input[type="email"]')).toHaveValue('test@example.com');
        await expect(page.locator('input[type="password"]')).toHaveValue('TestPassword123');
    });
});

// =============================================================================
// Responsive Design Tests
// =============================================================================

test.describe('Responsive Design', () => {
    test('mobile viewport (iPhone)', async ({ page }) => {
        await page.setViewportSize({ width: 375, height: 667 });
        await page.goto(BASE_URL);

        await expect(page.locator('h1')).toBeVisible();
        await expect(page.getByRole('link', { name: /sign in/i })).toBeVisible();
    });

    test('tablet viewport (iPad)', async ({ page }) => {
        await page.setViewportSize({ width: 768, height: 1024 });
        await page.goto(BASE_URL);

        await expect(page.locator('h1')).toBeVisible();
    });

    test('desktop viewport (1080p)', async ({ page }) => {
        await page.setViewportSize({ width: 1920, height: 1080 });
        await page.goto(BASE_URL);

        await expect(page.locator('h1')).toBeVisible();
    });

    test('wide viewport (1440p)', async ({ page }) => {
        await page.setViewportSize({ width: 2560, height: 1440 });
        await page.goto(BASE_URL);

        await expect(page.locator('h1')).toBeVisible();
    });
});

// =============================================================================
// Accessibility Tests
// =============================================================================

test.describe('Accessibility', () => {
    test('page has proper heading structure', async ({ page }) => {
        await page.goto(BASE_URL);

        // Should have h1
        const h1 = page.locator('h1');
        await expect(h1).toHaveCount(1);
    });

    test('interactive elements are focusable', async ({ page }) => {
        await page.goto(`${BASE_URL}/login`);

        // Tab through form
        await page.keyboard.press('Tab');
        await page.keyboard.press('Tab');

        // Should be able to focus elements
        const focused = await page.evaluate(() => document.activeElement?.tagName);
        expect(['INPUT', 'BUTTON', 'A']).toContain(focused);
    });

    test('form inputs have proper types', async ({ page }) => {
        await page.goto(`${BASE_URL}/login`);

        // Email input
        const emailInput = page.locator('input[type="email"]');
        await expect(emailInput).toHaveAttribute('type', 'email');

        // Password input
        const passwordInput = page.locator('input[type="password"]');
        await expect(passwordInput).toHaveAttribute('type', 'password');
    });

    test('buttons are properly labeled', async ({ page }) => {
        await page.goto(`${BASE_URL}/login`);

        const submitButton = page.getByRole('button', { name: /sign in/i });
        await expect(submitButton).toBeVisible();
    });
});

// =============================================================================
// UI Component Tests
// =============================================================================

test.describe('UI Components', () => {
    test('landing page feature cards render', async ({ page }) => {
        await page.goto(BASE_URL);

        // Check for feature section
        await expect(page.getByText('Everything You Need to Trade')).toBeVisible();

        // Check for feature cards
        await expect(page.getByText('AI Trading Assistant')).toBeVisible();
        await expect(page.getByText('Real-Time Data')).toBeVisible();
        await expect(page.getByText('Safe Paper Trading')).toBeVisible();
    });

    test('login page shows demo credentials', async ({ page }) => {
        await page.goto(`${BASE_URL}/login`);

        // Check for demo credentials section
        await expect(page.getByText('Demo Credentials')).toBeVisible();
        await expect(page.getByText('test@example.com')).toBeVisible();
    });

    test('footer shows disclaimer', async ({ page }) => {
        await page.goto(BASE_URL);

        // Use .first() since there are multiple "paper trading" elements
        await expect(page.getByText(/paper trading/i).first()).toBeVisible();
    });
});

// =============================================================================
// Performance Tests
// =============================================================================

test.describe('Performance', () => {
    test('page loads within acceptable time', async ({ page }) => {
        const startTime = Date.now();
        await page.goto(BASE_URL);
        const loadTime = Date.now() - startTime;

        // Page should load in under 5 seconds
        expect(loadTime).toBeLessThan(5000);
    });

    test('login page loads quickly', async ({ page }) => {
        const startTime = Date.now();
        await page.goto(`${BASE_URL}/login`);
        const loadTime = Date.now() - startTime;

        expect(loadTime).toBeLessThan(3000);
    });
});
