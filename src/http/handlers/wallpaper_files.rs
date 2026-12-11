use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::PathBuf;

use laravel::prelude::Enum;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Enum, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(super) enum Device {
    Desktop,
    Mobile,
}

impl Device {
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
    path: PathBuf,
}

fn resolutions(device: Device) -> io::Result<Vec<Resolution>> {
    let path = laravel::config()
        .app
        .public_path(format!("wallpaper/{}", device.directory()));
    let entries = match fs::read_dir(path) {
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
        let Some((width, height)) = name.split_once('x') else {
            continue;
        };
        let (Ok(width @ 1..), Ok(height @ 1..)) = (width.parse::<u32>(), height.parse::<u32>()) else {
            continue;
        };
        if entry.file_type()?.is_dir() {
            sizes.push(Resolution {
                name,
                width,
                height,
                path: entry.path(),
            });
        }
    }
    sizes.sort_by_key(|size| (u64::from(size.width) * u64::from(size.height), size.width, size.height));
    Ok(sizes)
}

fn is_image_filename(filename: &str) -> bool {
    !filename.contains(['/', '\\', ':', '\0'])
        && filename.rsplit_once('.').is_some_and(|(stem, extension)| {
            !stem.is_empty() && matches!(extension.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg" | "webp")
        })
}

pub(super) fn filenames(device: Device) -> io::Result<BTreeSet<String>> {
    let mut names = BTreeSet::new();
    for size in resolutions(device)? {
        for entry in fs::read_dir(size.path)? {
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

pub(super) fn downloads(filename: &str) -> io::Result<Vec<Download>> {
    if !is_image_filename(filename) {
        return Ok(Vec::new());
    }

    let mut downloads = Vec::new();
    let filename_url = encode_segment(filename);
    for device in [Device::Desktop, Device::Mobile] {
        for size in resolutions(device)? {
            if size.path.join(filename).is_file() {
                downloads.push(Download {
                    device,
                    width: size.width,
                    height: size.height,
                    url: format!("/wallpaper/{}/{}/{filename_url}", device.directory(), size.name),
                });
            }
        }
    }
    Ok(downloads)
}

pub(super) fn preview_source(filename: &str, device: Device) -> io::Result<Option<PathBuf>> {
    if !is_image_filename(filename) {
        return Ok(None);
    }
    Ok(resolutions(device)?
        .into_iter()
        .map(|size| size.path.join(filename))
        .find(|path| path.is_file()))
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
