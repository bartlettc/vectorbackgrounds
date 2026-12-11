use laravel::db::Condition;
use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Wallpaper {
    pub id: u64,
    pub image_file: String,
    pub category: String,
    pub palette: String,
    pub description: String,
    #[default]
    pub active: bool,
    #[default]
    pub featured: bool,
    #[default]
    pub featured_priority: i32,
    pub created_at: Timestamp,
}

impl Wallpaper {
    pub fn published() -> Condition {
        Self::active.eq(true)
    }

    pub fn title(&self) -> String {
        self.filename_stem()
            .split(['-', '_', ' '])
            .filter(|word| !word.is_empty())
            .map(|word| {
                let mut letters = word.chars();
                let initial = letters.next().unwrap();
                format!("{}{rest}", initial.to_uppercase(), rest = letters.as_str())
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn filename_stem(&self) -> &str {
        self.image_file
            .rsplit_once('.')
            .map_or(self.image_file.as_str(), |(stem, _)| stem)
    }

    pub async fn find_by_identifier(identifier: &str) -> laravel::Result<Option<Self>> {
        let matching = Self::query()
            .filter(Self::image_file.eq(identifier) | Self::image_file.starts_with(format!("{identifier}.")))
            .order_by(Self::id.asc())
            .get()
            .await?;
        if let Some(wallpaper) = matching
            .into_iter()
            .find(|wallpaper| wallpaper.filename_stem() == identifier)
        {
            return Ok(wallpaper.active.then_some(wallpaper));
        }

        match identifier.parse::<u64>() {
            Ok(id) => Self::query().filter(Self::published() & Self::id.eq(id)).first().await,
            Err(_) => Ok(None),
        }
    }
}
