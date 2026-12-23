import type { ReactNode } from 'react';
import { Navbar } from './Navbar';
import { Footer } from './Footer';

interface LayoutProps {
    children: ReactNode;
}

export function Layout({ children }: LayoutProps) {
    return (
        <div className='min-h-screen flex flex-col'>
            <a
                href='#main-content'
                className='sr-only focus:not-sr-only focus:fixed focus:top-4 focus:left-4 focus:z-[60] focus:px-4 focus:py-2 focus:rounded-lg focus:bg-primary focus:text-primary-foreground focus:font-medium focus:outline-none focus:ring-2 focus:ring-ring'
            >
                Skip to main content
            </a>

            {/* Background effects */}
            <div
                className='fixed inset-0 -z-10 overflow-hidden pointer-events-none'
                aria-hidden='true'
            >
                <div className='absolute -top-24 -left-32 w-96 h-96 bg-orange-500/12 rounded-full blur-[120px] animate-float' />
                <div className='absolute top-1/3 -right-32 w-[28rem] h-[28rem] bg-sky-500/10 rounded-full blur-[130px] animate-float animation-delay-300' />
                <div className='absolute bottom-0 left-1/3 w-80 h-80 bg-amber-500/8 rounded-full blur-[110px] animate-float animation-delay-600' />

                <div
                    className='absolute inset-0 opacity-[0.035]'
                    style={{
                        backgroundImage: `linear-gradient(rgba(255,255,255,.14) 1px, transparent 1px),
                             linear-gradient(90deg, rgba(255,255,255,.14) 1px, transparent 1px)`,
                        backgroundSize: '56px 56px',
                    }}
                />
            </div>

            <Navbar />
            <main id='main-content' className='flex-1 pt-16 md:pt-20'>
                {children}
            </main>
            <Footer />
        </div>
    );
}
