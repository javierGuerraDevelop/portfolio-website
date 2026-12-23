import { apiGet } from './client';
import type { ApiResult, Profile } from './types';

export function fetchProfile(signal?: AbortSignal): Promise<ApiResult<Profile>> {
    return apiGet<Profile>('/api/profile', { signal });
}
