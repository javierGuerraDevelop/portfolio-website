import type { APIResponse, ApiResult } from './types';

function getApiBaseUrl(): string {
    const raw = import.meta.env.VITE_API_URL ?? '';
    return raw.endsWith('/') ? raw.slice(0, -1) : raw;
}

export class ApiError extends Error {
    readonly status?: number;

    constructor(message: string, status?: number) {
        super(message);
        this.name = 'ApiError';
        this.status = status;
    }
}

async function parseEnvelope<T>(response: Response): Promise<APIResponse<T> | null> {
    const text = await response.text();
    if (!text) {
        return null;
    }

    try {
        const parsed: unknown = JSON.parse(text);
        if (parsed && typeof parsed === 'object' && 'success' in parsed) {
            return parsed as APIResponse<T>;
        }
        return null;
    } catch {
        return null;
    }
}

async function handleResponse<T>(response: Response): Promise<ApiResult<T>> {
    const envelope = await parseEnvelope<T>(response);

    if (!response.ok) {
        const message =
            envelope?.error || envelope?.message || `Request failed with status ${response.status}`;
        throw new ApiError(message, response.status);
    }

    if (!envelope) {
        throw new ApiError('Received an unexpected response from the server.', response.status);
    }

    if (!envelope.success) {
        throw new ApiError(envelope.error || 'An unexpected error occurred.', response.status);
    }

    return {
        data: envelope.data ?? null,
        message: envelope.message ?? null,
    };
}

export async function apiGet<T>(
    endpoint: string,
    options?: { signal?: AbortSignal },
): Promise<ApiResult<T>> {
    const response = await fetch(`${getApiBaseUrl()}${endpoint}`, {
        method: 'GET',
        headers: {
            Accept: 'application/json',
        },
        signal: options?.signal,
    });

    return handleResponse<T>(response);
}

export async function apiPost<T, B>(
    endpoint: string,
    body: B,
    options?: { signal?: AbortSignal },
): Promise<ApiResult<T>> {
    const response = await fetch(`${getApiBaseUrl()}${endpoint}`, {
        method: 'POST',
        headers: {
            'Content-Type': 'application/json',
            Accept: 'application/json',
        },
        body: JSON.stringify(body),
        signal: options?.signal,
    });

    return handleResponse<T>(response);
}
