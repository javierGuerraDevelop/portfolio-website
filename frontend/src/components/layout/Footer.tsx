import { Link } from 'react-router-dom';
import { Terminal } from 'lucide-react';
import { Separator } from '@/components/ui/separator';
import { GitHubIcon, LinkedInIcon } from '@/components/shared';
import { GITHUB_PROFILE_URL, LINKEDIN_PROFILE_URL } from '@/lib/profileDefaults';

const socialLinks = [
    { icon: GitHubIcon, href: GITHUB_PROFILE_URL, label: 'GitHub' },
    { icon: LinkedInIcon, href: LINKEDIN_PROFILE_URL, label: 'LinkedIn' },
];

const footerLinks = [
    { name: 'Home', path: '/' },
    { name: 'About', path: '/about' },
    { name: 'Repos', path: '/repos' },
    { name: 'Contact', path: '/contact' },
];

export function Footer() {
    const currentYear = new Date().getFullYear();

    return (
        <footer className='mt-auto border-t border-border/80 bg-background/70 backdrop-blur-sm'>
            <div className='container mx-auto px-4 py-12'>
                <div className='grid grid-cols-1 md:grid-cols-3 gap-8'>
                    {/* Brand */}
                    <div className='space-y-4'>
                        <Link
                            to='/'
                            className='inline-flex items-center gap-2.5 text-lg font-display font-bold'
                        >
                            <span className='w-9 h-9 rounded-lg bg-primary/15 border border-primary/30 flex items-center justify-center text-primary'>
                                <Terminal className='w-4 h-4' aria-hidden='true' />
                            </span>
                            <span className='gradient-text'>Javier Guerra</span>
                        </Link>
                        <p className='text-muted-foreground text-sm max-w-xs leading-relaxed'>
                            Systems engineering rooted in modern C++, advancing into Rust for memory
                            safety, fearless concurrency, and reliable backend services.
                        </p>
                    </div>

                    {/* Quick Links */}
                    <div className='space-y-4'>
                        <h3 className='font-semibold text-foreground text-sm uppercase tracking-wider font-mono'>
                            Navigation
                        </h3>
                        <nav aria-label='Footer' className='flex flex-col gap-2'>
                            {footerLinks.map((link) => (
                                <Link
                                    key={link.path}
                                    to={link.path}
                                    className='text-muted-foreground hover:text-foreground transition-colors text-sm w-fit'
                                >
                                    {link.name}
                                </Link>
                            ))}
                        </nav>
                    </div>

                    {/* Social Links */}
                    <div className='space-y-4'>
                        <h3 className='font-semibold text-foreground text-sm uppercase tracking-wider font-mono'>
                            Connect
                        </h3>
                        <div className='flex gap-3'>
                            {socialLinks.map((social) => (
                                <a
                                    key={social.label}
                                    href={social.href}
                                    target='_blank'
                                    rel='noopener noreferrer'
                                    className='w-10 h-10 rounded-lg bg-muted/70 hover:bg-primary/15 border border-border hover:border-primary/40 flex items-center justify-center transition-all duration-200 hover:-translate-y-0.5 text-muted-foreground hover:text-primary'
                                    aria-label={social.label}
                                >
                                    <social.icon className='w-5 h-5' />
                                </a>
                            ))}
                        </div>
                    </div>
                </div>

                <Separator className='my-8' />

                {/* Bottom */}
                <div className='flex flex-col sm:flex-row items-center justify-between gap-4 text-sm text-muted-foreground'>
                    <p>© {currentYear} Javier Guerra. All rights reserved.</p>
                    <p className='font-mono text-xs'>Built with Rust, Axum &amp; React</p>
                </div>
            </div>
        </footer>
    );
}
