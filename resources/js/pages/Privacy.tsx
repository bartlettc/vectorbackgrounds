import { Site } from '../components/wallpapers';

export default function Privacy() {
    return (
        <Site>
            <main className="site-container" id="main-content">
                <article className="information-page">
                    <h1>Privacy &amp; cookies</h1>
                    <p>
                        This notice explains how Vector Backgrounds handles information when you browse the gallery,
                        download a wallpaper, or get in touch. For privacy questions or requests, email{' '}
                        <a href="mailto:contact@vectorbackgrounds.com">contact@vectorbackgrounds.com</a>.
                    </p>
                    <section>
                        <h2>Running the site</h2>
                        <p>
                            When you request a page or download, our hosting and delivery providers process technical
                            information such as your IP address, the requested URL, and browser details. They may log
                            requests to keep the site secure and diagnose problems. Logs are kept for as long as needed
                            for security and troubleshooting, subject to the provider’s retention settings.
                        </p>
                        <p>
                            We use Cloudflare R2 to store wallpaper files. Your browser requests fonts from{' '}
                            <a href="https://fonts.bunny.net/about">Bunny Fonts</a>, which describes its font service as
                            operating without tracking or request logs.
                        </p>
                        <p>
                            When you email us, we use your address and the information you send to respond and resolve
                            your enquiry. We keep correspondence for as long as needed for that purpose and any legal
                            obligations.
                        </p>
                        <p>
                            Where applicable, we rely on our legitimate interests in operating and securing the site and
                            handling enquiries. We rely on your consent for optional analytics.
                        </p>
                    </section>
                    <section>
                        <h2>Cookies and browser storage</h2>
                        <dl>
                            <dt>Site operation</dt>
                            <dd>
                                The site uses a session cookie and an <code>XSRF-TOKEN</code> cookie to maintain your
                                session and protect requests from forgery. Sessions expire after two hours of inactivity
                                by default.
                            </dd>
                            <dt>Cookie preference</dt>
                            <dd>
                                Your browser’s local storage remembers whether you accept or reject optional analytics.
                                That choice stays on your device until you change it or clear the site’s browser data.
                            </dd>
                            <dt>Optional Google Analytics cookies</dt>
                            <dd>
                                If analytics is available and you accept, Google Analytics uses <code>_ga</code> to
                                distinguish browsers and <code>_ga_*</code> to remember analytics session state. Both
                                cookies can last up to two years by default, subject to your browser’s limits.
                            </dd>
                        </dl>
                    </section>
                    <section>
                        <h2>Google Analytics</h2>
                        <p>
                            If you accept analytics, we use Google Analytics 4 to understand how the gallery is used.
                            Google Tag Manager can load it after you accept. Analytics can receive information about
                            pages viewed, interactions, browser and device details, and approximate location. Google
                            uses your IP address at collection to estimate location and says it discards the address
                            before logging the analytics data.
                        </p>
                        <p>
                            Google keeps detailed event and user data according to the property’s retention setting.
                            Standard Google Analytics 4 properties offer two or 14 months. Google’s standard aggregate
                            reports follow separate retention rules. Contact us for details about retention or any
                            safeguards that apply when providers process data abroad.
                        </p>
                        <p>
                            <a href="https://policies.google.com/technologies/partner-sites">
                                How Google uses information from sites that use its services
                            </a>
                            .
                        </p>
                        <p>
                            Use <strong>Cookie settings</strong> in the site footer to change your choice. Rejecting
                            analytics stops future collection from that browser and removes the analytics cookies set by
                            the site.
                        </p>
                    </section>
                    <section>
                        <h2>Your privacy rights</h2>
                        <p>
                            Depending on the law that applies, you can ask to access, correct, delete, restrict, or
                            receive a copy of your personal data, or object to some uses. You can withdraw consent at
                            any time. You can also complain to your local data protection authority, such as the{' '}
                            <a href="https://ico.org.uk/make-a-complaint/">Information Commissioner’s Office</a> in the
                            UK.
                        </p>
                    </section>
                </article>
            </main>
        </Site>
    );
}
