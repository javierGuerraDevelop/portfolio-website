import { afterEach, describe, expect, it, vi } from 'vitest';
import { ApiError, apiGet, apiPost } from './client';

describe('api client', () => {
    afterEach(() => {
        vi.restoreAllMocks();
    });

    it('omits Content-Type header on GET requests and passes AbortSignal', async () => {
        const fetchSpy = vi.spyOn(globalThis, 'fetch').mockResolvedValue(
            new Response(
                JSON.stringify({
                    success: true,
                    message: 'Serving cached results; GitHub is currently unavailable',
                    data: [{ id: 1 }],
                }),
                { status: 200, headers: { 'Content-Type': 'application/json' } },
            ),
        );

        const controller = new AbortController();
        const result = await apiGet<Array<{ id: number }>>('/api/repos', {
            signal: controller.signal,
        });

        expect(result.data).toEqual([{ id: 1 }]);
        expect(result.message).toBe('Serving cached results; GitHub is currently unavailable');

        expect(fetchSpy).toHaveBeenCalledTimes(1);
        const [, init] = fetchSpy.mock.calls[0];
        expect(init?.method).toBe('GET');
        expect(init?.signal).toBe(controller.signal);
        const headers = init?.headers as Record<string, string>;
        expect(headers.Accept).toBe('application/json');
        expect(headers['Content-Type']).toBeUndefined();
    });

    it('parses non-JSON error responses defensively without throwing JSON syntax errors', async () => {
        vi.spyOn(globalThis, 'fetch').mockResolvedValue(
            new Response('<html><body>502 Bad Gateway</body></html>', {
                status: 502,
                headers: { 'Content-Type': 'text/html' },
            }),
        );

        const err = await apiGet('/api/repos').catch((e: unknown) => e);
        expect(err).toBeInstanceOf(ApiError);
        expect(err).toMatchObject({
            status: 502,
            message: 'Request failed with status 502',
        });
    });

    it('extracts backend error messages on non-OK POST responses', async () => {
        vi.spyOn(globalThis, 'fetch').mockResolvedValue(
            new Response(
                JSON.stringify({
                    success: false,
                    error: 'Invalid contact request: email',
                }),
                { status: 400, headers: { 'Content-Type': 'application/json' } },
            ),
        );

        await expect(
            apiPost('/api/contact', {
                name: 'Jane',
                email: 'bad',
                subject: '',
                message: 'Hello',
            }),
        ).rejects.toThrow('Invalid contact request: email');
    });
});
