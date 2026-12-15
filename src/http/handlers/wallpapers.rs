use laravel::db;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use super::wallpaper_files::{self, Device};
use crate::models::Wallpaper;

#[laravel::query]
#[derive(Serialize)]
pub struct Filters {
    #[validate(max_length(100))]
    q: Option<String>,
    #[validate(max_length(255))]
    category: Option<String>,
    device: Option<Device>,
    #[serde(skip_serializing)]
    #[validate(max_length(48))]
    shuffle: Option<String>,
}

#[derive(Serialize)]
struct WallpaperCard {
    id: u64,
    title: String,
    category: String,
    palette: String,
    url: String,
    preview_url: String,
}

impl WallpaperCard {
    fn new(wallpaper: Wallpaper, device: Device) -> Self {
        let url = Self::url_for(&wallpaper);
        Self {
            id: wallpaper.id,
            title: wallpaper.title(),
            category: wallpaper.category,
            palette: wallpaper.palette,
            preview_url: format!("{url}/preview/{}", device.directory()),
            url,
        }
    }

    fn url_for(wallpaper: &Wallpaper) -> String {
        format!(
            "/wallpapers/{}",
            wallpaper_files::encode_segment(wallpaper.filename_stem())
        )
    }
}

fn prefers_mobile(request: &Request) -> bool {
    match request.header("sec-ch-ua-mobile") {
        Some("?1") => true,
        Some("?0") => false,
        _ => {
            let agent = request.header("user-agent").unwrap_or_default().to_ascii_lowercase();
            agent.contains("mobile") || agent.contains("iphone") || agent.contains("ipod")
        }
    }
}

pub async fn index(Query(filters): Query<Filters>, request: Request) -> laravel::Result<Page> {
    let device = filters
        .device
        .or_else(|| prefers_mobile(&request).then_some(Device::Mobile));
    let mut query = Wallpaper::query().filter(Wallpaper::published());
    let bucket = wallpaper_files::bucket_disk().is_some();
    if let Some(device) = device.or(bucket.then_some(Device::Desktop)) {
        let names = wallpaper_files::filenames(device).await?;
        query = query.filter(Wallpaper::image_file.is_in(names));
    }
    let categories = query
        .clone()
        .order_by(Wallpaper::category.asc())
        .pluck(Wallpaper::category)
        .await?;
    let categories: std::collections::BTreeSet<_> = categories.into_iter().collect();

    if let Some(category) = &filters.category {
        query = query.filter(Wallpaper::category.eq(category));
    }
    if let Some(search) = &filters.q {
        for word in search.split_whitespace() {
            query = query.filter(
                Wallpaper::image_file.contains(word.to_lowercase())
                    | Wallpaper::description.contains(word)
                    | Wallpaper::category.contains(word)
                    | Wallpaper::palette.contains(word),
            );
        }
    }

    let shuffle = filters.shuffle.clone().unwrap_or_else(|| laravel::str::random(24));
    let device = device.unwrap_or(Device::Desktop);
    let homepage = filters.device.is_none() && filters.q.is_none() && filters.category.is_none();
    let per_page = if homepage || matches!(filters.device, Some(Device::Mobile)) {
        15
    } else {
        18
    };
    let wallpapers = query
        .order_by(db::raw!("MD5(CONCAT({shuffle}, ':', id))").asc())
        .order_by(Wallpaper::id.asc())
        .paginate(per_page)
        .await?;
    let cover = if homepage && wallpapers.current_page() == 1 {
        hero_cover(wallpapers.items(), bucket, device).await?
    } else {
        None
    };
    let wallpapers = wallpapers.map(|wallpaper| WallpaperCard::new(wallpaper, device));

    let title = match filters.device {
        Some(Device::Desktop) => "Desktop Wallpapers",
        Some(Device::Mobile) => "Mobile Wallpapers",
        None => "Free Wallpapers for Desktop and Mobile",
    };
    head::merge(Head::new().title(title));

    Ok(inertia::render(
        "Wallpapers/Index",
        props! { wallpapers, categories, filters, cover, shuffle, device },
    ))
}

async fn hero_cover(
    wallpapers: &[Wallpaper],
    bucket: bool,
    device: Device,
) -> laravel::Result<Option<(WallpaperCard, String)>> {
    for wallpaper in wallpapers
        .iter()
        .rev()
        .filter(|wallpaper| !wallpaper.category.eq_ignore_ascii_case("People"))
    {
        if bucket {
            let card = WallpaperCard::new(wallpaper.clone(), device);
            let preview = card.preview_url.clone();
            return Ok(Some((card, preview)));
        }

        if let Some(download) = wallpaper_files::downloads(&wallpaper.image_file)
            .await?
            .into_iter()
            .find(|download| download.device == device)
        {
            return Ok(Some((WallpaperCard::new(wallpaper.clone(), device), download.url)));
        }
    }

    Ok(None)
}

pub async fn show(Query(filters): Query<Filters>, request: Request) -> laravel::Result<Response> {
    let identifier = request.route("wallpaper").or_abort(404)?;
    let wallpaper = Wallpaper::find_by_identifier(identifier).await?.or_abort(404)?;
    if identifier != wallpaper.filename_stem() {
        let mut url = WallpaperCard::url_for(&wallpaper);
        if let Some(query) = request.uri().query() {
            url.push('?');
            url.push_str(query);
        }
        return Ok(Redirect::to(url).permanent().into_response());
    }

    let mut downloads = wallpaper_files::downloads(&wallpaper.image_file).await?;
    if filters.device == Some(Device::Mobile) || (filters.device.is_none() && prefers_mobile(&request)) {
        downloads.sort_by_key(|download| download.device != Device::Mobile);
    }
    let device = downloads.first().map_or(Device::Desktop, |download| download.device);
    let description = wallpaper.description.clone();
    let wallpaper = WallpaperCard::new(wallpaper, device);
    head::merge(
        Head::new()
            .title(&wallpaper.title)
            .description(&description)
            .canonical(),
    );

    Ok(inertia::render("Wallpapers/Show", props! { wallpaper, description, downloads }).into_response())
}
