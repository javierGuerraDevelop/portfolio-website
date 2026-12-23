import { Link } from 'react-router-dom';
import { ArrowRight, Cpu, Mail, MapPin, ShieldCheck, Zap } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { GitHubIcon, LinkedInIcon, ProfileImage } from '@/components/shared';
import { useProfile } from '@/hooks';
import { DEFAULT_PROFILE } from '@/lib/profileDefaults';

const focusAreas = [
    { icon: Cpu, label: 'Modern C++ Systems' },
    { icon: ShieldCheck, label: 'Rust Memory Safety' },
    { icon: Zap, label: 'Fearless Concurrency' },
];

export function HomePage() {
    const { data: profile } = useProfile();

    const name = profile?.name || DEFAULT_PROFILE.name;
    const title = profile?.title || DEFAULT_PROFILE.title;
    const shortBio = profile?.shortBio || DEFAULT_PROFILE.shortBio;
    const location = profile?.location || DEFAULT_PROFILE.location;
    const email = profile?.email || DEFAULT_PROFILE.email;
    const socialLinks =
        profile?.socialLinks && profile.socialLinks.length > 0
            ? profile.socialLinks
            : DEFAULT_PROFILE.socialLinks;

    return (
        <div className='min-h-[calc(100vh-5rem)] flex items-center'>
            <div className='container mx-auto px-4 py-16 md:py-24'>
                <div className='grid lg:grid-cols-2 gap-12 lg:gap-16 items-center'>
                    {/* Content */}
                    <div className='space-y-8 order-2 lg:order-1'>
                        {/* Greeting & Identity */}
                        <div className='space-y-4'>
                            <div className='inline-flex items-center gap-2 px-3 py-1 rounded-full bg-primary/10 border border-primary/25 text-primary font-mono text-xs md:text-sm opacity-0 animate-fade-in'>
                                <span
                                    className='w-2 h-2 rounded-full bg-primary'
                                    aria-hidden='true'
                                />
                                C++ → Rust · Systems &amp; Backend Engineering
                            </div>
                            <h1 className='text-4xl md:text-5xl lg:text-6xl font-display font-bold tracking-tight leading-[1.08] opacity-0 animate-fade-in animation-delay-150'>
                                <span className='gradient-text'>{name}</span>
                            </h1>
                            <h2 className='text-xl md:text-2xl text-foreground/85 font-medium opacity-0 animate-fade-in animation-delay-300'>
                                {title}
                            </h2>
                        </div>

                        {/* Bio */}
                        <p className='text-muted-foreground text-base md:text-lg leading-relaxed max-w-xl opacity-0 animate-fade-in animation-delay-450'>
                            {shortBio}
                        </p>

                        {/* Core Focus Highlights */}
                        <ul className='flex flex-wrap gap-2.5 opacity-0 animate-fade-in animation-delay-450'>
                            {focusAreas.map((item) => (
                                <li
                                    key={item.label}
                                    className='inline-flex items-center gap-2 px-3 py-1.5 rounded-lg surface-card text-xs font-mono text-foreground/90'
                                >
                                    <item.icon
                                        className='w-3.5 h-3.5 text-primary'
                                        aria-hidden='true'
                                    />
                                    {item.label}
                                </li>
                            ))}
                        </ul>

                        {/* Location & Email */}
                        <div className='flex flex-wrap gap-5 text-sm text-muted-foreground opacity-0 animate-fade-in animation-delay-450'>
                            <span className='flex items-center gap-1.5'>
                                <MapPin className='w-4 h-4 text-primary' aria-hidden='true' />
                                {location}
                            </span>
                            <a
                                href={`mailto:${email}`}
                                className='flex items-center gap-1.5 hover:text-foreground transition-colors'
                            >
                                <Mail className='w-4 h-4 text-primary' aria-hidden='true' />
                                {email}
                            </a>
                        </div>

                        {/* CTAs */}
                        <div className='flex flex-wrap gap-4 opacity-0 animate-fade-in animation-delay-600'>
                            <Button asChild size='lg' variant='gradient'>
                                <Link to='/repos'>
                                    View My Work
                                    <ArrowRight className='w-4 h-4 ml-2' aria-hidden='true' />
                                </Link>
                            </Button>
                            <Button asChild size='lg' variant='outline'>
                                <Link to='/contact'>Get in Touch</Link>
                            </Button>
                        </div>

                        {/* Social Links */}
                        <div className='flex gap-3 pt-2 opacity-0 animate-fade-in animation-delay-600'>
                            {socialLinks.map((social) => (
                                <a
                                    key={social.name}
                                    href={social.url}
                                    target='_blank'
                                    rel='noopener noreferrer'
                                    className='w-11 h-11 rounded-lg bg-muted/60 hover:bg-primary/15 border border-border hover:border-primary/40 flex items-center justify-center transition-all duration-200 hover:-translate-y-0.5 text-muted-foreground hover:text-primary'
                                    aria-label={social.name}
                                >
                                    {social.icon === 'github' && <GitHubIcon className='w-5 h-5' />}
                                    {social.icon === 'linkedin' && (
                                        <LinkedInIcon className='w-5 h-5' />
                                    )}
                                </a>
                            ))}
                        </div>
                    </div>

                    {/* Profile Image */}
                    <div className='flex justify-center lg:justify-end order-1 lg:order-2 opacity-0 animate-scale-in animation-delay-300'>
                        <div className='relative'>
                            <div
                                className='absolute -inset-4 bg-gradient-to-tr from-orange-500/20 via-amber-500/15 to-sky-500/20 rounded-3xl blur-2xl animate-pulse-glow'
                                aria-hidden='true'
                            />
                            <ProfileImage
                                src='/images/profile.jpg'
                                alt={name}
                                size='xl'
                                className='relative z-10'
                            />
                        </div>
                    </div>
                </div>
            </div>
        </div>
    );
}
