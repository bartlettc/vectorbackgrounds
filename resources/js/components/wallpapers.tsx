import { Form, Link } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';

export type Device = 'desktop' | 'mobile';

export type Filters = {
    q: string | null;
    category: string | null;
    device: Device | null;
    explore: boolean;
};

export type Wallpaper = {
    id: number;
    title: string;
    category: string;
    palette: string;
    url: string;
    preview_url: string;
};

const iconPaths = {
    logo: 'M2.5 17 8.5 7l4 6 2.5-3.5 6.5 7.5H2.5Zm11-11h.01',
    search: 'm16 16 4 4M18 11a7 7 0 1 1-14 0 7 7 0 0 1 14 0Z',
    desktop: 'M3 4h18v13H3zM8 21h8m-4-4v4',
    mobile: 'M8 3h8a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Zm4 14.5h.01',
    arrowDown: 'M12 4v15m-5-5 5 5 5-5',
    arrowLeft: 'M19 12H5m6-6-6 6 6 6',
    arrowRight: 'M5 12h14m-6-6 6 6-6 6',
    diagonal: 'M6 18 18 6M8 6h10v10',
    download: 'M12 3v12m-4-4 4 4 4-4M4 16v4h16v-4',
    image: 'M4 4h16v16H4zM4 16l4-4 4 3 4-4 4 4M9 9h.01',
};

export function Icon({ name, size = 18 }: { name: keyof typeof iconPaths; size?: number }) {
    return (
        <svg
            width={size}
            height={size}
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.7"
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden="true"
        >
            <path d={iconPaths[name]} />
        </svg>
    );
}

export function galleryQuery(filters: Partial<Filters>, page = 1, shuffle?: string) {
    const query = new URLSearchParams();
    if (filters.q) query.set('q', filters.q);
    if (filters.category) query.set('category', filters.category);
    if (filters.device) query.set('device', filters.device);
    else if (filters.explore) query.set('explore', 'true');
    if (page > 1) query.set('page', String(page));
    if (shuffle) query.set('shuffle', shuffle);
    const parameters = query.toString();
    return parameters ? `?${parameters}` : '';
}

export function Site({ children, filters }: { children: ReactNode; filters?: Filters }) {
    const search = (filters?.q ?? '').trim();
    const device = filters?.device;

    return (
        <div className="wallpaper-site">
            <a className="skip-link" href="#main-content">
                Skip to content
            </a>
            <header className="site-header">
                <div className="site-container header-inner">
                    <Link href="/" className="wordmark" aria-label="Vector Backgrounds home">
                        <span className="brand-icon">
                            <Icon name="logo" size={23} />
                        </span>
                        <span>
                            Vector <span className="brand-secondary">Backgrounds</span>
                        </span>
                    </Link>
                    <nav className="site-navigation" aria-label="Main navigation">
                        <Link href="/?explore=true" aria-current={filters && !device ? 'page' : undefined}>
                            Explore
                        </Link>
                        <Link href="/?device=desktop" aria-current={device === 'desktop' ? 'page' : undefined}>
                            <Icon name="desktop" size={16} /> Desktop
                        </Link>
                        <Link href="/?device=mobile" aria-current={device === 'mobile' ? 'page' : undefined}>
                            <Icon name="mobile" size={16} /> Mobile
                        </Link>
                    </nav>
                    <Form
                        key={`${search}-${device ?? ''}-${filters?.category ?? ''}`}
                        action="/"
                        method="get"
                        className="site-search"
                        role="search"
                    >
                        {device && <input type="hidden" name="device" value={device} />}
                        {!device && filters?.explore && <input type="hidden" name="explore" value="true" />}
                        <input
                            type="search"
                            name="q"
                            aria-label="Search wallpapers"
                            placeholder="Search wallpapers…"
                            maxLength={100}
                            defaultValue={search}
                        />
                        <button type="submit" aria-label="Submit search">
                            <Icon name="search" size={17} />
                        </button>
                    </Form>
                </div>
            </header>
            {children}
        </div>
    );
}

export function WallpaperImage({ src, alt, lazy = false }: { src: string; alt: string; lazy?: boolean }) {
    return <ImageWithFallback key={src} src={src} alt={alt} lazy={lazy} />;
}

function ImageWithFallback({ src, alt, lazy }: { src: string; alt: string; lazy: boolean }) {
    const [failed, setFailed] = useState(false);
    if (failed) {
        return (
            <span className="image-unavailable">
                <Icon name="image" size={24} /> Preview unavailable
            </span>
        );
    }
    return (
        <img src={src} alt={alt} loading={lazy ? 'lazy' : 'eager'} decoding="async" onError={() => setFailed(true)} />
    );
}
