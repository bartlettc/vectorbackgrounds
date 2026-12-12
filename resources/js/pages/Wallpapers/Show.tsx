import { Link, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { Icon, Site, WallpaperImage, type Device, type Wallpaper } from '../../components/wallpapers';

type Download = {
    device: Device;
    width: number;
    height: number;
    url: string;
};

export default function Show({
    wallpaper,
    description,
    downloads,
}: {
    wallpaper: Wallpaper;
    description: string;
    downloads: Download[];
}) {
    const [, query] = usePage().url.split('?', 2);
    const galleryHref = `/${query ? `?${query}` : ''}#wallpapers`;
    const categoryQuery = new URLSearchParams({ category: wallpaper.category });

    return (
        <Site>
            <main className="wallpaper-detail site-container" id="main-content">
                <Link className="back-link" href={galleryHref}>
                    <Icon name="arrowLeft" size={17} /> Back to wallpapers
                </Link>
                <WallpaperDetails
                    key={wallpaper.id}
                    wallpaper={wallpaper}
                    description={description}
                    downloads={downloads}
                    categoryHref={`/?${categoryQuery}#wallpapers`}
                />
            </main>
        </Site>
    );
}

function WallpaperDetails({
    wallpaper,
    description,
    downloads,
    categoryHref,
}: {
    wallpaper: Wallpaper;
    description: string;
    downloads: Download[];
    categoryHref: string;
}) {
    const devices = [...new Set(downloads.map(({ device }) => device))];
    const initialDevice = new URLSearchParams(usePage().url.split('?', 2)[1]).get('device');
    const [device, setDevice] = useState<Device | undefined>(
        initialDevice === 'mobile' && devices.includes('mobile') ? 'mobile' : devices[0],
    );
    const sizes = downloads.filter((download) => download.device === device);
    const [selectedUrl, setSelectedUrl] = useState('');
    const selected = sizes.find((download) => download.url === selectedUrl) ?? sizes[0];

    return (
        <div className="detail-layout">
            <div className={`detail-art${device === 'mobile' ? ' is-portrait' : ''}`}>
                {device ? (
                    <WallpaperImage src={`${wallpaper.url}/preview/${device}`} alt={wallpaper.title} />
                ) : (
                    <span className="image-unavailable">
                        <Icon name="image" size={24} /> Preview unavailable
                    </span>
                )}
            </div>
            <div className="detail-content">
                <Link href={categoryHref} className="detail-category">
                    {wallpaper.category}
                </Link>
                <h1>{wallpaper.title}</h1>
                <p className="detail-description">{description}</p>
                <dl className="wallpaper-metadata">
                    <dt>Palette</dt>
                    <dd>{wallpaper.palette}</dd>
                </dl>
                <section className="download-panel" aria-labelledby="download-heading">
                    <h2 id="download-heading">Download wallpaper</h2>
                    {selected ? (
                        <>
                            <div className="device-options" role="group" aria-label="Download device">
                                {devices.map((option) => (
                                    <button
                                        type="button"
                                        key={option}
                                        aria-pressed={device === option}
                                        onClick={() => {
                                            setDevice(option);
                                            setSelectedUrl('');
                                        }}
                                    >
                                        <Icon name={option} size={17} /> {option === 'desktop' ? 'Desktop' : 'Mobile'}
                                    </button>
                                ))}
                            </div>
                            <label className="resolution-select">
                                <span>Resolution</span>
                                <select value={selected.url} onChange={(event) => setSelectedUrl(event.target.value)}>
                                    {sizes.map(({ url, width, height }) => (
                                        <option value={url} key={url}>
                                            {width} × {height}
                                        </option>
                                    ))}
                                </select>
                            </label>
                            <a className="primary-button download-button" href={selected.url} download>
                                Download {selected.url.split('.').at(-1)?.toUpperCase()}{' '}
                                <Icon name="download" size={18} />
                            </a>
                            <p className="download-licence">
                                <Link href="/licence">Wallpaper licence</Link>
                            </p>
                        </>
                    ) : (
                        <p>This wallpaper currently has no downloadable sizes.</p>
                    )}
                </section>
            </div>
        </div>
    );
}
