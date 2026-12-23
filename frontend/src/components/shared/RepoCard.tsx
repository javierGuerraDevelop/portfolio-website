import { Star, GitFork, ExternalLink, Circle } from 'lucide-react';
import { Card, CardContent, CardFooter, CardHeader } from '@/components/ui/card';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import type { Repository } from '@/api';
import { getLanguageColor } from '@/lib/utils';

interface RepoCardProps {
    repo: Repository;
}

export function RepoCard({ repo }: RepoCardProps) {
    return (
        <Card className='group h-full flex flex-col surface-card hover:border-primary/40 transition-all duration-300 hover:shadow-lg hover:shadow-primary/5 hover:-translate-y-1'>
            <CardHeader className='pb-3'>
                <div className='flex items-start justify-between gap-2'>
                    <h3 className='font-display font-semibold text-lg group-hover:text-primary transition-colors truncate'>
                        {repo.name}
                    </h3>
                    <Button
                        variant='ghost'
                        size='icon'
                        className='shrink-0 h-8 w-8 text-muted-foreground hover:text-primary focus-visible:text-primary'
                        asChild
                    >
                        <a
                            href={repo.html_url}
                            target='_blank'
                            rel='noopener noreferrer'
                            aria-label={`View ${repo.name} on GitHub`}
                        >
                            <ExternalLink className='w-4 h-4' aria-hidden='true' />
                        </a>
                    </Button>
                </div>
                <p className='text-sm text-muted-foreground line-clamp-2 min-h-[40px]'>
                    {repo.description || 'No description available'}
                </p>
            </CardHeader>

            <CardContent className='flex-1 pb-3'>
                {repo.topics && repo.topics.length > 0 && (
                    <div className='flex flex-wrap gap-1.5'>
                        {repo.topics.slice(0, 4).map((topic) => (
                            <Badge key={topic} variant='ghost' className='text-xs font-mono'>
                                {topic}
                            </Badge>
                        ))}
                        {repo.topics.length > 4 && (
                            <Badge variant='ghost' className='text-xs font-mono'>
                                +{repo.topics.length - 4}
                            </Badge>
                        )}
                    </div>
                )}
            </CardContent>

            <CardFooter className='pt-3 border-t border-border/60'>
                <div className='flex items-center justify-between w-full text-sm text-muted-foreground'>
                    <div className='flex items-center gap-4'>
                        {repo.language && (
                            <span className='flex items-center gap-1.5 font-mono text-xs text-foreground/90'>
                                <Circle
                                    className='w-2.5 h-2.5 fill-current'
                                    style={{ color: getLanguageColor(repo.language) }}
                                    aria-hidden='true'
                                />
                                {repo.language}
                            </span>
                        )}
                        <span
                            className='flex items-center gap-1'
                            aria-label={`${repo.stargazers_count} stars`}
                        >
                            <Star className='w-3.5 h-3.5' aria-hidden='true' />
                            {repo.stargazers_count}
                        </span>
                        <span
                            className='flex items-center gap-1'
                            aria-label={`${repo.forks_count} forks`}
                        >
                            <GitFork className='w-3.5 h-3.5' aria-hidden='true' />
                            {repo.forks_count}
                        </span>
                    </div>
                </div>
            </CardFooter>
        </Card>
    );
}
