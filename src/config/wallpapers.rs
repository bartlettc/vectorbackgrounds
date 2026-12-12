use laravel::config::Section;

#[derive(Clone, Section)]
pub struct WallpaperStorage {
    #[env("WALLPAPER_DISK")]
    pub disk: Option<String>,
}
