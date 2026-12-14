import { Form, Link, router, usePage } from '@inertiajs/react';
import { useEffect, useState, type ReactNode } from 'react';

import CommandPalette from '../components/CommandPalette';
import CookieBanner from '../components/CookieBanner';
import FlashMessage from '../components/FlashMessage';
import { locales, normalizeLocale, saveLocale, t, type Locale, type MessageKey } from '../i18n';

interface SharedProps {
    auth?: {
        name: string;
        is_platform_admin: boolean;
        deletion_requested_at?: string | null;
    } | null;
    active_tenant?: {
        id: number;
        name: string;
        role: string;
    } | null;
    locale?: string | null;
}

const nav: { href: string; labelKey: MessageKey; adminOnly?: boolean; exact?: boolean }[] = [
    { href: '/dashboard', labelKey: 'dashboard' },
    { href: '/projects', labelKey: 'projects' },
    { href: '/organizations', labelKey: 'organizations' },
    { href: '/billing', labelKey: 'billingUsage' },
    { href: '/files', labelKey: 'files' },
    { href: '/workflows', labelKey: 'workflows' },
    { href: '/notifications', labelKey: 'notifications' },
    { href: '/settings/api-keys', labelKey: 'apiKeys' },
    { href: '/settings/webhooks', labelKey: 'webhooks' },
    { href: '/ai', labelKey: 'aiPlayground' },
    { href: '/profile/privacy', labelKey: 'privacy' },
    { href: '/profile', labelKey: 'profile', exact: true },
    { href: '/admin', labelKey: 'platformAdmin', adminOnly: true },
];

export default function AppLayout({ children }: { children: ReactNode }) {
    const page = usePage();
    const { url } = page;
    const { auth, active_tenant, locale: sharedLocale } = page.props as unknown as SharedProps;
    const [locale, setLocale] = useState<Locale>(() => normalizeLocale(sharedLocale) ?? 'en-US');

    useEffect(() => {
        const next = normalizeLocale(sharedLocale);
        if (next) {
            setLocale(next);
            saveLocale(next);
        }
    }, [sharedLocale]);

    const changeLocale = (next: Locale) => {
        setLocale(next);
        saveLocale(next);
        router.post('/profile/locale', { locale: next }, { preserveScroll: true });
    };

    // A pending deletion request limits the account to the privacy page, so the
    // other destinations are hidden instead of bouncing back with a redirect.
    const deletionPending = Boolean(auth?.deletion_requested_at);
    const home = deletionPending ? '/profile/privacy' : '/dashboard';
    const visibleNav = deletionPending ? [] : nav.filter((item) => !item.adminOnly || auth?.is_platform_admin);
    const isActive = (href: string, exact?: boolean) =>
        exact ? url === href || url.startsWith(`${href}?`) : url.startsWith(href);

    const openPalette = () => {
        window.dispatchEvent(new CustomEvent('open-command-palette'));
    };

    return (
        <div className="flex min-h-screen bg-zinc-950 text-zinc-100">
            <aside className="hidden w-60 shrink-0 border-r border-zinc-800 px-4 py-6 md:flex md:flex-col">
                <div className="flex items-center justify-between px-2">
                    <Link href={home} className="font-semibold tracking-tight text-white">
                        SaaS Kit
                    </Link>
                    {!deletionPending && (
                        <button
                            type="button"
                            onClick={openPalette}
                            aria-label="Open quick search"
                            className="rounded-md border border-zinc-800 bg-zinc-900 px-2 py-0.5 text-xs text-zinc-400 transition hover:border-zinc-700 hover:text-zinc-100"
                        >
                            ⌘K
                        </button>
                    )}
                </div>

                {active_tenant && !deletionPending && (
                    <Link
                        href="/organizations"
                        className="mt-4 block rounded-lg border border-zinc-800 bg-zinc-900/70 px-3 py-2 transition hover:border-zinc-700"
                    >
                        <p className="truncate text-xs font-medium text-zinc-100">{active_tenant.name}</p>
                        <p className="text-[11px] capitalize text-zinc-400">{active_tenant.role}</p>
                    </Link>
                )}

                {visibleNav.length > 0 && (
                    <nav aria-label="App" className="mt-5 flex-1 space-y-1">
                        {visibleNav.map((item) => {
                            const active = isActive(item.href, item.exact);
                            return (
                                <Link
                                    key={item.href}
                                    href={item.href}
                                    aria-current={active ? 'page' : undefined}
                                    className={`block rounded-md px-2.5 py-1.5 text-sm transition ${
                                        active
                                            ? 'bg-zinc-800 font-medium text-white'
                                            : 'text-zinc-400 hover:bg-zinc-900 hover:text-zinc-100'
                                    }`}
                                >
                                    {t(locale, item.labelKey)}
                                </Link>
                            );
                        })}
                    </nav>
                )}

                <div className="mt-6 space-y-3 border-t border-zinc-800 px-2 pt-4">
                    <select
                        aria-label={t(locale, 'language')}
                        value={locale}
                        onChange={(e) => changeLocale(e.target.value as Locale)}
                        className="w-full rounded-md border border-zinc-800 bg-zinc-900 px-2 py-1.5 text-xs text-zinc-200"
                    >
                        {locales.map((l) => (
                            <option key={l.id} value={l.id} className="bg-zinc-900 text-zinc-100">
                                {l.label}
                            </option>
                        ))}
                    </select>
                    <Form method="post" action="/logout">
                        <button className="text-sm text-zinc-400 transition hover:text-white hover:underline">
                            {t(locale, 'logOut')}
                        </button>
                    </Form>
                </div>
            </aside>

            <div className="min-w-0 flex-1">
                <header className="border-b border-zinc-800 px-4 py-3 md:hidden">
                    <div className="mb-2 flex items-center justify-between">
                        <Link href={home} className="font-semibold tracking-tight text-white">
                            SaaS Kit
                        </Link>
                        <div className="flex items-center gap-2">
                            {active_tenant && !deletionPending && (
                                <Link
                                    href="/organizations"
                                    className="max-w-36 truncate rounded-full border border-zinc-800 bg-zinc-900 px-2.5 py-0.5 text-xs text-zinc-300"
                                >
                                    {active_tenant.name}
                                </Link>
                            )}
                            <select
                                aria-label={t(locale, 'language')}
                                value={locale}
                                onChange={(e) => changeLocale(e.target.value as Locale)}
                                className="rounded-md border border-zinc-800 bg-zinc-900 px-2 py-0.5 text-xs text-zinc-200"
                            >
                                {locales.map((l) => (
                                    <option key={l.id} value={l.id} className="bg-zinc-900 text-zinc-100">
                                        {l.label}
                                    </option>
                                ))}
                            </select>
                            {!deletionPending && (
                                <button
                                    type="button"
                                    onClick={openPalette}
                                    className="rounded-md border border-zinc-800 bg-zinc-900 px-2 py-0.5 text-xs text-zinc-300"
                                >
                                    {t(locale, 'search')}
                                </button>
                            )}
                        </div>
                    </div>
                    {visibleNav.length > 0 && (
                        <nav aria-label="App" className="flex flex-wrap gap-1.5">
                            {visibleNav.map((item) => {
                                const active = isActive(item.href, item.exact);
                                return (
                                    <Link
                                        key={item.href}
                                        href={item.href}
                                        aria-current={active ? 'page' : undefined}
                                        className={`rounded-full border px-3 py-1 text-xs transition ${
                                            active
                                                ? 'border-zinc-600 bg-zinc-800 font-medium text-white'
                                                : 'border-zinc-800 text-zinc-400 hover:text-zinc-100'
                                        }`}
                                    >
                                        {t(locale, item.labelKey)}
                                    </Link>
                                );
                            })}
                        </nav>
                    )}
                </header>
                {deletionPending && (
                    <p role="alert" className="border-b border-amber-700 bg-amber-950 px-4 py-2 text-sm text-amber-100">
                        {t(locale, 'privacyDeletionBanner')}{' '}
                        {url !== '/profile/privacy' && (
                            <Link href="/profile/privacy" className="underline">
                                {t(locale, 'privacy')}
                            </Link>
                        )}
                    </p>
                )}
                <FlashMessage />
                {children}
            </div>
            {!deletionPending && <CommandPalette />}
            <CookieBanner locale={locale} />
        </div>
    );
}
