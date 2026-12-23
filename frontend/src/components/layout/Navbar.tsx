import { useState, useEffect } from 'react';
import { Link, useLocation } from 'react-router-dom';
import { Menu, Terminal, X } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/utils';

const navItems = [
    { name: 'Home', path: '/' },
    { name: 'About', path: '/about' },
    { name: 'Repos', path: '/repos' },
    { name: 'Contact', path: '/contact' },
];

export function Navbar() {
    const [openPath, setOpenPath] = useState<string | null>(null);
    const [scrolled, setScrolled] = useState(false);
    const location = useLocation();
    const isOpen = openPath === location.pathname;

    useEffect(() => {
        const handleScroll = () => {
            setScrolled(window.scrollY > 20);
        };
        handleScroll();
        window.addEventListener('scroll', handleScroll, { passive: true });
        return () => window.removeEventListener('scroll', handleScroll);
    }, []);

    const toggleMenu = () => {
        setOpenPath((prev) => (prev === location.pathname ? null : location.pathname));
    };

    return (
        <header
            className={cn(
                'fixed top-0 left-0 right-0 z-50 transition-all duration-300',
                scrolled
                    ? 'bg-background/85 backdrop-blur-lg border-b border-border/80 shadow-lg shadow-black/20'
                    : 'bg-background/40 backdrop-blur-sm border-b border-transparent',
            )}
        >
            <nav aria-label='Primary' className='container mx-auto px-4'>
                <div className='flex items-center justify-between h-16 md:h-20'>
                    {/* Brand / Home link */}
                    <Link
                        to='/'
                        onClick={() => setOpenPath(null)}
                        className='flex items-center gap-2.5 group focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring rounded-lg px-1 py-1'
                    >
                        <span className='w-9 h-9 rounded-lg bg-primary/15 border border-primary/30 flex items-center justify-center text-primary group-hover:bg-primary/20 transition-colors'>
                            <Terminal className='w-4 h-4' aria-hidden='true' />
                        </span>
                        <span className='font-display font-semibold tracking-tight text-foreground group-hover:text-primary transition-colors'>
                            Javier Guerra
                        </span>
                    </Link>

                    {/* Desktop Navigation */}
                    <div className='hidden md:flex items-center gap-1'>
                        {navItems.map((item) => {
                            const isActive = location.pathname === item.path;
                            return (
                                <Link
                                    key={item.path}
                                    to={item.path}
                                    aria-current={isActive ? 'page' : undefined}
                                    className={cn(
                                        'px-4 py-2 rounded-lg text-sm font-medium transition-all duration-200 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring',
                                        isActive
                                            ? 'bg-primary/15 text-primary border border-primary/25'
                                            : 'text-muted-foreground hover:text-foreground hover:bg-muted/60 border border-transparent',
                                    )}
                                >
                                    {item.name}
                                </Link>
                            );
                        })}
                    </div>

                    {/* Mobile Menu Button */}
                    <Button
                        variant='ghost'
                        size='icon'
                        className='md:hidden'
                        onClick={toggleMenu}
                        aria-expanded={isOpen}
                        aria-controls='mobile-navigation'
                        aria-label={isOpen ? 'Close navigation menu' : 'Open navigation menu'}
                    >
                        {isOpen ? (
                            <X className='w-5 h-5' aria-hidden='true' />
                        ) : (
                            <Menu className='w-5 h-5' aria-hidden='true' />
                        )}
                    </Button>
                </div>

                {/* Mobile Navigation */}
                <div
                    id='mobile-navigation'
                    hidden={!isOpen}
                    className='md:hidden pb-4 pt-2 border-t border-border/80'
                >
                    <div className='flex flex-col gap-1'>
                        {navItems.map((item) => {
                            const isActive = location.pathname === item.path;
                            return (
                                <Link
                                    key={item.path}
                                    to={item.path}
                                    onClick={() => setOpenPath(null)}
                                    aria-current={isActive ? 'page' : undefined}
                                    className={cn(
                                        'px-4 py-3 rounded-lg text-sm font-medium transition-all duration-200',
                                        isActive
                                            ? 'bg-primary/15 text-primary'
                                            : 'text-muted-foreground hover:text-foreground hover:bg-muted/60',
                                    )}
                                >
                                    {item.name}
                                </Link>
                            );
                        })}
                    </div>
                </div>
            </nav>
        </header>
    );
}
