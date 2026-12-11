use laravel::db::AnyConnection;

pub async fn migrate(db: &AnyConnection) -> laravel::Result<()> {
    if !db.schema().has_column("wallpapers", "featured").await? {
        db.query(
            "ALTER TABLE wallpapers
             ADD COLUMN featured BOOLEAN NOT NULL DEFAULT FALSE,
             ADD COLUMN featured_priority INTEGER NOT NULL DEFAULT 0",
        )
        .statement()
        .await?;
    }

    Ok(())
}
