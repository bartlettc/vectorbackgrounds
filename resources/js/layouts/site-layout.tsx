import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { CookieConsent } from '../components/cookie-consent';

export function SiteLayout({ children }: { children: ReactNode }) {
    const { googleAnalyticsMeasurementId, googleTagManagerId } = usePage<{
        googleAnalyticsMeasurementId?: string | null;
        googleTagManagerId?: string | null;
    }>().props;
    const measurementId = googleAnalyticsMeasurementId?.trim();
    const tagManagerId = googleTagManagerId?.trim();
    const analyticsTag = tagManagerId && /^GTM-[A-Z0-9]+$/.test(tagManagerId) ? tagManagerId : undefined;

    return (
        <div className="site-layout">
            {children}
            <footer className="site-footer">
                <div className="site-container site-footer-inner">
                    <nav aria-label="Site information">
                        <Link href="/privacy">Privacy &amp; cookies</Link>
                        <Link href="/licence">Wallpaper licence</Link>
                    </nav>
                    {measurementId && /^G-[A-Z0-9]+$/.test(measurementId) && (
                        <CookieConsent key={measurementId} measurementId={measurementId} tagManagerId={analyticsTag} />
                    )}
                </div>
            </footer>
        </div>
    );
}
