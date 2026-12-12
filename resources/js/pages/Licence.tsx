import { Site } from '../components/wallpapers';

export default function Licence() {
    return (
        <Site>
            <main className="site-container" id="main-content">
                <article className="information-page">
                    <h1>Wallpaper licence</h1>
                    <p>
                        Vector Backgrounds dedicates the copyright and related rights it holds in its downloadable
                        wallpapers to the public domain under{' '}
                        <a href="https://creativecommons.org/publicdomain/zero/1.0/" rel="license">
                            CC0 1.0 Universal
                        </a>
                        .
                    </p>
                    <section>
                        <h2>What you can do</h2>
                        <p>
                            Use the wallpapers for personal or commercial projects. You can copy, edit, share, and sell
                            them, on their own or as part of another work, without asking permission or giving credit.
                        </p>
                    </section>
                    <section>
                        <h2>Rights covered</h2>
                        <p>
                            The dedication applies to the downloadable wallpaper images. The Vector Backgrounds name and
                            logo, third-party rights, and any privacy or publicity rights may require separate
                            permission.
                        </p>
                        <p>
                            For licensing questions or to report a rights issue, email{' '}
                            <a href="mailto:contact@vectorbackgrounds.com">contact@vectorbackgrounds.com</a>.
                        </p>
                    </section>
                </article>
            </main>
        </Site>
    );
}
