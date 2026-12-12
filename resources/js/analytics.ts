declare global {
    interface Window {
        dataLayer?: unknown[];
        [key: `ga-disable-${string}`]: boolean | undefined;
    }
}

export function setAnalyticsConsent(measurementId: string, allowed: boolean, tagManagerId?: string) {
    window[`ga-disable-${measurementId}`] = !allowed;
    const loadedTag = document.getElementById('google-analytics-tag');

    if (!allowed) {
        // These cookies use the current host and root path, as configured below.
        document.cookie = '_ga=; Max-Age=0; Path=/';
        document.cookie = `_ga_${measurementId.slice(2)}=; Max-Age=0; Path=/`;
        // The container can register listeners that outlive its script element.
        if (tagManagerId && loadedTag) window.location.reload();
        return;
    }

    if (loadedTag) return;

    const dataLayer = (window.dataLayer ??= []);
    function gtag(..._command: unknown[]) {
        dataLayer.push(arguments);
    }

    const advertisingConsent = {
        ad_storage: 'denied',
        ad_user_data: 'denied',
        ad_personalization: 'denied',
    };

    gtag('consent', 'default', { ...advertisingConsent, analytics_storage: 'denied' });
    gtag('consent', 'update', { ...advertisingConsent, analytics_storage: 'granted' });

    const analyticsSettings = {
        allow_google_signals: false,
        allow_ad_personalization_signals: false,
        cookie_domain: 'none',
    };

    if (tagManagerId) {
        gtag('set', analyticsSettings);
        gtag('js', new Date());
    } else {
        gtag('js', new Date());
        gtag('config', measurementId, analyticsSettings);
    }

    const script = document.createElement('script');
    script.id = 'google-analytics-tag';
    script.async = true;
    script.src = tagManagerId
        ? `https://www.googletagmanager.com/gtm.js?id=${tagManagerId}`
        : `https://www.googletagmanager.com/gtag/js?id=${measurementId}`;
    document.head.append(script);
}
