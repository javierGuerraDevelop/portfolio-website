import type { Social } from '@/api';

export const GITHUB_PROFILE_URL = 'https://github.com/javierGuerraDevelop';
export const LINKEDIN_PROFILE_URL = 'https://www.linkedin.com/in/javierguerradevelop/';

export const DEFAULT_PROFILE = {
    name: 'Javier Guerra',
    title: 'Systems Software Engineer',
    email: 'guerrajavierswe@att.net',
    location: 'United States',
    shortBio:
        'Systems software engineer with a foundation in low-level, high-performance modern C++, transitioning to Rust for memory safety, fearless concurrency, and reliable backend services.',
    socialLinks: [
        { name: 'GitHub', url: GITHUB_PROFILE_URL, icon: 'github' },
        { name: 'LinkedIn', url: LINKEDIN_PROFILE_URL, icon: 'linkedin' },
    ] satisfies Social[],
} as const;
