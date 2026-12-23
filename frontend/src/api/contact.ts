import { apiPost } from './client';
import type { ApiResult, ContactMessage } from './types';

export const CONTACT_LIMITS = {
    nameMax: 100,
    emailMax: 254,
    subjectMax: 150,
    messageMax: 5000,
    websiteMax: 200,
} as const;

export function submitContact(
    payload: ContactMessage,
    signal?: AbortSignal,
): Promise<ApiResult<null>> {
    return apiPost<null, ContactMessage>('/api/contact', payload, { signal });
}
