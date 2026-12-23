import { useState, useEffect, useCallback, useRef } from 'react';
import { fetchProfile, fetchRepos, type ApiResult, type Profile, type Repository } from '@/api';

interface UseApiState<T> {
    data: T | null;
    message: string | null;
    loading: boolean;
    error: string | null;
}

interface UseApiOptions {
    immediate?: boolean;
}

function isAbortError(err: unknown): boolean {
    return err instanceof DOMException
        ? err.name === 'AbortError'
        : err instanceof Error && err.name === 'AbortError';
}

export function useApi<T>(
    fetcher: (signal: AbortSignal) => Promise<ApiResult<T>>,
    options: UseApiOptions = { immediate: true },
) {
    const immediate = options.immediate ?? true;
    const [state, setState] = useState<UseApiState<T>>({
        data: null,
        message: null,
        loading: immediate,
        error: null,
    });

    const controllerRef = useRef<AbortController | null>(null);

    const runFetch = useCallback(async () => {
        controllerRef.current?.abort();
        const controller = new AbortController();
        controllerRef.current = controller;

        setState((prev) => ({ ...prev, loading: true, error: null }));

        try {
            const result = await fetcher(controller.signal);
            if (controller.signal.aborted) {
                return;
            }
            setState({
                data: result.data,
                message: result.message,
                loading: false,
                error: null,
            });
        } catch (err) {
            if (controller.signal.aborted || isAbortError(err)) {
                return;
            }
            const errorMessage = err instanceof Error ? err.message : 'An error occurred';
            setState({
                data: null,
                message: null,
                loading: false,
                error: errorMessage,
            });
        }
    }, [fetcher]);

    useEffect(() => {
        if (!immediate) {
            return;
        }

        let cancelled = false;
        const controller = new AbortController();
        controllerRef.current?.abort();
        controllerRef.current = controller;

        fetcher(controller.signal)
            .then((result) => {
                if (cancelled || controller.signal.aborted) {
                    return;
                }
                setState({
                    data: result.data,
                    message: result.message,
                    loading: false,
                    error: null,
                });
            })
            .catch((err: unknown) => {
                if (cancelled || controller.signal.aborted || isAbortError(err)) {
                    return;
                }
                const errorMessage = err instanceof Error ? err.message : 'An error occurred';
                setState({
                    data: null,
                    message: null,
                    loading: false,
                    error: errorMessage,
                });
            });

        return () => {
            cancelled = true;
            controller.abort();
        };
    }, [fetcher, immediate]);

    return {
        ...state,
        refetch: runFetch,
    };
}

export function useProfile() {
    return useApi<Profile>(fetchProfile);
}

export function useRepos() {
    return useApi<Repository[]>(fetchRepos);
}
