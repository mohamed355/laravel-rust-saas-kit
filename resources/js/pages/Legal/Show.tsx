import { useEffect, useState } from 'react';

import { detectLocale, t, type Locale } from '../../i18n';
import { legalText, type LegalDocumentKey } from '../../legal';

interface Props {
    document: LegalDocumentKey;
    version: string;
    dpo_email?: string | null;
}

export default function Show({ document, version, dpo_email }: Props) {
    const [locale, setLocale] = useState<Locale>('en-US');

    useEffect(() => {
        setLocale(detectLocale());
    }, []);

    const text = legalText(locale, document);

    return (
        <div className="mx-auto max-w-2xl px-6 py-12">
            <p
                className="rounded-lg border border-amber-300 bg-amber-50 px-4 py-3 text-xs text-amber-900 dark:border-amber-700 dark:bg-amber-950 dark:text-amber-200"
                role="note"
            >
                {t(locale, 'legalTemplateNotice')}
            </p>

            <h1 className="mt-8 text-3xl font-semibold tracking-tight">{text.title}</h1>
            <p className="mt-1 text-sm text-zinc-500 dark:text-zinc-400">
                {t(locale, 'legalLastUpdated')}: {version}
            </p>

            {text.sections.map((section) => (
                <section key={section.heading} className="mt-8">
                    <h2 className="text-lg font-semibold">{section.heading}</h2>
                    {section.paragraphs.map((paragraph) => (
                        <p key={paragraph} className="mt-2 text-sm leading-6 text-zinc-600 dark:text-zinc-400">
                            {paragraph}
                        </p>
                    ))}
                </section>
            ))}

            {document === 'privacy' && (
                <section className="mt-8">
                    <h2 className="text-lg font-semibold">{t(locale, 'legalDataProtectionContact')}</h2>
                    <p className="mt-2 text-sm leading-6 text-zinc-600 dark:text-zinc-400">{dpo_email || '—'}</p>
                </section>
            )}
        </div>
    );
}
