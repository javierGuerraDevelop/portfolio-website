import { useState, useMemo } from 'react';
import { Search, Filter, FolderGit2, Info, RefreshCw } from 'lucide-react';
import { Input } from '@/components/ui/input';
import { Button } from '@/components/ui/button';
import { Skeleton } from '@/components/ui/skeleton';
import { SectionHeader, RepoCard, ErrorMessage } from '@/components/shared';
import { useRepos } from '@/hooks';

const DEFAULT_LANGUAGE_FILTERS = ['All', 'Rust', 'C++', 'C', 'TypeScript', 'Python', 'Go'];

export function ReposPage() {
    const { data: repos, message, loading, error, refetch } = useRepos();
    const [searchQuery, setSearchQuery] = useState('');
    const [selectedLanguage, setSelectedLanguage] = useState('All');

    const availableLanguages = useMemo(() => {
        if (!repos || repos.length === 0) return DEFAULT_LANGUAGE_FILTERS;
        const languages = new Set(
            repos.map((repo) => repo.language).filter((lang): lang is string => lang !== null),
        );
        return ['All', ...Array.from(languages).sort()];
    }, [repos]);

    const filteredRepos = useMemo(() => {
        if (!repos) return [];
        const query = searchQuery.trim().toLowerCase();

        return repos.filter((repo) => {
            const matchesSearch =
                query.length === 0 ||
                repo.name.toLowerCase().includes(query) ||
                repo.description?.toLowerCase().includes(query) ||
                repo.topics?.some((topic) => topic.toLowerCase().includes(query));

            const matchesLanguage =
                selectedLanguage === 'All' || repo.language === selectedLanguage;

            return matchesSearch && matchesLanguage;
        });
    }, [repos, searchQuery, selectedLanguage]);

    if (error) {
        return (
            <div className='container mx-auto px-4 py-16 md:py-24'>
                <SectionHeader
                    title='GitHub Repositories'
                    subtitle='Pinned systems, backend, and open-source projects'
                    level={1}
                />
                <ErrorMessage message={error} onRetry={refetch} className='mt-12' />
            </div>
        );
    }

    return (
        <div className='container mx-auto px-4 py-16 md:py-24'>
            <SectionHeader
                title='GitHub Repositories'
                subtitle='Pinned systems, backend, and open-source projects'
                level={1}
            />

            {/* Stale-cache / degraded-mode notice */}
            {!loading && message && (
                <div
                    role='status'
                    className='max-w-2xl mx-auto mb-8 flex flex-col sm:flex-row sm:items-center justify-between gap-3 px-4 py-3 rounded-xl bg-amber-500/10 border border-amber-500/30 text-amber-200 text-sm'
                >
                    <div className='flex items-center gap-2.5'>
                        <Info className='w-4 h-4 shrink-0 text-amber-400' aria-hidden='true' />
                        <span>{message}</span>
                    </div>
                    <Button
                        type='button'
                        variant='ghost'
                        size='sm'
                        onClick={refetch}
                        className='self-start sm:self-auto text-amber-200 hover:text-amber-100 hover:bg-amber-500/15 gap-1.5 h-8'
                    >
                        <RefreshCw className='w-3.5 h-3.5' aria-hidden='true' />
                        Refresh
                    </Button>
                </div>
            )}

            {/* Filters */}
            <div className='mb-10 space-y-4'>
                <div className='relative max-w-md mx-auto'>
                    <Search
                        className='absolute left-3.5 top-1/2 -translate-y-1/2 w-4 h-4 text-muted-foreground'
                        aria-hidden='true'
                    />
                    <Input
                        type='search'
                        aria-label='Search repositories'
                        placeholder='Search repositories, topics...'
                        value={searchQuery}
                        onChange={(e) => setSearchQuery(e.target.value)}
                        className='pl-10'
                    />
                </div>

                <div
                    role='group'
                    aria-label='Filter repositories by language'
                    className='flex flex-wrap justify-center gap-2'
                >
                    {availableLanguages.slice(0, 10).map((language) => (
                        <Button
                            key={language}
                            type='button'
                            variant={selectedLanguage === language ? 'default' : 'outline'}
                            size='sm'
                            aria-pressed={selectedLanguage === language}
                            onClick={() => setSelectedLanguage(language)}
                            className='font-mono text-xs transition-all duration-200'
                        >
                            {language}
                        </Button>
                    ))}
                </div>

                {!loading && (
                    <p className='text-center text-sm text-muted-foreground font-mono'>
                        Showing {filteredRepos.length} of {repos?.length || 0} repositories
                    </p>
                )}
            </div>

            {/* Loading State */}
            {loading && (
                <div className='grid sm:grid-cols-2 lg:grid-cols-3 gap-6'>
                    {Array.from({ length: 6 }).map((_, i) => (
                        <div key={i} className='space-y-4 p-6 surface-card rounded-xl'>
                            <Skeleton className='h-6 w-3/4' />
                            <Skeleton className='h-4 w-full' />
                            <Skeleton className='h-4 w-2/3' />
                            <div className='flex gap-2'>
                                <Skeleton className='h-5 w-16 rounded-full' />
                                <Skeleton className='h-5 w-16 rounded-full' />
                            </div>
                            <div className='flex justify-between pt-4 border-t border-border'>
                                <Skeleton className='h-4 w-20' />
                                <Skeleton className='h-4 w-16' />
                            </div>
                        </div>
                    ))}
                </div>
            )}

            {/* Repos Grid */}
            {!loading && filteredRepos.length > 0 && (
                <div className='grid sm:grid-cols-2 lg:grid-cols-3 gap-6'>
                    {filteredRepos.map((repo, index) => (
                        <div
                            key={repo.id}
                            className='opacity-0 animate-fade-in-up'
                            style={{ animationDelay: `${Math.min(index * 50, 500)}ms` }}
                        >
                            <RepoCard repo={repo} />
                        </div>
                    ))}
                </div>
            )}

            {/* Empty Filter State */}
            {!loading && filteredRepos.length === 0 && repos && repos.length > 0 && (
                <div className='text-center py-16'>
                    <div className='w-16 h-16 rounded-full bg-muted/50 flex items-center justify-center mx-auto mb-4'>
                        <Filter className='w-8 h-8 text-muted-foreground' aria-hidden='true' />
                    </div>
                    <h2 className='text-lg font-semibold mb-2'>No matching repositories</h2>
                    <p className='text-muted-foreground mb-4'>
                        Try adjusting your search or filter criteria
                    </p>
                    <Button
                        type='button'
                        variant='outline'
                        onClick={() => {
                            setSearchQuery('');
                            setSelectedLanguage('All');
                        }}
                    >
                        Clear Filters
                    </Button>
                </div>
            )}

            {/* No Repos State */}
            {!loading && (!repos || repos.length === 0) && !error && (
                <div className='text-center py-16'>
                    <div className='w-16 h-16 rounded-full bg-muted/50 flex items-center justify-center mx-auto mb-4'>
                        <FolderGit2 className='w-8 h-8 text-muted-foreground' aria-hidden='true' />
                    </div>
                    <h2 className='text-lg font-semibold mb-2'>No repositories found</h2>
                    <p className='text-muted-foreground'>Check back later for new projects</p>
                </div>
            )}
        </div>
    );
}
