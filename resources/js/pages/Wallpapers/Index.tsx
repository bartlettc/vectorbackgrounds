import { Link } from '@inertiajs/react';
import {
    galleryQuery,
    Icon,
    Site,
    WallpaperImage,
    type Device,
    type Filters,
    type Wallpaper,
} from '../../components/wallpapers';

type PageProps = {
    wallpapers: {
        data: Wallpaper[];
        current_page: number;
        last_page: number;
        total: number;
    };
    categories: string[];
    filters: Filters;
    device: Device;
    cover: [Wallpaper, string] | null;
    shuffle: string;
};

export default function Index({ wallpapers, categories, filters, cover, shuffle, device }: PageProps) {
    const portrait = device === 'mobile' ? ' is-portrait' : '';
    const heading = filters.q
        ? `Search results for “${filters.q}”`
        : filters.category
          ? `${filters.category} wallpapers`
          : filters.device === 'mobile'
            ? 'Mobile wallpapers'
            : filters.device === 'desktop'
              ? 'Desktop wallpapers'
              : 'Explore wallpapers';
    const galleryHref = (changes: Partial<Filters>) => `/${galleryQuery({ ...filters, ...changes })}#wallpapers`;
    const pageHref = (page: number) => `/${galleryQuery(filters, page, shuffle)}#wallpapers`;
    const currentQuery = galleryQuery(filters, wallpapers.current_page, shuffle);

    return (
        <Site filters={filters}>
            <main id="main-content" className="site-container">
                {cover && (
                    <section className={`gallery-hero${portrait}`} aria-labelledby="hero-heading">
                        <img className="hero-art" src={cover[1]} alt="" fetchPriority="high" />
                        <div className="hero-copy">
                            <h1 id="hero-heading">
                                A new look for
                                <br /> your <em>screen.</em>
                            </h1>
                            <p>
                                Download free high-resolution wallpapers
                                <br className="hero-break" /> for your desktop and phone.
                            </p>
                            <a href="#wallpapers" className="primary-button">
                                Browse wallpapers <Icon name="arrowDown" size={17} />
                            </a>
                        </div>
                        <Link className="cover-credit" href={`${cover[0].url}${currentQuery}`}>
                            <Icon name="image" size={16} /> {cover[0].title} <Icon name="diagonal" size={13} />
                        </Link>
                    </section>
                )}

                <section className="wallpaper-gallery" id="wallpapers" aria-labelledby="gallery-heading">
                    <div className="gallery-title">
                        {cover ? <h2 id="gallery-heading">{heading}</h2> : <h1 id="gallery-heading">{heading}</h1>}
                        <p>
                            {wallpapers.total.toLocaleString('en-GB')}{' '}
                            {wallpapers.total === 1 ? 'wallpaper' : 'wallpapers'}
                        </p>
                    </div>

                    <nav className="category-list" aria-label="Wallpaper categories">
                        <Link
                            href={galleryHref({ category: null })}
                            aria-current={!filters.category ? 'true' : undefined}
                        >
                            All wallpapers
                        </Link>
                        {categories.map((category) => (
                            <Link
                                href={galleryHref({ category })}
                                key={category}
                                aria-current={filters.category === category ? 'true' : undefined}
                            >
                                {category}
                            </Link>
                        ))}
                    </nav>

                    {wallpapers.data.length ? (
                        <div className={`wallpaper-grid${portrait}`}>
                            {wallpapers.data.map((wallpaper, index) => (
                                <article className="wallpaper-card" key={wallpaper.id}>
                                    <Link href={`${wallpaper.url}${currentQuery}`} className="card-link">
                                        <div className="card-art">
                                            <WallpaperImage src={wallpaper.preview_url} alt="" lazy={index >= 3} />
                                        </div>
                                        <div className="card-caption">
                                            <div>
                                                <h3>{wallpaper.title}</h3>
                                                <p>
                                                    {wallpaper.category} <span aria-hidden="true">·</span>{' '}
                                                    {wallpaper.palette}
                                                </p>
                                            </div>
                                            <span className="card-arrow">
                                                <Icon name="diagonal" size={17} />
                                            </span>
                                        </div>
                                    </Link>
                                </article>
                            ))}
                        </div>
                    ) : (
                        <div className="empty-gallery">
                            <Icon name="search" size={29} />
                            <h2>No wallpapers found</h2>
                            <p>Try another search or browse the full collection.</p>
                            <Link className="primary-button" href="/#wallpapers">
                                View all wallpapers
                            </Link>
                        </div>
                    )}

                    {wallpapers.last_page > 1 && (
                        <nav className="gallery-pagination" aria-label="Wallpaper pages">
                            {wallpapers.current_page > 1 ? (
                                <Link href={pageHref(Math.min(wallpapers.current_page - 1, wallpapers.last_page))}>
                                    <Icon name="arrowLeft" size={17} /> Previous
                                </Link>
                            ) : (
                                <span />
                            )}
                            <span>
                                Page {wallpapers.current_page} of {wallpapers.last_page}
                            </span>
                            {wallpapers.current_page < wallpapers.last_page ? (
                                <Link href={pageHref(wallpapers.current_page + 1)}>
                                    Next <Icon name="arrowRight" size={17} />
                                </Link>
                            ) : (
                                <span />
                            )}
                        </nav>
                    )}
                </section>
            </main>
        </Site>
    );
}
