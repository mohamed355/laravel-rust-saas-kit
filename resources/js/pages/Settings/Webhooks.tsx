import { Form } from '@inertiajs/react';

import AppLayout from '../../layouts/AppLayout';

interface Endpoint {
    id: number;
    url: string;
    events: string | null;
}

interface Props {
    endpoints: Endpoint[];
    can_manage?: boolean;
}

export default function Webhooks({ endpoints, can_manage = true }: Props) {
    return (
        <AppLayout>
            <div className="mx-auto max-w-3xl px-6 py-10">
                <h1 className="text-2xl font-semibold tracking-tight text-white">Webhooks</h1>
                <p className="mt-1 text-sm text-zinc-400">
                    HTTPS-only signed deliveries (HMAC-SHA256 over timestamp + payload). Internal and private addresses
                    are rejected.
                </p>

                {can_manage ? (
                    <Form method="post" action="/settings/webhooks" className="mt-8 space-y-2">
                        {({ processing }) => (
                            <>
                                <label className="sr-only" htmlFor="wh-url">
                                    Endpoint URL
                                </label>
                                <input
                                    id="wh-url"
                                    name="url"
                                    type="url"
                                    required
                                    placeholder="https://example.com/hooks"
                                    className="w-full rounded-lg border border-zinc-800 bg-zinc-900 px-3 py-2 text-sm text-zinc-100 placeholder:text-zinc-500"
                                />
                                <label className="sr-only" htmlFor="wh-events">
                                    Events
                                </label>
                                <input
                                    id="wh-events"
                                    name="events"
                                    placeholder="Events, comma-separated (default: all)"
                                    className="w-full rounded-lg border border-zinc-800 bg-zinc-900 px-3 py-2 text-sm text-zinc-100 placeholder:text-zinc-500"
                                />
                                <button
                                    disabled={processing}
                                    className="rounded-lg bg-white px-4 py-2 text-sm font-medium text-zinc-900 transition hover:bg-zinc-200 disabled:opacity-50"
                                >
                                    {processing ? 'Creating…' : 'Create webhook'}
                                </button>
                            </>
                        )}
                    </Form>
                ) : (
                    <p className="mt-6 rounded-lg border border-zinc-800 bg-zinc-900/60 p-3 text-sm text-zinc-400">
                        Your current organization role does not have permission to view or manage webhooks.
                    </p>
                )}

                {can_manage &&
                    (endpoints.length === 0 ? (
                        <p className="mt-10 text-sm text-zinc-400">No webhooks yet.</p>
                    ) : (
                        <ul className="mt-8 divide-y divide-zinc-800">
                            {endpoints.map((endpoint) => (
                                <li key={endpoint.id} className="flex items-center justify-between py-3">
                                    <div>
                                        <p className="font-medium break-all text-zinc-100">{endpoint.url}</p>
                                        <p className="text-xs text-zinc-400">events: {endpoint.events ?? 'all'}</p>
                                    </div>
                                    <Form method="delete" action={`/settings/webhooks/${endpoint.id}`}>
                                        {({ processing }) => (
                                            <button
                                                disabled={processing}
                                                className="text-sm text-red-400 hover:underline disabled:opacity-50"
                                            >
                                                Delete
                                            </button>
                                        )}
                                    </Form>
                                </li>
                            ))}
                        </ul>
                    ))}
            </div>
        </AppLayout>
    );
}
