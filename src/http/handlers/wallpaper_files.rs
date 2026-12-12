use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use laravel::prelude::*;
use laravel::storage;
use laravel::stream::TryStreamExt;
use serde::{Deserialize, Serialize};

use crate::config::wallpapers::WallpaperStorage;

#[derive(Clone, Copy, Debug, Deserialize, Enum, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(super) enum Device {
    Desktop,
    Mobile,
}

impl Device {
    pub(super) fn from_directory(directory: &str) -> Option<Self> {
        match directory {
            "desktop" => Some(Self::Desktop),
            "mobile" => Some(Self::Mobile),
            _ => None,
        }
    }

    pub(super) fn directory(self) -> &'static str {
        match self {
            Self::Desktop => "desktop",
            Self::Mobile => "mobile",
        }
    }
}

#[derive(Serialize)]
pub(super) struct Download {
    pub device: Device,
    pub width: u32,
    pub height: u32,
    pub url: String,
}

struct Resolution {
    name: String,
    width: u32,
    height: u32,
}

impl Resolution {
    fn parse(name: &str) -> Option<Self> {
        let (width, height) = name.split_once('x')?;
        let (width, height) = (width.parse().ok()?, height.parse().ok()?);
        (width > 0 && height > 0).then(|| Self {
            name: name.to_owned(),
            width,
            height,
        })
    }

    fn order(&self) -> (u64, u32, u32) {
        (u64::from(self.width) * u64::from(self.height), self.width, self.height)
    }
}

pub(super) enum ImageSource {
    Local(PathBuf),
    Bucket { disk: String, key: String },
}

impl ImageSource {
    pub(super) async fn version(&self) -> laravel::Result<String> {
        let (size, modified) = match self {
            Self::Local(path) => {
                let metadata = tokio::fs::metadata(path).await?;
                (metadata.len(), metadata.modified().ok())
            }
            Self::Bucket { disk, key } => {
                let metadata = storage::disk(disk)?.metadata(key).await?;
                (metadata.size, metadata.last_modified)
            }
        };
        let modified = modified
            .and_then(|time: SystemTime| time.duration_since(UNIX_EPOCH).ok())
            .unwrap_or_default();
        let key = match self {
            Self::Local(path) => path
                .parent()
                .and_then(std::path::Path::file_name)
                .and_then(|name| name.to_str())
                .unwrap_or_default()
                .to_owned(),
            Self::Bucket { disk, key } => format!("{}-{}", disk, key.split('/').nth(1).unwrap_or_default()),
        };
        Ok(format!("{key}-{}-{size}", modified.as_nanos()))
    }

    pub(super) async fn read(self) -> laravel::Result<Vec<u8>> {
        match self {
            Self::Local(path) => Ok(tokio::fs::read(path).await?),
            Self::Bucket { disk, key } => Ok(storage::disk(&disk)?
                .get_with_limit(&key, 32 * 1024 * 1024)
                .await?
                .into()),
        }
    }
}

pub(super) fn bucket_disk() -> Option<String> {
    laravel::config()
        .section::<WallpaperStorage>()
        .disk
        .clone()
        .filter(|disk| !disk.is_empty())
}

fn local_device_path(device: Device) -> PathBuf {
    laravel::config()
        .app
        .public_path(format!("wallpaper/{}", device.directory()))
}

fn local_resolutions(device: Device) -> io::Result<Vec<Resolution>> {
    let entries = match fs::read_dir(local_device_path(device)) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };

    let mut sizes = Vec::new();
    for entry in entries {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if let Some(size) = Resolution::parse(&name)
            && entry.file_type()?.is_dir()
        {
            sizes.push(size);
        }
    }
    sizes.sort_by_key(Resolution::order);
    Ok(sizes)
}

fn is_image_filename(filename: &str) -> bool {
    !filename.contains(['/', '\\', ':', '\0'])
        && filename.rsplit_once('.').is_some_and(|(stem, extension)| {
            !stem.is_empty() && matches!(extension.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg" | "webp")
        })
}

pub(super) async fn filenames(device: Device) -> laravel::Result<BTreeSet<String>> {
    if let Some(disk) = bucket_disk() {
        let keys = bucket_keys(&disk, device).await?;
        return Ok(keys
            .iter()
            .filter_map(|key| {
                let (_, filename) = object_parts(key)?;
                Some(filename.to_owned())
            })
            .collect());
    }
    Ok(laravel::task::spawn_blocking(move || local_filenames(device)).await??)
}

fn local_filenames(device: Device) -> io::Result<BTreeSet<String>> {
    let mut names = BTreeSet::new();
    let directory = local_device_path(device);
    for size in local_resolutions(device)? {
        for entry in fs::read_dir(directory.join(size.name))? {
            let entry = entry?;
            if let Ok(name) = entry.file_name().into_string()
                && is_image_filename(&name)
                && !names.contains(&name)
                && entry.file_type()?.is_file()
            {
                names.insert(name);
            }
        }
    }
    Ok(names)
}

pub(super) async fn downloads(filename: &str) -> laravel::Result<Vec<Download>> {
    if !is_image_filename(filename) {
        return Ok(Vec::new());
    }

    let mut downloads = Vec::new();
    let filename_url = encode_segment(filename);
    let disk = bucket_disk();
    let base = if disk.is_some() {
        "/wallpaper-downloads"
    } else {
        "/wallpaper"
    };
    for device in [Device::Desktop, Device::Mobile] {
        for size in available_sizes(filename, device, disk.as_deref()).await? {
            downloads.push(Download {
                device,
                width: size.width,
                height: size.height,
                url: format!("{base}/{}/{}/{filename_url}", device.directory(), size.name),
            });
        }
    }
    Ok(downloads)
}

pub(super) async fn preview_source(filename: &str, device: Device) -> laravel::Result<Option<ImageSource>> {
    if !is_image_filename(filename) {
        return Ok(None);
    }
    let disk = bucket_disk();
    let size = available_sizes(filename, device, disk.as_deref())
        .await?
        .into_iter()
        .next();
    Ok(size.map(|size| match disk {
        Some(disk) => ImageSource::Bucket {
            disk,
            key: format!("{}/{}/{filename}", device.directory(), size.name),
        },
        None => ImageSource::Local(local_device_path(device).join(size.name).join(filename)),
    }))
}

pub(super) fn download_key(device: Device, resolution: &str, filename: &str) -> Option<String> {
    (Resolution::parse(resolution).is_some() && is_image_filename(filename))
        .then(|| format!("{}/{resolution}/{filename}", device.directory()))
}

async fn available_sizes(filename: &str, device: Device, disk: Option<&str>) -> laravel::Result<Vec<Resolution>> {
    if let Some(disk) = disk {
        let keys = bucket_keys(disk, device).await?;
        let mut sizes: Vec<_> = keys
            .iter()
            .filter_map(|key| {
                let (size, name) = object_parts(key)?;
                (name == filename).then_some(size)
            })
            .collect();
        sizes.sort_by_key(Resolution::order);
        return Ok(sizes);
    }

    let directory = local_device_path(device);
    Ok(local_resolutions(device)?
        .into_iter()
        .filter(|size| directory.join(&size.name).join(filename).is_file())
        .collect())
}

fn object_parts(key: &str) -> Option<(Resolution, &str)> {
    let (_, rest) = key.split_once('/')?;
    let (size, filename) = rest.split_once('/')?;
    is_image_filename(filename).then_some((Resolution::parse(size)?, filename))
}

async fn bucket_keys(disk: &str, device: Device) -> laravel::Result<Vec<String>> {
    let directory = device.directory();
    let key = format!("wallpapers:v1:{disk}:{directory}");
    laravel::cache::store("memory")?
        .remember(&key, 2.minutes(), async || {
            storage::disk(disk)?.all_files(directory).try_collect().await
        })
        .await
}

pub(super) fn encode_segment(filename: &str) -> String {
    use std::fmt::Write;

    let mut encoded = String::new();
    for byte in filename.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(char::from(byte));
        } else {
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}
