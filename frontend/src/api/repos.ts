import { apiGet } from './client';
import type { ApiResult, Repository } from './types';

export function fetchRepos(signal?: AbortSignal): Promise<ApiResult<Repository[]>> {
    return apiGet<Repository[]>('/api/repos', { signal });
}
