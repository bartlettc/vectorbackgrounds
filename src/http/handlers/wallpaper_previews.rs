use std::fs;
use std::io;
use std::path::Path;
use std::time::UNIX_EPOCH;

use image::ImageReader;
use image::codecs::jpeg::JpegEncoder;
use laravel::http::File;
use laravel::prelude::*;
use tokio::sync::Semaphore;

use super::wallpaper_files::{self, Device};
use crate::models::Wallpaper;

static ENCODERS: Semaphore = Semaphore::const_new(3);

pub async fn show(request: Request) -> laravel::Result<File> {
    let device = match request.route("device") {
        Some("desktop") => Device::Desktop,
        Some("mobile") => Device::Mobile,
        _ => return Err(laravel::abort(404)),
    };
    let identifier = request.route("wallpaper").or_abort(404)?;
    let wallpaper = Wallpaper::find_by_identifier(identifier).await?.or_abort(404)?;

    let source = wallpaper_files::preview_source(&wallpaper.image_file, device)?.or_abort(404)?;
    let metadata = source.metadata()?;
    let modified = metadata
        .modified()?
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let size = source
        .parent()
        .and_then(Path::file_name)
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    let cache = laravel::config().app.storage_path(format!(
        "app/wallpaper-previews/v1/{}-{}/{size}-{modified}-{}.jpg",
        wallpaper.id,
        device.directory(),
        metadata.len()
    ));

    if !cache.is_file() {
        let _encoder = ENCODERS.acquire().await.map_err(io::Error::other)?;
        let preview = cache.clone();
        laravel::task::spawn_blocking(move || encode_preview(&source, &preview)).await??;
    }

    Ok(File::new(cache).with_header("cache-control", "public, max-age=86400"))
}

fn encode_preview(source: &Path, cache: &Path) -> io::Result<()> {
    if cache.is_file() {
        return Ok(());
    }

    let folder = cache.parent().expect("preview cache path has a parent");
    fs::create_dir_all(folder)?;
    let image = ImageReader::open(source)?
        .with_guessed_format()?
        .decode()
        .map_err(io::Error::other)?;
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
