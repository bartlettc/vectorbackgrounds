use std::fs;
use std::io;
use std::path::Path;

use image::codecs::jpeg::JpegEncoder;
use laravel::http::File;
use laravel::prelude::*;
use tokio::sync::Semaphore;

use super::wallpaper_files::{self, Device};
use crate::models::Wallpaper;

static ENCODERS: Semaphore = Semaphore::const_new(3);

pub async fn show(request: Request) -> laravel::Result<File> {
    let device = request.route("device").and_then(Device::from_directory).or_abort(404)?;
    let identifier = request.route("wallpaper").or_abort(404)?;
    let wallpaper = Wallpaper::find_by_identifier(identifier).await?.or_abort(404)?;

    let source = wallpaper_files::preview_source(&wallpaper.image_file, device)
        .await?
        .or_abort(404)?;
    let version = source.version().await?;
    let cache = laravel::config().app.storage_path(format!(
        "app/wallpaper-previews/v1/{}-{}/{version}.jpg",
        wallpaper.id,
        device.directory(),
    ));

    if !cache.is_file() {
        let _encoder = ENCODERS.acquire().await.map_err(io::Error::other)?;
        if !cache.is_file() {
            let bytes = source.read().await?;
            let preview = cache.clone();
            laravel::task::spawn_blocking(move || encode_preview(&bytes, &preview)).await??;
        }
    }

    Ok(File::new(cache).with_header("cache-control", "public, max-age=86400"))
}

fn encode_preview(source: &[u8], cache: &Path) -> io::Result<()> {
    if cache.is_file() {
        return Ok(());
    }

    let folder = cache.parent().expect("preview cache path has a parent");
    fs::create_dir_all(folder)?;
    let image = image::load_from_memory(source).map_err(io::Error::other)?;
    let preview = image.thumbnail(800, 800).to_rgb8();
    let mut temporary = tempfile::NamedTempFile::new_in(folder)?;
    JpegEncoder::new_with_quality(temporary.as_file_mut(), 86)
        .encode_image(&preview)
        .map_err(io::Error::other)?;
    match temporary.persist_noclobber(cache) {
        Ok(_) => Ok(()),
        Err(error) if error.error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(error.error),
    }
}
