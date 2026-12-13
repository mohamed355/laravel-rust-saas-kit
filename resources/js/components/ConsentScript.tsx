import { useEffect, useRef } from 'react';

import { consentGranted, useCookieConsent } from '../consent';

interface Props {
    /** Purpose the script serves, such as `cookies.analytics`. */
    purpose: string;
    /** Address of the script. The content security policy has to allow its host. */
    src: string;
}

/**
 * Loads a third-party script only while the visitor's choice allows `purpose`.
 * Nothing is requested before that. A withdrawal reloads the page, because a
 * script that is already running cannot be stopped.
 */
export default function ConsentScript({ purpose, src }: Props) {
    const granted = consentGranted(useCookieConsent(), purpose);
    const wasGranted = useRef(granted);

    useEffect(() => {
        if (wasGranted.current && !granted) {
            window.location.reload();
        }
        wasGranted.current = granted;
    }, [granted]);

    return granted ? <script async src={src} /> : null;
}
