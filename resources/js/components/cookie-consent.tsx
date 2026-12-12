import { Link } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import { setAnalyticsConsent } from '../analytics';

type Consent = 'accepted' | 'rejected';

function parseConsent(value: string | null): Consent | null {
    return value === 'accepted' || value === 'rejected' ? value : null;
}

export function CookieConsent({ measurementId, tagManagerId }: { measurementId: string; tagManagerId?: string }) {
    const storageKey = `vector-backgrounds:analytics-consent:${measurementId}`;
    const [consent, setConsent] = useState<Consent | null>();
    const [settingsOpen, setSettingsOpen] = useState(false);
    const settingsButton = useRef<HTMLButtonElement>(null);
    const bannerOpen = consent === null || settingsOpen;

    useEffect(() => {
        try {
            const choice = parseConsent(window.localStorage.getItem(storageKey));
            setConsent(choice);
            if (choice !== null) setAnalyticsConsent(measurementId, choice === 'accepted', tagManagerId);
        } catch {
            setConsent(null);
        }

        function syncChoice({ key, newValue }: StorageEvent) {
            if (key !== storageKey && key !== null) return;
            const choice = parseConsent(newValue);
            setAnalyticsConsent(measurementId, choice === 'accepted', tagManagerId);
            setConsent(choice);
        }

        window.addEventListener('storage', syncChoice);
        return () => window.removeEventListener('storage', syncChoice);
    }, [measurementId, storageKey, tagManagerId]);

    function saveChoice(choice: Consent) {
        try {
            window.localStorage.setItem(storageKey, choice);
        } catch {
            // The choice still applies to the current page when storage is blocked.
        }

        setAnalyticsConsent(measurementId, choice === 'accepted', tagManagerId);
        setConsent(choice);
        setSettingsOpen(false);
        if (settingsOpen) settingsButton.current?.focus({ preventScroll: true });
    }

    return (
        <>
            {consent !== undefined && consent !== null && (
                <button
                    type="button"
                    className="cookie-settings"
                    ref={settingsButton}
                    aria-expanded={bannerOpen}
                    aria-controls={bannerOpen ? 'cookie-banner' : undefined}
                    onClick={() => setSettingsOpen(!settingsOpen)}
                >
                    Cookie settings
                </button>
            )}
            {bannerOpen && (
                <section className="cookie-banner" id="cookie-banner" aria-labelledby="cookie-heading">
                    <div>
                        <h2 id="cookie-heading">Analytics cookies</h2>
                        <p>
                            We use Google Analytics cookies to understand how people use Vector Backgrounds.{' '}
                            <Link href="/privacy">Privacy &amp; cookies</Link>
                        </p>
                    </div>
                    <div className="cookie-actions">
                        <button type="button" onClick={() => saveChoice('rejected')}>
                            Reject analytics
                        </button>
                        <button type="button" onClick={() => saveChoice('accepted')}>
                            Accept analytics
                        </button>
                    </div>
                    {settingsOpen && (
                        <button
                            type="button"
                            className="cookie-close"
                            aria-label="Close cookie settings"
                            onClick={() => {
                                setSettingsOpen(false);
                                settingsButton.current?.focus();
                            }}
                        >
                            ×
                        </button>
                    )}
                </section>
            )}
        </>
    );
}
