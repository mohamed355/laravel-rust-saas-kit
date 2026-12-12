import { Form, Link } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { detectLocale, locales, saveLocale, t, type Locale } from '../../i18n';

export default function Register() {
    const [locale, setLocale] = useState<Locale>('en-US');

    useEffect(() => {
        setLocale(detectLocale());
    }, []);

    const changeLocale = (next: Locale) => {
        setLocale(next);
        saveLocale(next);
    };

    return (
        <div className="flex min-h-screen items-center justify-center px-6">
            <div className="w-full max-w-sm">
                <div className="mb-6 flex justify-end">
                    <select
                        aria-label={t(locale, 'language')}
                        value={locale}
                        onChange={(e) => changeLocale(e.target.value as Locale)}
                        className="rounded-md border border-zinc-300 bg-transparent px-2 py-1 text-xs dark:border-zinc-700 dark:bg-zinc-900 dark:text-zinc-100"
                    >
                        {locales.map((l) => (
                            <option key={l.id} value={l.id} className="dark:bg-zinc-900 dark:text-zinc-100">
                                {l.label}
                            </option>
                        ))}
                    </select>
                </div>
                <h1 className="text-2xl font-semibold tracking-tight">{t(locale, 'createAccount')}</h1>
                <p className="mt-1 text-sm text-zinc-500">
                    {t(locale, 'alreadyRegistered')}{' '}
                    <Link href="/login" className="underline">
                        {t(locale, 'logIn')}
                    </Link>
                </p>
                <Form method="post" action="/register" className="mt-6 space-y-4">
                    {({ errors, processing }) => (
                        <>
                            <div>
                                <label htmlFor="name" className="text-sm font-medium">
                                    {t(locale, 'name')}
                                </label>
                                <input
                                    id="name"
                                    name="name"
                                    required
                                    autoComplete="name"
                                    className="mt-1 w-full rounded-lg border border-zinc-200 px-3 py-2 text-sm dark:border-zinc-800"
                                />
                                {errors.name && <p className="mt-1 text-xs text-red-600">{errors.name}</p>}
                            </div>
                            <div>
                                <label htmlFor="email" className="text-sm font-medium">
                                    {t(locale, 'email')}
                                </label>
                                <input
                                    id="email"
                                    name="email"
                                    type="email"
                                    required
                                    autoComplete="email"
                                    className="mt-1 w-full rounded-lg border border-zinc-200 px-3 py-2 text-sm dark:border-zinc-800"
                                />
                                {errors.email && <p className="mt-1 text-xs text-red-600">{errors.email}</p>}
                            </div>
                            <div>
                                <label htmlFor="password" className="text-sm font-medium">
                                    {t(locale, 'password')}
                                </label>
                                <input
                                    id="password"
                                    name="password"
                                    type="password"
                                    required
                                    autoComplete="new-password"
                                    className="mt-1 w-full rounded-lg border border-zinc-200 px-3 py-2 text-sm dark:border-zinc-800"
                                />
                                {errors.password && <p className="mt-1 text-xs text-red-600">{errors.password}</p>}
                            </div>
                            <div>
                                <label htmlFor="password_confirmation" className="text-sm font-medium">
                                    {t(locale, 'confirmPassword')}
                                </label>
                                <input
                                    id="password_confirmation"
                                    name="password_confirmation"
                                    type="password"
                                    required
                                    autoComplete="new-password"
                                    className="mt-1 w-full rounded-lg border border-zinc-200 px-3 py-2 text-sm dark:border-zinc-800"
                                />
                            </div>
                            <div>
                                <label htmlFor="terms" className="text-sm">
                                    <input id="terms" name="terms" type="checkbox" required className="mr-2" />
                                    {t(locale, 'acceptLegalPrefix')}{' '}
                                    <Link href="/legal/terms" target="_blank" className="underline">
                                        {t(locale, 'legalTerms')}
                                    </Link>{' '}
                                    {t(locale, 'acceptLegalJoin')}{' '}
                                    <Link href="/legal/privacy" target="_blank" className="underline">
                                        {t(locale, 'legalPrivacy')}
                                    </Link>
                                    .
                                </label>
                                {errors.terms && <p className="mt-1 text-xs text-red-600">{errors.terms}</p>}
                            </div>
                            <button
                                disabled={processing}
                                className="w-full rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50 dark:bg-white dark:text-zinc-900"
                            >
                                {t(locale, 'registerSubmit')}
                            </button>
                        </>
                    )}
                </Form>
            </div>
        </div>
    );
}
