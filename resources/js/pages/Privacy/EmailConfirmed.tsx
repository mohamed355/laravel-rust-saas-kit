import { Link } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { detectLocale, t, type Locale } from '../../i18n';

interface Props {
    /** The new address, or null when the link is invalid or expired. */
    email: string | null;
}

export default function EmailConfirmed({ email }: Props) {
    const [locale, setLocale] = useState<Locale>('en-US');

    useEffect(() => {
        setLocale(detectLocale());
    }, []);

    return (
        <div className="flex min-h-screen items-center justify-center px-6">
            <div className="w-full max-w-md text-center">
                <h1 className="text-2xl font-semibold tracking-tight">
                    {t(locale, email ? 'privacyEmailConfirmed' : 'privacyEmailInvalidLink')}
                </h1>
                {email && <p className="mt-2 text-sm text-zinc-600 dark:text-zinc-400">{email}</p>}
                <Link href="/profile/privacy" className="mt-6 inline-block text-sm underline">
                    {t(locale, 'privacy')}
                </Link>
            </div>
        </div>
    );
}
