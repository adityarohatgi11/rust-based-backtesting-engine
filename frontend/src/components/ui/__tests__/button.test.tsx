import React from 'react';
import { render, screen, fireEvent } from '@testing-library/react';
import { Button } from '../button';

describe('Button', () => {
    it('renders children', () => {
        render(<Button>Click me</Button>);
        expect(screen.getByText('Click me')).toBeInTheDocument();
    });

    it('handles click events', () => {
        const onClick = jest.fn();
        render(<Button onClick={onClick}>Click</Button>);

        fireEvent.click(screen.getByText('Click'));
        expect(onClick).toHaveBeenCalledTimes(1);
    });

    it('can be disabled', () => {
        const onClick = jest.fn();
        render(<Button disabled onClick={onClick}>Disabled</Button>);

        const button = screen.getByText('Disabled');
        expect(button).toBeDisabled();

        fireEvent.click(button);
        expect(onClick).not.toHaveBeenCalled();
    });

    it('shows loading state', () => {
        render(<Button isLoading>Loading</Button>);

        // Should have spinner SVG
        expect(document.querySelector('svg.animate-spin')).toBeInTheDocument();
    });

    it('applies primary variant styles', () => {
        render(<Button variant="primary">Primary</Button>);

        const button = screen.getByText('Primary');
        expect(button.className).toContain('bg-primary');
    });

    it('applies secondary variant styles', () => {
        render(<Button variant="secondary">Secondary</Button>);

        const button = screen.getByText('Secondary');
        expect(button.className).toContain('bg-dark');
    });

    it('applies danger variant styles', () => {
        render(<Button variant="danger">Danger</Button>);

        const button = screen.getByText('Danger');
        expect(button.className).toContain('bg-red');
    });

    it('applies size variants', () => {
        render(<Button size="lg">Large</Button>);

        const button = screen.getByText('Large');
        expect(button.className).toContain('h-12');
    });

    it('accepts custom className', () => {
        render(<Button className="custom-class">Custom</Button>);

        const button = screen.getByText('Custom');
        expect(button.className).toContain('custom-class');
    });

    it('renders as button by default', () => {
        render(<Button>Button</Button>);
        expect(screen.getByRole('button')).toBeInTheDocument();
    });
});
