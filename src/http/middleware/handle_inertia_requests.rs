use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::config::services::GoogleAnalytics;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let config = laravel::config();
        let analytics = config.section::<GoogleAnalytics>();
        Ok(props! {
            name => config.app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            googleAnalyticsMeasurementId => analytics.measurement_id.clone(),
            googleTagManagerId => analytics.tag_manager_id.clone(),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
