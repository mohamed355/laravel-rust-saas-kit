import { Form, Link, router } from '@inertiajs/react';
import AppLayout from '../layouts/AppLayout';

import { locales, saveLocale, t, type Locale } from '../i18n';

interface Props {
    name: string;
    email: string;
    locale?: Locale;
}

export default function Profile({ name, email, locale = 'en-US' }: Props) {
    const changeLocale = (next: Locale) => {
        saveLocale(next);
        router.post('/profile/locale', { locale: next }, { preserveScroll: true });
    };

    return (
        <AppLayout>
            <div className="mx-auto max-w-xl px-6 py-10">
                <h1 className="text-2xl font-semibold tracking-tight text-white">{t(locale, 'profile')}</h1>
                <p className="text-sm text-zinc-400">{t(locale, 'profileNote')}</p>

                <div className="mt-8">
                    <label htmlFor="profile-locale" className="text-sm font-medium text-zinc-200">
                        {t(locale, 'languagePreference')}
                    </label>
                    <select
                        id="profile-locale"
                        value={locale}
                        onChange={(e) => changeLocale(e.target.value as Locale)}
                        className="mt-1 w-full rounded-lg border border-zinc-800 bg-zinc-900 px-3 py-2 text-sm text-zinc-100"
                    >
                        {locales.map((l) => (
                            <option key={l.id} value={l.id} className="bg-zinc-900 text-zinc-100">
                                {l.label}
                            </option>
                        ))}
                    </select>
                </div>

                <Form method="post" action="/profile" className="mt-8 space-y-4">
                    {({ errors, processing }) => (
                        <>
                            <div>
                                <label htmlFor="name" className="text-sm font-medium text-zinc-200">
                                    {t(locale, 'name')}
                                </label>
                                <input
                                    id="name"
                                    name="name"
                                    defaultValue={name}
                                    required
                                    className="mt-1 w-full rounded-lg border border-zinc-800 bg-zinc-900 px-3 py-2 text-sm text-zinc-100"
                                />
                                {errors.name && <p className="mt-1 text-xs text-red-400">{errors.name}</p>}
                            </div>
                            <div>
                                <label htmlFor="email" className="text-sm font-medium text-zinc-200">
                                    {t(locale, 'email')}
                                </label>
                                <input
                                    id="email"
                                    value={email}
                                    disabled
                                    className="mt-1 w-full rounded-lg border border-zinc-800 bg-zinc-900/60 px-3 py-2 text-sm text-zinc-400"
                                />
                            </div>
                            <button
                                disabled={processing}
                                className="rounded-lg bg-white px-4 py-2 text-sm font-medium text-zinc-900 hover:bg-zinc-200 disabled:opacity-50"
                            >
                                {t(locale, 'saveProfile')}
                            </button>
                        </>
                    )}
                </Form>

                <h2 className="mt-12 font-medium text-white">{t(locale, 'changePassword')}</h2>
                <Form method="post" action="/profile/password" className="mt-4 space-y-4">
                    {({ errors, processing }) => (
                        <>
                            <div>
                                <label htmlFor="current_password" className="text-sm font-medium text-zinc-200">
                                    {t(locale, 'currentPassword')}
                                </label>
                                <input
                                    id="current_password"
                                    name="current_password"
                                    type="password"
                                    required
                                    autoComplete="current-password"
                                    className="mt-1 w-full rounded-lg border border-zinc-800 bg-zinc-900 px-3 py-2 text-sm text-zinc-100"
                                />
                                {errors.current_password && (
                                    <p className="mt-1 text-xs text-red-400">{errors.current_password}</p>
                                )}
                            </div>
                            <div>
                                <label htmlFor="password" className="text-sm font-medium text-zinc-200">
                                    {t(locale, 'newPassword')}
                                </label>
                                <input
                                    id="password"
                                    name="password"
                                    type="password"
                                    required
                                    autoComplete="new-password"
                                    className="mt-1 w-full rounded-lg border border-zinc-800 bg-zinc-900 px-3 py-2 text-sm text-zinc-100"
                                />
                                {errors.password && <p className="mt-1 text-xs text-red-400">{errors.password}</p>}
                            </div>
                            <div>
                                <label htmlFor="password_confirmation" className="text-sm font-medium text-zinc-200">
                                    {t(locale, 'confirmNewPassword')}
                                </label>
                                <input
                                    id="password_confirmation"
                                    name="password_confirmation"
                                    type="password"
                                    required
                                    autoComplete="new-password"
                                    className="mt-1 w-full rounded-lg border border-zinc-800 bg-zinc-900 px-3 py-2 text-sm text-zinc-100"
                                />
                            </div>
                            <button
                                disabled={processing}
                                className="rounded-lg bg-white px-4 py-2 text-sm font-medium text-zinc-900 hover:bg-zinc-200 disabled:opacity-50"
                            >
                                {t(locale, 'updatePassword')}
                            </button>
                        </>
                    )}
                </Form>

                <h2 className="mt-12 font-medium text-white">{t(locale, 'privacy')}</h2>
                <p className="mt-3 text-sm">
                    <Link href="/profile/privacy" className="text-zinc-300 underline">
                        {t(locale, 'privacyNote')}
                    </Link>
                </p>

                <h2 className="mt-12 font-medium text-white">{t(locale, 'legalDocuments')}</h2>
                <ul className="mt-3 space-y-1 text-sm">
                    <li>
                        <Link href="/legal/terms" className="text-zinc-300 underline">
                            {t(locale, 'legalTerms')}
                        </Link>
                    </li>
                    <li>
                        <Link href="/legal/privacy" className="text-zinc-300 underline">
                            {t(locale, 'legalPrivacy')}
                        </Link>
                    </li>
                </ul>
            </div>
        </AppLayout>
    );
}
