import { usePage } from '@inertiajs/react';

import { t, type Locale, type MessageKey } from './i18n';

/** Cookie consent shared with every page. */
export interface CookieConsent {
    /** Whether the application asks for cookie consent. */
    enabled: boolean;
    /** Purposes offered, by key. */
    purposes: string[];
    /** What the visitor decided, per purpose. Nothing until they decide. */
    choices: Record<string, boolean> | null;
}

const copy: Record<string, { label: MessageKey; note: MessageKey }> = {
    'cookies.analytics': { label: 'consentAnalytics', note: 'consentAnalyticsNote' },
    'cookies.marketing': { label: 'consentMarketing', note: 'consentMarketingNote' },
};

const off: CookieConsent = { enabled: false, purposes: [], choices: null };

/** Cookie consent of the current page. */
export function useCookieConsent(): CookieConsent {
    return (usePage().props as unknown as { cookie_consent?: CookieConsent }).cookie_consent ?? off;
}

/** Whether the visitor's current choice allows scripts for `purpose`. */
export function consentGranted(consent: CookieConsent, purpose: string): boolean {
    return consent.choices?.[purpose] === true;
}

/** Name of a purpose. One the interface does not know yet shows its key. */
export function consentPurposeLabel(locale: Locale, purpose: string): string {
    const known = copy[purpose];
    return known ? t(locale, known.label) : purpose;
}

/** What a purpose is used for. */
export function consentPurposeNote(locale: Locale, purpose: string): string {
    const known = copy[purpose];
    return known ? t(locale, known.note) : '';
}

/** Whether a purpose is allowed, as the privacy page shows it. */
export function consentStateLabel(locale: Locale, granted: boolean | null): string {
    if (granted === null) return t(locale, 'privacyConsentUndecided');
    return granted ? t(locale, 'privacyConsentGranted') : t(locale, 'privacyConsentWithdrawn');
}
