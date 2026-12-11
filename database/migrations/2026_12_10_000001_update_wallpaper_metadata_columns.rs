use laravel::db::AnyConnection;

pub async fn migrate(db: &AnyConnection) -> laravel::Result<()> {
    db.query(
        "ALTER TABLE wallpapers
         ADD COLUMN created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
         ADD COLUMN active BOOLEAN NOT NULL DEFAULT TRUE,
         DROP COLUMN suggested_filename",
    )
    .statement()
    .await?;

    Ok(())
}
