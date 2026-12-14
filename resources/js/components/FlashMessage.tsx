import { usePage } from '@inertiajs/react';
import { useState } from 'react';

interface Secret {
    pattern: RegExp;
    label: string;
}

// A secret is flashed once, right after it is created, so the notice offers to copy it.
const secrets: Secret[] = [
    { pattern: /sk_[A-Za-z0-9]+/, label: 'Copy token' },
    { pattern: /whsec_[A-Za-z0-9]+/, label: 'Copy secret' },
];

export default function FlashMessage() {
    const { status } = usePage().props as unknown as { status?: string };
    const [copied, setCopied] = useState(false);

    const match = secrets
        .map((secret) => ({ secret, token: status?.match(secret.pattern)?.[0] }))
        .find((entry): entry is { secret: Secret; token: string } => Boolean(entry.token));
    const copySecret = async () => {
        if (!match) return;
        try {
            await navigator.clipboard.writeText(match.token);
            setCopied(true);
            setTimeout(() => setCopied(false), 2000);
        } catch {
            setCopied(false);
        }
    };

    if (!status) return null;

    return (
        <div
            role="status"
            className="flex flex-wrap items-center justify-between gap-3 border-b border-zinc-800 bg-zinc-900 px-4 py-3 text-sm text-zinc-200 md:px-6"
        >
            <span className="break-all">{status}</span>
            {match && (
                <button
                    type="button"
                    onClick={copySecret}
                    className="shrink-0 rounded-md border border-amber-700 bg-amber-900/60 px-2.5 py-1 text-xs font-medium text-amber-100 hover:bg-amber-800"
                >
                    {copied ? 'Copied!' : match.secret.label}
                </button>
            )}
        </div>
    );
}
