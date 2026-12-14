import { Form, Link } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import CookieBanner from '../components/CookieBanner';
import { useCookieConsent } from '../consent';
import { detectLocale, locales, saveLocale, t, welcomeCopy, type Locale } from '../i18n';

interface Props {
    laravelVersion: string;
    capability_total: number;
    capability_available: number;
    repo_url: string;
    demo_url: string;
}

const CODE_SAMPLE = `// Steps persist; the sleep survives restarts.
#[workflow]
impl OnboardUser {
    async fn handle(self, run: &Run) -> Result<()> {
        run.step("provision initial organization", …).await?;
        run.sleep(3.days()).await?;
        let projects = run.step("count projects", …).await?;
        if projects == 0 {
            run.step("flag getting-started tips", …).await?;
        }
        Ok(())
    }
}`;

export default function Welcome({ laravelVersion, capability_total, capability_available, repo_url, demo_url }: Props) {
    const [locale, setLocale] = useState<Locale>('en-US');
    const consent = useCookieConsent();

    useEffect(() => {
        const detected = detectLocale();
        setLocale(detected);
        document.documentElement.lang = detected;
    }, []);

    const changeLocale = (next: Locale) => {
        setLocale(next);
        saveLocale(next);
    };

    const copy = welcomeCopy(locale);
    const sourceHref = repo_url || 'https://github.com/mzet97/laravel-rust-saas-kit';

    return (
        <div className="min-h-screen bg-[#0F172A] font-sans text-slate-50 antialiased">
            <header className="mx-auto flex max-w-6xl items-center justify-between px-6 py-5">
                <span className="font-semibold tracking-tight">Laravel Rust SaaS Kit</span>
                <nav className="flex items-center gap-5 text-sm text-slate-400" aria-label="Main">
                    <a href="/features" className="hover:text-white">
                        {copy.navFeatures}
                    </a>
                    <a href="/docs" className="hover:text-white">
                        {copy.navDocs}
                    </a>
                    <a href={demo_url} className="hover:text-white">
                        {copy.navDemo}
                    </a>
                    <label className="sr-only" htmlFor="locale">
                        {copy.languageLabel}
                    </label>
                    <select
                        id="locale"
                        value={locale}
                        onChange={(e) => changeLocale(e.target.value as Locale)}
                        className="rounded-md border border-slate-700 bg-[#1B2336] px-2 py-1 text-xs text-slate-100"
                    >
                        {locales.map((l) => (
                            <option key={l.id} value={l.id} className="bg-[#1B2336] text-slate-100">
                                {l.label}
                            </option>
                        ))}
                    </select>
                </nav>
            </header>

            <main className="mx-auto max-w-6xl px-6">
                {/* Asymmetric hero: copy left, real code right. */}
                <section className="grid items-center gap-10 py-14 lg:grid-cols-5">
                    <div className="lg:col-span-3">
                        <p className="text-xs font-medium tracking-widest text-slate-400 uppercase">
                            {copy.eyebrowPrefix}
                            {laravelVersion}
                            {copy.eyebrowSuffix}
                        </p>
                        <h1 className="mt-4 text-4xl font-semibold tracking-tight sm:text-5xl">{copy.heroTitle}</h1>
                        <p className="mt-4 max-w-xl text-slate-400">
                            {copy.heroLead(capability_available, capability_total)}
                        </p>
                        <div className="mt-8 flex flex-wrap gap-3">
                            <a
                                href={demo_url}
                                className="rounded-lg bg-[#22C55E] px-5 py-2.5 text-sm font-semibold text-[#0F172A] hover:bg-green-400"
                            >
                                {copy.ctaDemo}
                            </a>
                            <a
                                href={sourceHref}
                                className="rounded-lg border border-slate-600 px-5 py-2.5 text-sm font-medium hover:border-slate-400"
                            >
                                {copy.ctaGitHub}
                            </a>
                        </div>
                        <p className="mt-4 text-xs text-slate-500">{copy.benchmarkNote}</p>
                    </div>
                    <div className="lg:col-span-2">
                        <div className="rounded-xl border border-slate-700 bg-[#1B2336] shadow-2xl">
                            <div className="border-b border-slate-700 px-4 py-2 font-mono text-xs text-slate-400">
                                src/workflows/onboard_user.rs
                            </div>
                            <pre className="overflow-x-auto p-4 font-mono text-[11px] leading-6 text-slate-300">
                                {CODE_SAMPLE}
                            </pre>
                        </div>
                    </div>
                </section>

                <section className="border-t border-slate-800 py-14">
                    <h2 className="text-2xl font-semibold tracking-tight">{copy.skipHeading}</h2>
                    <dl className="mt-8 grid gap-x-10 gap-y-6 sm:grid-cols-2">
                        {copy.skipItems.map(([title, body]) => (
                            <div key={title}>
                                <dt className="font-medium text-slate-100">{title}</dt>
                                <dd className="mt-1 text-sm leading-6 text-slate-400">{body}</dd>
                            </div>
                        ))}
                    </dl>
                    <p className="mt-8 text-sm text-slate-400">
                        {copy.verifyBefore}
                        <a href="/features" className="text-green-400 underline">
                            {copy.verifyMatrix}
                        </a>
                        {copy.verifyMiddle}
                        <a href="/docs" className="text-green-400 underline">
                            {copy.verifyDocs}
                        </a>
                        {copy.verifyAfter}
                        <a href="/dashboard" className="text-green-400 underline">
                            {copy.verifyDemo}
                        </a>
                        .
                    </p>
                </section>

                <section className="border-t border-slate-800 py-14">
                    <h2 className="text-2xl font-semibold tracking-tight">{copy.mitHeading}</h2>
                    <p className="mt-2 max-w-2xl text-sm leading-6 text-slate-400">{copy.mitLead}</p>
                    <div className="mt-8 overflow-x-auto">
                        <table className="w-full min-w-lg text-left text-sm">
                            <thead>
                                <tr className="border-b border-slate-700 text-slate-400">
                                    <th className="py-2 pr-4 font-medium">{copy.mitCols[0]}</th>
                                    <th className="py-2 pr-4 font-medium">{copy.mitCols[1]}</th>
                                    <th className="py-2 font-medium">{copy.mitCols[2]}</th>
                                </tr>
                            </thead>
                            <tbody>
                                {copy.mitRows.map((row) => (
                                    <tr key={row.topic} className="border-b border-slate-800">
                                        <td className="py-3 pr-4 font-mono text-slate-100">{row.topic}</td>
                                        <td className="py-3 pr-4 font-mono text-green-400">{row.detail}</td>
                                        <td className="py-3 text-slate-400">{row.note}</td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                </section>

                <section className="border-t border-slate-800 py-14">
                    <h2 className="text-2xl font-semibold tracking-tight">{copy.compareHeading}</h2>
                    <div className="mt-8 grid gap-8 sm:grid-cols-2">
                        <div>
                            <h3 className="font-medium text-slate-300">{copy.fromScratchTitle}</h3>
                            <ul className="mt-3 list-disc space-y-2 pl-5 text-sm leading-6 text-slate-400">
                                {copy.fromScratchItems.map((item) => (
                                    <li key={item}>{item}</li>
                                ))}
                            </ul>
                        </div>
                        <div>
                            <h3 className="font-medium text-green-400">{copy.withKitTitle}</h3>
                            <ul className="mt-3 list-disc space-y-2 pl-5 text-sm leading-6 text-slate-300">
                                {copy.withKitItems.map((item) => (
                                    <li key={item}>{item}</li>
                                ))}
                            </ul>
                        </div>
                    </div>
                </section>

                <section id="early-access" className="border-t border-slate-800 py-14">
                    <h2 className="text-2xl font-semibold tracking-tight">{copy.getHeading}</h2>
                    <p className="mt-2 max-w-2xl text-sm leading-6 text-slate-400">
                        {copy.getLeadBefore}
                        <code className="font-mono text-slate-200">saas-kit</code>
                        {copy.getLeadAfter}
                    </p>
                    <div className="mt-6 flex flex-wrap gap-3">
                        <a
                            href={sourceHref}
                            className="rounded-lg bg-[#22C55E] px-5 py-2.5 text-sm font-semibold text-[#0F172A] hover:bg-green-400"
                        >
                            {copy.ctaClone}
                        </a>
                        <a
                            href="/docs/getting-the-kit"
                            className="rounded-lg border border-slate-600 px-5 py-2.5 text-sm font-medium hover:border-slate-400"
                        >
                            {copy.ctaQuickstart}
                        </a>
                    </div>
                </section>

                <section className="border-t border-slate-800 py-14">
                    <h2 className="text-2xl font-semibold tracking-tight">{copy.faqHeading}</h2>
                    <dl className="mt-6 space-y-6">
                        {copy.faq.map(([q, a]) => (
                            <div key={q}>
                                <dt className="font-medium">{q}</dt>
                                <dd className="mt-1 text-sm leading-6 text-slate-400">{a}</dd>
                            </div>
                        ))}
                    </dl>
                </section>
            </main>

            <footer className="border-t border-slate-800 py-6 text-center text-xs text-slate-500">
                {copy.footer}
                <p className="mt-2">
                    <Link href="/legal/terms" className="hover:text-slate-300">
                        {t(locale, 'legalTerms')}
                    </Link>
                    {' · '}
                    <Link href="/legal/privacy" className="hover:text-slate-300">
                        {t(locale, 'legalPrivacy')}
                    </Link>
                    {consent.enabled && (
                        <>
                            {' · '}
                            <Form method="delete" action="/cookie-consent" className="inline">
                                <button className="hover:text-slate-300 hover:underline">
                                    {t(locale, 'cookiePreferences')}
                                </button>
                            </Form>
                        </>
                    )}
                </p>
            </footer>
            <CookieBanner locale={locale} />
        </div>
    );
}
