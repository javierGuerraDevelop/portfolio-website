import { render, screen } from '@testing-library/react';
import { MemoryRouter } from 'react-router-dom';
import { describe, expect, it } from 'vitest';
import { Footer } from './Footer';

describe('Footer', () => {
    it('reflects the Rust and React stack and links to the real GitHub profile', () => {
        render(
            <MemoryRouter>
                <Footer />
            </MemoryRouter>,
        );

        expect(screen.getByText(/Built with Rust, Axum & React/i)).toBeInTheDocument();
        expect(screen.queryByText(/golang|using c\+\+, go/i)).not.toBeInTheDocument();
        expect(screen.getByRole('link', { name: 'GitHub' })).toHaveAttribute(
            'href',
            'https://github.com/javierGuerraDevelop',
        );
    });
});
