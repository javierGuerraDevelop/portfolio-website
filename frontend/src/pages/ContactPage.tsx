import { useState } from 'react';
import { Send, Mail, MapPin, CheckCircle2, Loader2 } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { Label } from '@/components/ui/label';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { GitHubIcon, LinkedInIcon, SectionHeader } from '@/components/shared';
import { CONTACT_LIMITS, submitContact, type ContactMessage } from '@/api';
import { useProfile } from '@/hooks';
import { DEFAULT_PROFILE } from '@/lib/profileDefaults';

interface ContactFormState {
    name: string;
    email: string;
    subject: string;
    message: string;
    website: string;
}

const INITIAL_FORM: ContactFormState = {
    name: '',
    email: '',
    subject: '',
    message: '',
    website: '',
};

function validateContactForm(form: ContactFormState): string | null {
    const trimmedName = form.name.trim();
    if (trimmedName.length === 0 || trimmedName.length > CONTACT_LIMITS.nameMax) {
        return `Please enter your name (1–${CONTACT_LIMITS.nameMax} characters).`;
    }

    const email = form.email.trim();
    if (
        email.length === 0 ||
        email.length > CONTACT_LIMITS.emailMax ||
        !/^[^\s@]+@[^\s@]+\.[^\s@]{2,}$/.test(email)
    ) {
        return `Please enter a valid email address (up to ${CONTACT_LIMITS.emailMax} characters).`;
    }

    if (form.subject.length > CONTACT_LIMITS.subjectMax) {
        return `Subject must be ${CONTACT_LIMITS.subjectMax} characters or fewer.`;
    }

    const trimmedMessage = form.message.trim();
    if (trimmedMessage.length === 0 || trimmedMessage.length > CONTACT_LIMITS.messageMax) {
        return `Please enter a message (1–${CONTACT_LIMITS.messageMax} characters).`;
    }

    return null;
}

export function ContactPage() {
    const { data: profile } = useProfile();
    const [formData, setFormData] = useState<ContactFormState>(INITIAL_FORM);
    const [isSubmitting, setIsSubmitting] = useState(false);
    const [submitStatus, setSubmitStatus] = useState<'idle' | 'success' | 'error'>('idle');
    const [errorMessage, setErrorMessage] = useState('');

    const handleChange = (e: React.ChangeEvent<HTMLInputElement | HTMLTextAreaElement>) => {
        const { name, value } = e.target;
        setFormData((prev) => ({ ...prev, [name]: value }));
    };

    const handleSubmit = async (e: React.FormEvent) => {
        e.preventDefault();
        setSubmitStatus('idle');
        setErrorMessage('');

        const validationError = validateContactForm(formData);
        if (validationError) {
            setSubmitStatus('error');
            setErrorMessage(validationError);
            return;
        }

        setIsSubmitting(true);

        const payload: ContactMessage = {
            name: formData.name.trim(),
            email: formData.email.trim(),
            subject: formData.subject,
            message: formData.message.trim(),
            ...(formData.website ? { website: formData.website } : {}),
        };

        try {
            await submitContact(payload);
            setSubmitStatus('success');
            setFormData(INITIAL_FORM);
        } catch (err) {
            setSubmitStatus('error');
            setErrorMessage(
                err instanceof Error ? err.message : 'An error occurred. Please try again.',
            );
        } finally {
            setIsSubmitting(false);
        }
    };

    const email = profile?.email || DEFAULT_PROFILE.email;
    const location = profile?.location || DEFAULT_PROFILE.location;
    const socialLinks =
        profile?.socialLinks && profile.socialLinks.length > 0
            ? profile.socialLinks
            : DEFAULT_PROFILE.socialLinks;

    return (
        <div className='container mx-auto px-4 py-16 md:py-24'>
            <SectionHeader
                title='Get in Touch'
                subtitle="Have a question or want to discuss systems engineering or Rust? I'd love to hear from you."
                level={1}
            />

            <div className='grid lg:grid-cols-2 gap-12 max-w-5xl mx-auto'>
                {/* Contact Info */}
                <div className='space-y-8 opacity-0 animate-fade-in'>
                    <Card className='surface-card'>
                        <CardHeader>
                            <CardTitle className='text-xl'>Contact Information</CardTitle>
                            <CardDescription>
                                Feel free to reach out through any of these channels
                            </CardDescription>
                        </CardHeader>
                        <CardContent className='space-y-4'>
                            <a
                                href={`mailto:${email}`}
                                className='flex items-center gap-4 p-4 rounded-lg bg-muted/40 hover:bg-muted/70 border border-transparent hover:border-primary/30 transition-colors group'
                            >
                                <div className='w-12 h-12 rounded-lg bg-primary/10 flex items-center justify-center shrink-0 group-hover:bg-primary/20 transition-colors'>
                                    <Mail className='w-6 h-6 text-primary' aria-hidden='true' />
                                </div>
                                <div>
                                    <p className='font-medium text-foreground'>Email</p>
                                    <p className='text-sm text-muted-foreground'>{email}</p>
                                </div>
                            </a>

                            <div className='flex items-center gap-4 p-4 rounded-lg bg-muted/40'>
                                <div className='w-12 h-12 rounded-lg bg-primary/10 flex items-center justify-center shrink-0'>
                                    <MapPin className='w-6 h-6 text-primary' aria-hidden='true' />
                                </div>
                                <div>
                                    <p className='font-medium text-foreground'>Location</p>
                                    <p className='text-sm text-muted-foreground'>{location}</p>
                                </div>
                            </div>
                        </CardContent>
                    </Card>

                    <Card className='surface-card'>
                        <CardHeader>
                            <CardTitle className='text-xl'>Connect With Me</CardTitle>
                            <CardDescription>Find me on GitHub and LinkedIn</CardDescription>
                        </CardHeader>
                        <CardContent>
                            <div className='flex gap-3'>
                                {socialLinks.map((social) => (
                                    <a
                                        key={social.name}
                                        href={social.url}
                                        target='_blank'
                                        rel='noopener noreferrer'
                                        className='w-12 h-12 rounded-lg bg-muted/60 hover:bg-primary/15 border border-border hover:border-primary/40 flex items-center justify-center transition-all duration-200 hover:-translate-y-0.5 text-muted-foreground hover:text-primary'
                                        aria-label={social.name}
                                    >
                                        {social.icon === 'github' && (
                                            <GitHubIcon className='w-5 h-5' />
                                        )}
                                        {social.icon === 'linkedin' && (
                                            <LinkedInIcon className='w-5 h-5' />
                                        )}
                                    </a>
                                ))}
                            </div>
                        </CardContent>
                    </Card>
                </div>

                {/* Contact Form */}
                <Card className='surface-card opacity-0 animate-fade-in animation-delay-150'>
                    <CardHeader>
                        <CardTitle className='text-xl'>Send a Message</CardTitle>
                        <CardDescription>
                            Fill out the form below and I'll get back to you as soon as possible
                        </CardDescription>
                    </CardHeader>
                    <CardContent>
                        {submitStatus === 'success' ? (
                            <div className='text-center py-8 space-y-4' role='status'>
                                <div className='w-16 h-16 rounded-full bg-emerald-500/10 flex items-center justify-center mx-auto'>
                                    <CheckCircle2
                                        className='w-8 h-8 text-emerald-400'
                                        aria-hidden='true'
                                    />
                                </div>
                                <div>
                                    <h2 className='font-semibold text-lg'>Message Sent!</h2>
                                    <p className='text-muted-foreground'>
                                        Thank you for reaching out. I'll get back to you soon.
                                    </p>
                                </div>
                                <Button
                                    type='button'
                                    variant='outline'
                                    onClick={() => setSubmitStatus('idle')}
                                >
                                    Send Another Message
                                </Button>
                            </div>
                        ) : (
                            <form onSubmit={handleSubmit} className='space-y-6' noValidate>
                                {/* Honeypot field (hidden from assistive tech & keyboard focus) */}
                                <div className='sr-only' aria-hidden='true'>
                                    <label htmlFor='website'>Website</label>
                                    <input
                                        id='website'
                                        name='website'
                                        type='text'
                                        tabIndex={-1}
                                        autoComplete='off'
                                        maxLength={CONTACT_LIMITS.websiteMax}
                                        value={formData.website}
                                        onChange={handleChange}
                                    />
                                </div>

                                <div className='grid sm:grid-cols-2 gap-4'>
                                    <div className='space-y-2'>
                                        <Label htmlFor='name'>Name *</Label>
                                        <Input
                                            id='name'
                                            name='name'
                                            value={formData.name}
                                            onChange={handleChange}
                                            placeholder='Your name'
                                            maxLength={CONTACT_LIMITS.nameMax}
                                            required
                                        />
                                    </div>
                                    <div className='space-y-2'>
                                        <Label htmlFor='email'>Email *</Label>
                                        <Input
                                            id='email'
                                            name='email'
                                            type='email'
                                            value={formData.email}
                                            onChange={handleChange}
                                            placeholder='your@email.com'
                                            maxLength={CONTACT_LIMITS.emailMax}
                                            required
                                        />
                                    </div>
                                </div>

                                <div className='space-y-2'>
                                    <Label htmlFor='subject'>Subject</Label>
                                    <Input
                                        id='subject'
                                        name='subject'
                                        value={formData.subject}
                                        onChange={handleChange}
                                        placeholder="What's this about?"
                                        maxLength={CONTACT_LIMITS.subjectMax}
                                    />
                                </div>

                                <div className='space-y-2'>
                                    <div className='flex items-center justify-between'>
                                        <Label htmlFor='message'>Message *</Label>
                                        <span className='text-xs font-mono text-muted-foreground'>
                                            {formData.message.length}/{CONTACT_LIMITS.messageMax}
                                        </span>
                                    </div>
                                    <Textarea
                                        id='message'
                                        name='message'
                                        value={formData.message}
                                        onChange={handleChange}
                                        placeholder='Your message...'
                                        rows={5}
                                        maxLength={CONTACT_LIMITS.messageMax}
                                        required
                                    />
                                </div>

                                {submitStatus === 'error' && (
                                    <div
                                        role='alert'
                                        className='p-3 rounded-lg bg-destructive/15 border border-destructive/30 text-red-300 text-sm'
                                    >
                                        {errorMessage}
                                    </div>
                                )}

                                <Button
                                    type='submit'
                                    className='w-full'
                                    variant='gradient'
                                    size='lg'
                                    disabled={isSubmitting}
                                >
                                    {isSubmitting ? (
                                        <>
                                            <Loader2
                                                className='w-4 h-4 mr-2 animate-spin'
                                                aria-hidden='true'
                                            />
                                            Sending...
                                        </>
                                    ) : (
                                        <>
                                            <Send className='w-4 h-4 mr-2' aria-hidden='true' />
                                            Send Message
                                        </>
                                    )}
                                </Button>
                            </form>
                        )}
                    </CardContent>
                </Card>
            </div>
        </div>
    );
}
