import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { MemoryRouter } from 'react-router-dom';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { ContactPage } from './ContactPage';

const { submitContactMock } = vi.hoisted(() => ({ submitContactMock: vi.fn() }));

vi.mock('@/hooks', () => ({
    useProfile: () => ({
        data: null,
        message: null,
        loading: false,
        error: null,
        refetch: vi.fn(),
    }),
}));

vi.mock('@/api', async (importOriginal) => {
    const actual = await importOriginal<typeof import('@/api')>();
    return {
        ...actual,
        submitContact: submitContactMock,
    };
});

function renderContact() {
    return render(
        <MemoryRouter>
            <ContactPage />
        </MemoryRouter>,
    );
}

function fillForm() {
    fireEvent.change(screen.getByLabelText(/^name/i), { target: { value: 'Jane Doe' } });
    fireEvent.change(screen.getByLabelText(/^email/i), { target: { value: 'jane@example.com' } });
    fireEvent.change(screen.getByLabelText(/^subject/i), { target: { value: 'Project inquiry' } });
    fireEvent.change(screen.getByLabelText(/^message/i), {
        target: { value: 'Hello from the test suite.' },
    });
}

describe('ContactPage', () => {
    beforeEach(() => {
        submitContactMock.mockReset();
    });

    it('submits the form, uses the real GitHub profile link, and shows the success state', async () => {
        submitContactMock.mockResolvedValue({ data: null, message: null });

        renderContact();

        expect(screen.getByRole('heading', { level: 1, name: 'Get in Touch' })).toBeInTheDocument();
        expect(screen.getByRole('link', { name: 'GitHub' })).toHaveAttribute(
            'href',
            'https://github.com/javierGuerraDevelop',
        );

        fillForm();
        fireEvent.click(screen.getByRole('button', { name: /send message/i }));

        await waitFor(() =>
            expect(submitContactMock).toHaveBeenCalledWith({
                name: 'Jane Doe',
                email: 'jane@example.com',
                subject: 'Project inquiry',
                message: 'Hello from the test suite.',
            }),
        );
        expect(await screen.findByRole('heading', { name: /message sent/i })).toBeInTheDocument();
    });

    it('enforces client-side D-015 validation bounds with an accessible alert', async () => {
        renderContact();

        fireEvent.change(screen.getByLabelText(/^name/i), { target: { value: '   ' } });
        fireEvent.change(screen.getByLabelText(/^email/i), {
            target: { value: 'jane@example.com' },
        });
        fireEvent.change(screen.getByLabelText(/^message/i), { target: { value: 'Hello' } });
        fireEvent.click(screen.getByRole('button', { name: /send message/i }));

        expect(await screen.findByRole('alert')).toHaveTextContent(/1–100 characters/i);
        expect(submitContactMock).not.toHaveBeenCalled();
    });

    it('includes the hidden website honeypot field when filled', async () => {
        submitContactMock.mockResolvedValue({ data: null, message: null });

        const { container } = renderContact();
        fillForm();
        const honeypot = container.querySelector('input[name="website"]') as HTMLInputElement;
        expect(honeypot).toBeInTheDocument();
        expect(honeypot.tabIndex).toBe(-1);

        fireEvent.change(honeypot, { target: { value: 'https://spam.example' } });
        fireEvent.click(screen.getByRole('button', { name: /send message/i }));

        await waitFor(() =>
            expect(submitContactMock).toHaveBeenCalledWith({
                name: 'Jane Doe',
                email: 'jane@example.com',
                subject: 'Project inquiry',
                message: 'Hello from the test suite.',
                website: 'https://spam.example',
            }),
        );
    });

    it('shows backend errors inside a role="alert" container', async () => {
        submitContactMock.mockRejectedValue(new Error('Please enter a valid email address'));

        renderContact();
        fillForm();
        fireEvent.click(screen.getByRole('button', { name: /send message/i }));

        expect(await screen.findByRole('alert')).toHaveTextContent(
            'Please enter a valid email address',
        );
        expect(screen.getByRole('button', { name: /send message/i })).toBeInTheDocument();
    });
});
