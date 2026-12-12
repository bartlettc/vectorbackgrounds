use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Clone, Section)]
pub struct GoogleAnalytics {
    #[env("GOOGLE_ANALYTICS_MEASUREMENT_ID")]
    pub measurement_id: Option<String>,

    #[env("GOOGLE_TAG_MANAGER_ID")]
    pub tag_manager_id: Option<String>,
}
