use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    for (filename, priority) in [
        ("misty-conifers.png", 90),
        ("abstract-diamond-gradient-red-blue.png", 80),
        ("red-porsche-sunset-reflection.png", 70),
        ("forest-giant-tree.png", 60),
        ("audi-rs6-avant-motel-sunset.png", 50),
        ("lunar-launch-night.png", 40),
        ("golden-toyota-supra-coastal-sunset.png", 30),
        ("thistle-bloom.png", 20),
        ("lamborghini-huracan-sunset-reflection.png", 10),
    ] {
        db::query!(
            tx,
            "UPDATE wallpapers SET featured = TRUE, featured_priority = {priority} WHERE image_file = {filename}"
        )
        .update()
        .await?;
    }

    Ok(())
}
