use laravel::prelude::*;
use laravel::storage::{self, FileResponse};

use super::wallpaper_files::{self, Device};
use crate::models::Wallpaper;

pub async fn show(request: Request) -> laravel::Result<FileResponse> {
    let disk = wallpaper_files::bucket_disk().or_abort(404)?;
    let device = request.route("device").and_then(Device::from_directory).or_abort(404)?;
    let resolution = request.route("resolution").or_abort(404)?;
    let filename = request.route("filename").or_abort(404)?;
    let key = wallpaper_files::download_key(device, resolution, filename).or_abort(404)?;
    Wallpaper::query()
        .filter(Wallpaper::published() & Wallpaper::image_file.eq(filename))
        .first()
        .await?
        .or_abort(404)?;

    storage::disk(&disk)?.download(&key)
}
