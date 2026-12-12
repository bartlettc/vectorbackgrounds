use laravel::head::{self, Head};
use laravel::http::middleware::PreventRequestForgery;
use laravel::inertia;
use laravel::prelude::*;

use crate::http::handlers::{wallpaper_downloads, wallpaper_previews, wallpapers};

pub fn routes(route: &mut Router) {
    route.get("/", wallpapers::index);
    route.get("/privacy", async || {
        head::merge(
            Head::new()
                .title("Privacy & Cookies")
                .description("How Vector Backgrounds handles personal data and how you can manage analytics cookies."),
        );
        inertia::render("Privacy", ())
    });
    route.get("/licence", async || {
        head::merge(
            Head::new()
                .title("Wallpaper Licence")
                .description("How you can use Vector Backgrounds wallpapers under CC0 1.0 Universal."),
        );
        inertia::render("Licence", ())
    });
    route.get("/wallpapers/{wallpaper}", wallpapers::show);
    route.get("/wallpapers/{wallpaper}/preview/{device}", wallpaper_previews::show);
    route.get(
        "/wallpaper-downloads/{device}/{resolution}/{filename}",
        wallpaper_downloads::show,
    );

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
