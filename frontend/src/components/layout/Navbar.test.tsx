import { fireEvent, render, screen } from '@testing-library/react';
import { MemoryRouter } from 'react-router-dom';
import { describe, expect, it } from 'vitest';
import { Navbar } from './Navbar';

describe('Navbar', () => {
    it('renders a brand link to home and marks the active route with aria-current="page"', () => {
        render(
            <MemoryRouter initialEntries={['/repos']}>
                <Navbar />
            </MemoryRouter>,
        );

        expect(screen.getByRole('link', { name: 'Javier Guerra' })).toHaveAttribute('href', '/');

        const activeReposLinks = screen.getAllByRole('link', { name: 'Repos' });
        expect(activeReposLinks[0]).toHaveAttribute('aria-current', 'page');

        const homeLinks = screen.getAllByRole('link', { name: 'Home' });
        expect(homeLinks[0]).not.toHaveAttribute('aria-current');
    });

    it('toggles mobile navigation with aria-expanded and aria-controls', () => {
        render(
            <MemoryRouter initialEntries={['/']}>
                <Navbar />
            </MemoryRouter>,
        );

        const toggle = screen.getByRole('button', { name: /open navigation menu/i });
        expect(toggle).toHaveAttribute('aria-expanded', 'false');
        expect(toggle).toHaveAttribute('aria-controls', 'mobile-navigation');

        fireEvent.click(toggle);
        expect(toggle).toHaveAttribute('aria-expanded', 'true');
        expect(toggle).toHaveAttribute('aria-label', 'Close navigation menu');
    });
});
