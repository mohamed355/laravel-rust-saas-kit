import { Form, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import AppLayout from '../../layouts/AppLayout';
import { consentPurposeLabel, consentPurposeNote, consentStateLabel } from '../../consent';
import { formatDate, t, type Locale } from '../../i18n';

interface Export {
    id: number;
    ready: boolean;
    expires_at: string;
}

interface Consent {
    purpose: string;
    granted: boolean | null;
}

interface Props {
    email: string;
    pending_email: string | null;
    deletion_requested_at: string | null;
    deletion_overdue: boolean;
    grace_days: number;
    blockers: string[];
    consents: Consent[];
    export: Export | null;
    locale?: Locale;
}

const DAY_MS = 86_400_000;

export default function Index({
    email,
    pending_email,
    deletion_requested_at,
    deletion_overdue,
    grace_days,
    blockers,
    consents,
    export: dataExport,
    locale = 'en-US',
}: Props) {
    const { status } = usePage().props as unknown as { status?: string };
    const [timeZone, setTimeZone] = useState('UTC');

    useEffect(() => {
        setTimeZone(Intl.DateTimeFormat().resolvedOptions().timeZone);
    }, []);

    const deadline = deletion_requested_at
        ? new Date(new Date(deletion_requested_at).getTime() + grace_days * DAY_MS)
        : null;
    const input = 'mt-1 w-full rounded-lg border border-zinc-800 bg-zinc-900 px-3 py-2 text-sm text-zinc-100';

    return (
        <AppLayout>
            <div className="mx-auto max-w-xl px-6 py-10">
                <h1 className="text-2xl font-semibold tracking-tight text-white">{t(locale, 'privacy')}</h1>
                <p className="text-sm text-zinc-400">{t(locale, 'privacyNote')}</p>

                {status && (
                    <p
                        role="status"
                        className="mt-6 rounded-lg border border-zinc-800 bg-zinc-900 px-4 py-3 text-sm text-zinc-200"
                    >
                        {status}
                    </p>
                )}

                {deadline && (
                    <section role="alert" className="mt-8 rounded-lg border border-amber-700 bg-amber-950/50 px-4 py-4">
                        <p className="text-sm font-medium text-amber-100">
                            {t(locale, 'privacyDeletionPending')} {formatDate(locale, deadline.toISOString(), timeZone)}
                            .
                        </p>
                        <p className="mt-1 text-sm text-amber-200/80">{t(locale, 'privacyRestrictedNote')}</p>
                        {deletion_overdue && (
                            <p className="mt-2 text-sm text-red-400">{t(locale, 'privacyDeletionOverdue')}</p>
                        )}
                        <Form method="delete" action="/profile/privacy/account" className="mt-4">
                            {({ processing }) => (
                                <button
                                    disabled={processing}
                                    className="rounded-lg border border-amber-700 px-4 py-2 text-sm font-medium text-amber-100 hover:bg-amber-900 disabled:opacity-50"
                                >
                                    {t(locale, 'privacyDeletionWithdraw')}
                                </button>
                            )}
                        </Form>
                    </section>
                )}

                <section className="mt-10">
                    <h2 className="font-medium text-white">{t(locale, 'privacyExport')}</h2>
                    <p className="mt-1 text-sm text-zinc-400">{t(locale, 'privacyExportNote')}</p>

                    {dataExport?.ready && (
                        <>
                            <p className="mt-4 text-sm text-zinc-200">{t(locale, 'privacyExportReady')}</p>
                            <div className="mt-3 flex flex-wrap items-center gap-3 text-sm">
                                <a
                                    href={`/profile/privacy/exports/${dataExport.id}`}
                                    className="rounded-lg bg-white px-4 py-2 font-medium text-zinc-900 hover:bg-zinc-200"
                                >
                                    {t(locale, 'privacyExportDownload')}
                                </a>
                                <span className="text-zinc-400">
                                    {t(locale, 'privacyExportExpires')}{' '}
                                    {formatDate(locale, dataExport.expires_at, timeZone)}
                                </span>
                                <Form method="delete" action={`/profile/privacy/exports/${dataExport.id}`}>
                                    {({ processing }) => (
                                        <button
                                            disabled={processing}
                                            className="text-zinc-400 hover:text-white hover:underline disabled:opacity-50"
                                        >
                                            {t(locale, 'privacyExportDelete')}
                                        </button>
                                    )}
                                </Form>
                            </div>
                        </>
                    )}

                    {dataExport && !dataExport.ready && (
                        <p className="mt-4 text-sm text-zinc-300">{t(locale, 'privacyExportPreparing')}</p>
                    )}

                    {!dataExport && (
                        <Form method="post" action="/profile/privacy/exports" className="mt-4">
                            {({ errors, processing }) => (
                                <>
                                    <button
                                        disabled={processing}
                                        className="rounded-lg border border-zinc-700 px-4 py-2 text-sm font-medium text-zinc-100 hover:bg-zinc-900 disabled:opacity-50"
                                    >
                                        {t(locale, 'privacyExportRequest')}
                                    </button>
                                    {errors.export && <p className="mt-2 text-xs text-red-400">{errors.export}</p>}
                                </>
                            )}
                        </Form>
                    )}
                </section>

                {!deadline && (
                    <section className="mt-10">
                        <h2 className="font-medium text-white">{t(locale, 'privacyChangeEmail')}</h2>
                        <p className="mt-1 text-sm text-zinc-400">{t(locale, 'privacyChangeEmailNote')}</p>

                        {pending_email && (
                            <p className="mt-3 text-sm text-zinc-300">
                                {t(locale, 'privacyEmailPending')}{' '}
                                <strong className="font-medium text-white">{pending_email}</strong>.
                            </p>
                        )}

                        <Form method="post" action="/profile/privacy/email" className="mt-4 space-y-4" resetOnSuccess>
                            {({ errors, processing }) => (
                                <>
                                    <p className="text-sm text-zinc-400">
                                        {t(locale, 'email')}: {email}
                                    </p>
                                    <div>
                                        <label htmlFor="privacy-email" className="text-sm font-medium text-zinc-200">
                                            {t(locale, 'privacyNewEmail')}
                                        </label>
                                        <input
                                            id="privacy-email"
                                            name="email"
                                            type="email"
                                            required
                                            autoComplete="email"
                                            className={input}
                                        />
                                        {errors.email && <p className="mt-1 text-xs text-red-400">{errors.email}</p>}
                                    </div>
                                    <div>
                                        <label
                                            htmlFor="privacy-current-password"
                                            className="text-sm font-medium text-zinc-200"
                                        >
                                            {t(locale, 'currentPassword')}
                                        </label>
                                        <input
                                            id="privacy-current-password"
                                            name="current_password"
                                            type="password"
                                            required
                                            autoComplete="current-password"
                                            className={input}
                                        />
                                        {errors.current_password && (
                                            <p className="mt-1 text-xs text-red-400">{errors.current_password}</p>
                                        )}
                                    </div>
                                    <button
                                        disabled={processing}
                                        className="rounded-lg bg-white px-4 py-2 text-sm font-medium text-zinc-900 hover:bg-zinc-200 disabled:opacity-50"
                                    >
                                        {t(locale, 'privacySendConfirmation')}
                                    </button>
                                </>
                            )}
                        </Form>
                    </section>
                )}

                {consents.length > 0 && (
                    <section className="mt-10 border-t border-zinc-800 pt-8">
                        <h2 className="font-medium text-white">{t(locale, 'privacyConsents')}</h2>
                        <p className="mt-1 text-sm text-zinc-400">{t(locale, 'privacyConsentsNote')}</p>

                        <ul className="mt-4 space-y-3">
                            {consents.map((consent) => {
                                const action = `/profile/privacy/consents/${consent.purpose}`;
                                return (
                                    <li
                                        key={consent.purpose}
                                        className="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-zinc-800 bg-zinc-900 px-4 py-3"
                                    >
                                        <div>
                                            <p className="text-sm font-medium text-zinc-100">
                                                {consentPurposeLabel(locale, consent.purpose)}
                                            </p>
                                            <p className="text-xs text-zinc-400">
                                                {consentPurposeNote(locale, consent.purpose)} ·{' '}
                                                {consentStateLabel(locale, consent.granted)}
                                            </p>
                                        </div>
                                        {/* Granting and withdrawing take the same single step. */}
                                        {consent.granted ? (
                                            <Form method="delete" action={action}>
                                                {({ processing }) => (
                                                    <button
                                                        disabled={processing}
                                                        className="rounded-lg border border-zinc-700 px-3 py-1.5 text-sm font-medium text-zinc-100 hover:bg-zinc-800 disabled:opacity-50"
                                                    >
                                                        {t(locale, 'privacyConsentWithdraw')}
                                                    </button>
                                                )}
                                            </Form>
                                        ) : (
                                            <Form method="put" action={action}>
                                                {({ processing }) => (
                                                    <button
                                                        disabled={processing}
                                                        className="rounded-lg bg-white px-3 py-1.5 text-sm font-medium text-zinc-900 hover:bg-zinc-200 disabled:opacity-50"
                                                    >
                                                        {t(locale, 'privacyConsentAllow')}
                                                    </button>
                                                )}
                                            </Form>
                                        )}
                                    </li>
                                );
                            })}
                        </ul>
                    </section>
                )}

                {!deadline && (
                    <section className="mt-10 border-t border-zinc-800 pt-8">
                        <h2 className="font-medium text-red-400">{t(locale, 'privacyDeleteAccount')}</h2>
                        <p className="mt-1 text-sm text-zinc-400">
                            {t(locale, 'privacyDeleteNote').replace('{grace}', String(grace_days))}
                        </p>

                        {blockers.length > 0 && (
                            <div
                                role="note"
                                className="mt-3 rounded-lg border border-amber-700 bg-amber-950/50 px-4 py-3 text-sm text-amber-100"
                            >
                                <p>{t(locale, 'privacyBlockers')}</p>
                                <ul className="mt-1 list-inside list-disc">
                                    {blockers.map((name) => (
                                        <li key={name}>{name}</li>
                                    ))}
                                </ul>
                            </div>
                        )}

                        <Form method="post" action="/profile/privacy/account" className="mt-4 space-y-4">
                            {({ errors, processing }) => (
                                <>
                                    <div>
                                        <label
                                            htmlFor="deletion-current-password"
                                            className="text-sm font-medium text-zinc-200"
                                        >
                                            {t(locale, 'currentPassword')}
                                        </label>
                                        <input
                                            id="deletion-current-password"
                                            name="current_password"
                                            type="password"
                                            required
                                            autoComplete="current-password"
                                            className={input}
                                        />
                                        {errors.current_password && (
                                            <p className="mt-1 text-xs text-red-400">{errors.current_password}</p>
                                        )}
                                    </div>
                                    <div>
                                        <label
                                            htmlFor="deletion-confirmation"
                                            className="text-sm font-medium text-zinc-200"
                                        >
                                            {t(locale, 'privacyTypeDelete')}
                                        </label>
                                        <p id="deletion-confirmation-hint" className="text-xs text-zinc-500">
                                            {t(locale, 'privacyDeleteHint')}
                                        </p>
                                        <input
                                            id="deletion-confirmation"
                                            name="confirmation"
                                            required
                                            aria-describedby="deletion-confirmation-hint"
                                            autoComplete="off"
                                            className={input}
                                        />
                                        {errors.confirmation && (
                                            <p className="mt-1 text-xs text-red-400">{errors.confirmation}</p>
                                        )}
                                    </div>
                                    <button
                                        disabled={processing}
                                        className="rounded-lg bg-red-600 px-4 py-2 text-sm font-medium text-white hover:bg-red-500 disabled:opacity-50"
                                    >
                                        {t(locale, 'privacyDeleteSubmit')}
                                    </button>
                                </>
                            )}
                        </Form>
                    </section>
                )}
            </div>
        </AppLayout>
    );
}
