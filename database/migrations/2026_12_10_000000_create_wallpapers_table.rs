use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("wallpapers", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.id();
            table.string("image_file").collation("utf8mb4_bin").unique();
            table.string("category");
            table.string("palette");
            table.text("description");
            table.string("suggested_filename");
        })
        .await
}
