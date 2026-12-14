import { Form } from '@inertiajs/react';

import AppLayout from '../../layouts/AppLayout';

interface ApiKey {
    id: number;
    name: string;
    scopes: string | null;
    expires_at: string | null;
}

interface Props {
    keys: ApiKey[];
    can_manage?: boolean;
}

export default function ApiKeys({ keys, can_manage = true }: Props) {
    return (
        <AppLayout>
            <div className="mx-auto max-w-3xl px-6 py-10">
                <h1 className="text-2xl font-semibold tracking-tight text-white">API Keys</h1>
                <p className="mt-1 text-sm text-zinc-400">
                    Only SHA-256 hashes are stored. The full token is shown once, immediately after creation.
                </p>

                {can_manage ? (
                    <Form method="post" action="/settings/api-keys" className="mt-8 flex gap-2">
                        {({ processing }) => (
                            <>
                                <label className="sr-only" htmlFor="key-name">
                                    Key name
                                </label>
                                <input
                                    id="key-name"
                                    name="name"
                                    required
                                    placeholder="Key name (e.g. CI)"
                                    className="w-full rounded-lg border border-zinc-800 bg-zinc-900 px-3 py-2 text-sm text-zinc-100 placeholder:text-zinc-500"
                                />
                                <button
                                    disabled={processing}
                                    className="shrink-0 rounded-lg bg-white px-4 py-2 text-sm font-medium text-zinc-900 transition hover:bg-zinc-200 disabled:opacity-50"
                                >
                                    {processing ? 'Creating…' : 'Create key'}
                                </button>
                            </>
                        )}
                    </Form>
                ) : (
                    <p className="mt-6 rounded-lg border border-zinc-800 bg-zinc-900/60 p-3 text-sm text-zinc-400">
                        Your current organization role does not have permission to view or manage API keys.
                    </p>
                )}

                {can_manage &&
                    (keys.length === 0 ? (
                        <p className="mt-10 text-sm text-zinc-400">No API keys yet.</p>
                    ) : (
                        <ul className="mt-8 divide-y divide-zinc-800">
                            {keys.map((key) => (
                                <li key={key.id} className="flex items-center justify-between py-3">
                                    <div>
                                        <p className="font-medium text-zinc-100">{key.name}</p>
                                        <p className="text-xs text-zinc-400">
                                            scopes: {key.scopes ?? 'all'} · expires: {key.expires_at ?? 'never'}
                                        </p>
                                    </div>
                                    <Form method="delete" action={`/settings/api-keys/${key.id}`}>
                                        {({ processing }) => (
                                            <button
                                                disabled={processing}
                                                className="text-sm text-red-400 hover:underline disabled:opacity-50"
                                            >
                                                Revoke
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
