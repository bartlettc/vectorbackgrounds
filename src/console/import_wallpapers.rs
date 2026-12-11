use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use laravel::console::{Console, command};
use laravel::db::{self, values};
use serde::Deserialize;

#[derive(Deserialize)]
struct WallpaperMetadata {
    image_file: String,
    category: String,
    palette: String,
    description: String,
}

/// Import wallpaper metadata from a folder of JSON files.
#[command("wallpapers:import")]
async fn import_wallpapers(
    /// Folder containing the wallpaper JSON files.
    #[arg(default_value = "public/wallpaper/json")]
    directory: PathBuf,
    /// Validate the files without writing to the database.
    #[arg(long)]
    dry_run: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let mut files = Vec::new();
    for entry in fs::read_dir(&directory)
        .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", directory.display())))?
    {
        let entry = entry?;
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("json")) && entry.file_type()?.is_file() {
            files.push(path);
        }
    }
    if files.is_empty() {
        return Err(invalid_metadata(&directory, "no JSON files found").into());
    }

    files.sort();
    let mut wallpapers = files
        .iter()
        .map(|file| read_metadata(file))
        .collect::<io::Result<Vec<_>>>()?;
    wallpapers.sort_by(|left, right| left.image_file.cmp(&right.image_file));
    for pair in wallpapers.windows(2) {
        if pair[0].image_file == pair[1].image_file {
            return Err(invalid_metadata(&directory, format!("duplicate image_file {:?}", pair[0].image_file)).into());
        }
    }

    if dry_run {
        console.info(format!("Validated {} wallpaper JSON files.", wallpapers.len()));
        return Ok(());
    }

    db::transaction(async |_| {
        for batch in wallpapers.chunks(250) {
            let rows: Vec<_> = batch
                .iter()
                .map(|wallpaper| {
                    values! {
                        image_file: wallpaper.image_file.as_str(),
                        category: wallpaper.category.as_str(),
                        palette: wallpaper.palette.as_str(),
                        description: wallpaper.description.as_str(),
                    }
                })
                .collect();

            db::table("wallpapers")
                .upsert(rows, ["image_file"], ["category", "palette", "description"])
                .await?;
        }
        Ok(())
    })
    .await?;

    console.success(format!("Imported {} wallpaper records.", wallpapers.len()));
    Ok(())
}

fn read_metadata(path: &Path) -> io::Result<WallpaperMetadata> {
    let json = fs::read_to_string(path)
        .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", path.display())))?;
    let json = json.strip_prefix('\u{feff}').unwrap_or(&json);
    let wallpaper: WallpaperMetadata = serde_json::from_str(json).map_err(|error| invalid_metadata(path, error))?;

    for (field, value) in [
        ("image_file", wallpaper.image_file.as_str()),
        ("category", wallpaper.category.as_str()),
        ("palette", wallpaper.palette.as_str()),
    ] {
        if value.trim().is_empty() || value.chars().count() > 255 {
            return Err(invalid_metadata(
                path,
                format!("{field} must contain 1 to 255 characters"),
            ));
        }
    }
    let image_file = wallpaper.image_file.as_str();
    if image_file != image_file.trim()
        || image_file.contains(['/', '\\', ':', '\0'])
        || matches!(image_file, "." | "..")
    {
        return Err(invalid_metadata(
            path,
            "image_file must be a filename without a directory",
        ));
    }
    if wallpaper.description.trim().is_empty() || wallpaper.description.len() > u16::MAX as usize {
        return Err(invalid_metadata(
            path,
            "description must be nonempty and fit in 65,535 UTF-8 bytes",
        ));
    }
    Ok(wallpaper)
}

fn invalid_metadata(path: &Path, message: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("{}: {message}", path.display()))
}
