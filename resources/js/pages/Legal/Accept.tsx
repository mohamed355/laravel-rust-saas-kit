import { Form, Link } from '@inertiajs/react';

import { t, type Locale } from '../../i18n';

interface Props {
    documents: string[];
    locale?: Locale;
}

export default function Accept({ documents, locale = 'en-US' }: Props) {
    if (documents.length === 0) {
        return (
            <div className="flex min-h-screen items-center justify-center px-6">
                <div className="w-full max-w-md text-center">
                    <p className="text-sm text-zinc-600 dark:text-zinc-400">{t(locale, 'legalNothingPending')}</p>
                    <Link href="/dashboard" className="mt-4 inline-block text-sm underline">
                        {t(locale, 'legalContinue')}
                    </Link>
                </div>
            </div>
        );
    }

    return (
        <div className="flex min-h-screen items-center justify-center px-6">
            <div className="w-full max-w-md">
                <h1 className="text-2xl font-semibold tracking-tight">{t(locale, 'legalUpdateTitle')}</h1>
                <p className="mt-2 text-sm text-zinc-600 dark:text-zinc-400">{t(locale, 'legalUpdateNote')}</p>

                <ul className="mt-6 space-y-2">
                    {documents.map((document) => (
                        <li key={document} className="text-sm">
                            <Link href={`/legal/${document}`} target="_blank" className="underline">
                                {t(locale, document === 'terms' ? 'legalTerms' : 'legalPrivacy')}
                            </Link>
                        </li>
                    ))}
                </ul>

                <Form method="post" action="/legal/accept" className="mt-6">
                    {({ processing }) => (
                        <button
                            disabled={processing}
                            className="w-full rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50 dark:bg-white dark:text-zinc-900"
                        >
                            {t(locale, 'acceptAndContinue')}
                        </button>
                    )}
                </Form>
            </div>
        </div>
    );
}
