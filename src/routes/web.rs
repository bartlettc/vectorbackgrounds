use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{wallpaper_previews, wallpapers};

pub fn routes(route: &mut Router) {
    route.get("/", wallpapers::index);
    route.get("/wallpapers/{wallpaper}", wallpapers::show);
    route.get("/wallpapers/{wallpaper}/preview/{device}", wallpaper_previews::show);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
