import { render, screen } from '@testing-library/react';
import { MemoryRouter } from 'react-router-dom';
import { describe, expect, it, vi } from 'vitest';
import { HomePage } from './HomePage';

vi.mock('@/hooks', () => ({
    useProfile: () => ({
        data: null,
        message: null,
        loading: false,
        error: null,
        refetch: vi.fn(),
    }),
}));

function renderHome() {
    return render(
        <MemoryRouter>
            <HomePage />
        </MemoryRouter>,
    );
}

describe('HomePage', () => {
    it('renders the C++ to Rust hero content and real GitHub link when profile data is unavailable', () => {
        renderHome();

        expect(screen.getByRole('heading', { level: 1 })).toHaveTextContent('Javier Guerra');
        expect(screen.getByText('Systems Software Engineer')).toBeInTheDocument();
        expect(screen.getByText(/transitioning to Rust for memory safety/i)).toBeInTheDocument();
        expect(screen.queryByText(/golang/i)).not.toBeInTheDocument();
        expect(screen.getByRole('link', { name: 'GitHub' })).toHaveAttribute(
            'href',
            'https://github.com/javierGuerraDevelop',
        );
    });

    it('links to the repos and contact pages', () => {
        renderHome();

        expect(screen.getByRole('link', { name: /view my work/i })).toHaveAttribute(
            'href',
            '/repos',
        );
        expect(screen.getByRole('link', { name: /get in touch/i })).toHaveAttribute(
            'href',
            '/contact',
        );
    });
});
