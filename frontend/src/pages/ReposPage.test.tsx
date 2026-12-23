import { fireEvent, render, screen } from '@testing-library/react';
import { MemoryRouter } from 'react-router-dom';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { ReposPage } from './ReposPage';
import type { Repository } from '@/api';

const { useReposMock } = vi.hoisted(() => ({ useReposMock: vi.fn() }));

vi.mock('@/hooks', () => ({
    useRepos: useReposMock,
}));

function makeRepo(overrides: Partial<Repository> = {}): Repository {
    return {
        id: 1,
        name: 'alpha',
        full_name: 'javierGuerraDevelop/alpha',
        description: 'Demo repository',
        html_url: 'https://github.com/javierGuerraDevelop/alpha',
        clone_url: 'https://github.com/javierGuerraDevelop/alpha.git',
        language: 'Rust',
        stargazers_count: 3,
        forks_count: 1,
        watchers_count: 3,
        open_issues_count: 0,
        topics: ['rust', 'systems'],
        created_at: '2024-01-01T00:00:00Z',
        updated_at: '2024-06-01T00:00:00Z',
        pushed_at: '2024-06-01T00:00:00Z',
        fork: false,
        archived: false,
        homepage: null,
        ...overrides,
    };
}

function renderRepos() {
    return render(
        <MemoryRouter>
            <ReposPage />
        </MemoryRouter>,
    );
}

describe('ReposPage', () => {
    beforeEach(() => {
        useReposMock.mockReset();
    });

    it('shows skeleton placeholders and C++/Rust default filters while loading', () => {
        useReposMock.mockReturnValue({
            data: null,
            message: null,
            loading: true,
            error: null,
            refetch: vi.fn(),
        });

        const { container } = renderRepos();

        expect(container.querySelectorAll('.animate-pulse').length).toBeGreaterThan(0);
        expect(screen.getByRole('button', { name: 'Rust' })).toBeInTheDocument();
        expect(screen.getByRole('button', { name: 'C++' })).toBeInTheDocument();
        expect(screen.queryByText(/no repositories found/i)).not.toBeInTheDocument();
        expect(screen.queryByText(/showing .* repositories/i)).not.toBeInTheDocument();
    });

    it('renders repositories with always-visible GitHub links and a stale-cache notice when present', () => {
        const refetch = vi.fn();
        useReposMock.mockReturnValue({
            data: [
                makeRepo(),
                makeRepo({ id: 2, name: 'beta', description: 'Second repo', language: 'C++' }),
            ],
            message: 'Serving cached results; GitHub is currently unavailable',
            loading: false,
            error: null,
            refetch,
        });

        renderRepos();

        expect(
            screen.getByRole('heading', { level: 1, name: 'GitHub Repositories' }),
        ).toBeInTheDocument();
        expect(screen.getByRole('status')).toHaveTextContent(
            'Serving cached results; GitHub is currently unavailable',
        );
        expect(screen.getByRole('heading', { name: 'alpha' })).toBeInTheDocument();
        expect(screen.getByRole('heading', { name: 'beta' })).toBeInTheDocument();
        expect(screen.getByText('Showing 2 of 2 repositories')).toBeInTheDocument();

        const alphaLink = screen.getByRole('link', { name: 'View alpha on GitHub' });
        expect(alphaLink).toHaveAttribute('href', 'https://github.com/javierGuerraDevelop/alpha');
        expect(alphaLink.className).not.toContain('opacity-0');

        fireEvent.click(screen.getByRole('button', { name: /refresh/i }));
        expect(refetch).toHaveBeenCalledTimes(1);
    });

    it('shows the empty state when the API returns no repositories', () => {
        useReposMock.mockReturnValue({
            data: [],
            message: null,
            loading: false,
            error: null,
            refetch: vi.fn(),
        });

        renderRepos();

        expect(screen.getByText('No repositories found')).toBeInTheDocument();
        expect(screen.getByText(/check back later for new projects/i)).toBeInTheDocument();
    });

    it('shows the error state with a retry action', () => {
        const refetch = vi.fn();
        useReposMock.mockReturnValue({
            data: null,
            message: null,
            loading: false,
            error: 'Failed to load repositories',
            refetch,
        });

        renderRepos();

        expect(screen.getByText('Something went wrong')).toBeInTheDocument();
        expect(screen.getByText('Failed to load repositories')).toBeInTheDocument();

        fireEvent.click(screen.getByRole('button', { name: /try again/i }));
        expect(refetch).toHaveBeenCalledTimes(1);
    });
});
