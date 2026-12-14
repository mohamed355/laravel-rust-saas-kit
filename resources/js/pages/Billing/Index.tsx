import { Form } from '@inertiajs/react';

import AppLayout from '../../layouts/AppLayout';

interface Plan {
    slug: string;
    name: string;
    monthly_cents: number;
    currency: string;
}

interface Props {
    plan_slug: string;
    subscription_status: string;
    provider: string;
    can_manage?: boolean;
    plans: Plan[];
    api_usage: number;
    ai_usage: number;
}

export default function Index({
    plan_slug,
    subscription_status,
    provider,
    can_manage = true,
    plans,
    api_usage,
    ai_usage,
}: Props) {
    return (
        <AppLayout>
            <div className="mx-auto max-w-3xl px-6 py-10">
                <h1 className="text-2xl font-semibold tracking-tight text-white">Billing & Usage</h1>
                <p className="mt-1 text-sm text-zinc-400">
                    Current plan: <strong className="text-zinc-100">{plan_slug}</strong> · Status: {subscription_status}{' '}
                    · Provider: {provider}
                </p>

                <dl className="mt-6 grid grid-cols-2 gap-4">
                    <div className="rounded-xl border border-zinc-800 bg-zinc-900/50 p-4">
                        <dt className="text-xs text-zinc-400">API requests this month</dt>
                        <dd className="mt-1 text-2xl font-semibold text-white">{api_usage.toLocaleString()}</dd>
                    </div>
                    <div className="rounded-xl border border-zinc-800 bg-zinc-900/50 p-4">
                        <dt className="text-xs text-zinc-400">AI tokens this month</dt>
                        <dd className="mt-1 text-2xl font-semibold text-white">{ai_usage.toLocaleString()}</dd>
                    </div>
                </dl>

                <h2 className="mt-10 font-medium text-zinc-100">Plans</h2>
                <div className="mt-4 grid gap-4 sm:grid-cols-2">
                    {plans.map((plan) => (
                        <article key={plan.slug} className="rounded-xl border border-zinc-800 bg-zinc-900/40 p-5">
                            <h3 className="font-medium text-white">{plan.name}</h3>
                            <p className="mt-1 text-xl font-semibold text-zinc-100">
                                {plan.monthly_cents === 0
                                    ? 'Free'
                                    : `${plan.currency} ${(plan.monthly_cents / 100).toFixed(2)}/mo`}
                            </p>
                            {plan_slug === plan.slug ? (
                                <p className="mt-4 text-sm font-medium text-emerald-400">Current plan</p>
                            ) : can_manage ? (
                                <Form method="post" action="/billing/subscribe" className="mt-4">
                                    {({ processing }) => (
                                        <>
                                            <input type="hidden" name="plan_slug" value={plan.slug} />
                                            <button
                                                disabled={processing}
                                                className="rounded-lg bg-white px-4 py-2 text-sm font-medium text-zinc-900 transition hover:bg-zinc-200 disabled:opacity-50"
                                            >
                                                {processing ? 'Updating…' : 'Subscribe'}
                                            </button>
                                        </>
                                    )}
                                </Form>
                            ) : (
                                <p className="mt-4 text-xs text-zinc-500">Billing role required to change plan</p>
                            )}
                        </article>
                    ))}
                </div>

                {can_manage && subscription_status !== 'none' && subscription_status !== 'canceled' && (
                    <Form method="post" action="/billing/cancel" className="mt-8">
                        {({ processing }) => (
                            <button
                                disabled={processing}
                                className="text-sm text-red-400 hover:underline disabled:opacity-50"
                            >
                                {processing ? 'Canceling…' : 'Cancel subscription'}
                            </button>
                        )}
                    </Form>
                )}
            </div>
        </AppLayout>
    );
}
