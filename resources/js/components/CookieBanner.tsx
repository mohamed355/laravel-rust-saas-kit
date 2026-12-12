import { router } from '@inertiajs/react';
import { useState } from 'react';

import { consentPurposeLabel, consentPurposeNote, useCookieConsent } from '../consent';
import { t, type Locale } from '../i18n';

interface Props {
    locale: Locale;
}

const button = 'rounded-lg border border-zinc-700 px-3 py-1.5 text-sm font-medium text-zinc-100 hover:bg-zinc-800';

/**
 * Asks about optional cookies. A layout renders it, and it shows only while
 * the application asks for consent and the visitor has not decided yet.
 */
export default function CookieBanner({ locale }: Props) {
    const consent = useCookieConsent();
    const [choices, setChoices] = useState<Record<string, boolean>>({});

    if (!consent.enabled || consent.choices !== null) {
        return null;
    }

    // Nothing is ticked by default: consent has to be an explicit choice.
    const decide = (granted: boolean) => Object.fromEntries(consent.purposes.map((purpose) => [purpose, granted]));
    const save = (purposes: Record<string, boolean>) =>
        router.post('/cookie-consent', { purposes }, { preserveScroll: true });

    return (
        <div
            role="dialog"
            aria-label={t(locale, 'cookieBannerTitle')}
            className="fixed inset-x-0 bottom-0 z-50 border-t border-zinc-700 bg-zinc-950 text-zinc-100 shadow-2xl"
        >
            <div className="mx-auto flex max-w-6xl flex-col gap-4 px-6 py-4 md:flex-row md:items-center md:justify-between">
                <div className="min-w-0">
                    <p className="text-sm text-zinc-200">{t(locale, 'cookieBannerText')}</p>

                    <ul className="mt-3 flex flex-col gap-2 sm:flex-row sm:gap-6">
                        {consent.purposes.map((purpose) => (
                            <li key={purpose}>
                                <label className="flex items-start gap-3">
                                    <input
                                        type="checkbox"
                                        checked={choices[purpose] === true}
                                        onChange={(event) =>
                                            setChoices((current) => ({ ...current, [purpose]: event.target.checked }))
                                        }
                                        className="mt-0.5 accent-zinc-300"
                                    />
                                    <span>
                                        <span className="text-sm font-medium text-zinc-100">
                                            {consentPurposeLabel(locale, purpose)}
                                        </span>
                                        <span className="block text-xs text-zinc-400">
                                            {consentPurposeNote(locale, purpose)}
                                        </span>
                                    </span>
                                </label>
                            </li>
                        ))}
                    </ul>
                </div>

                <div className="flex shrink-0 flex-wrap gap-2">
                    <button
                        type="button"
                        className={`${button} bg-white text-zinc-900 hover:bg-zinc-200`}
                        onClick={() => save(decide(true))}
                    >
                        {t(locale, 'cookieBannerAccept')}
                    </button>
                    <button type="button" className={button} onClick={() => save(decide(false))}>
                        {t(locale, 'cookieBannerReject')}
                    </button>
                    <button type="button" className={button} onClick={() => save({ ...decide(false), ...choices })}>
                        {t(locale, 'cookieBannerSave')}
                    </button>
                </div>
            </div>
        </div>
    );
}
