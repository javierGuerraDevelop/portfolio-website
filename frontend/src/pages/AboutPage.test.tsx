import { render, screen } from '@testing-library/react';
import { MemoryRouter } from 'react-router-dom';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { AboutPage } from './AboutPage';
import type { Profile } from '@/api';

const { useProfileMock } = vi.hoisted(() => ({ useProfileMock: vi.fn() }));

vi.mock('@/hooks', () => ({
    useProfile: useProfileMock,
}));

function makeProfile(overrides: Partial<Profile> = {}): Profile {
    return {
        name: 'Javier Guerra',
        title: 'Systems Software Engineer',
        email: 'guerrajavierswe@att.net',
        location: 'United States',
        bio: 'Modern C++ background.\n\nTransitioning to Rust for memory safety.',
        shortBio: 'Systems engineer',
        skills: [],
        socialLinks: [],
        experience: [],
        education: [],
        ...overrides,
    };
}

function renderAbout() {
    return render(
        <MemoryRouter>
            <AboutPage />
        </MemoryRouter>,
    );
}

describe('AboutPage', () => {
    beforeEach(() => {
        useProfileMock.mockReset();
    });

    it('hides the Skills section and separators when skills, experience, and education are empty', () => {
        useProfileMock.mockReturnValue({
            data: makeProfile(),
            message: null,
            loading: false,
            error: null,
            refetch: vi.fn(),
        });

        const { container } = renderAbout();

        expect(
            screen.getByRole('heading', { level: 1, name: 'Javier Guerra' }),
        ).toBeInTheDocument();
        expect(screen.queryByText('Skills & Technologies')).not.toBeInTheDocument();
        expect(container.querySelectorAll('[data-orientation="horizontal"]')).toHaveLength(0);
    });

    it('renders populated skills cleanly with a single separator', () => {
        useProfileMock.mockReturnValue({
            data: makeProfile({
                skills: [{ category: 'Systems & Languages', items: ['C++', 'Rust'] }],
            }),
            message: null,
            loading: false,
            error: null,
            refetch: vi.fn(),
        });

        const { container } = renderAbout();

        expect(screen.getByRole('heading', { name: 'Skills & Technologies' })).toBeInTheDocument();
        expect(screen.getByText('Systems & Languages')).toBeInTheDocument();
        expect(screen.getByText('Rust')).toBeInTheDocument();
        expect(container.querySelectorAll('[data-orientation="horizontal"]')).toHaveLength(1);
    });
});
