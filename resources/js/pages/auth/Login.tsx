import { Form, Link, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { detectLocale, locales, saveLocale, t, type Locale } from '../../i18n';

export default function Login() {
    const [locale, setLocale] = useState<Locale>('en-US');
    const { status } = usePage().props as unknown as { status?: string };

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
                <h1 className="text-2xl font-semibold tracking-tight">{t(locale, 'logIn')}</h1>
                <p className="mt-1 text-sm text-zinc-500">
                    {t(locale, 'newHere')}{' '}
                    <Link href="/register" className="underline">
                        {t(locale, 'createAccount')}
                    </Link>
                </p>
                {status && (
                    <p
                        role="status"
                        className="mt-4 rounded-lg border border-amber-300 bg-amber-50 px-4 py-3 text-sm text-amber-900 dark:border-amber-700 dark:bg-amber-950 dark:text-amber-200"
                    >
                        {status}
                    </p>
                )}
                <Form method="post" action="/login" className="mt-6 space-y-4">
                    {({ errors, processing }) => (
                        <>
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
                                    autoComplete="current-password"
                                    className="mt-1 w-full rounded-lg border border-zinc-200 px-3 py-2 text-sm dark:border-zinc-800"
                                />
                            </div>
                            <label className="flex items-center gap-2 text-sm text-zinc-500">
                                <input name="remember" type="checkbox" value="true" /> {t(locale, 'rememberMe')}
                            </label>
                            <button
                                disabled={processing}
                                className="w-full rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50 dark:bg-white dark:text-zinc-900"
                            >
                                {t(locale, 'logIn')}
                            </button>
                        </>
                    )}
                </Form>
            </div>
        </div>
    );
}
