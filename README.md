<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

## About Laravel

Laravel for Rust is a full-stack web framework built for ambitious applications. We believe building software should be a productive, rewarding experience from day one. Laravel gives you everything you need out of the box by handling the foundational pieces of modern web development, such as:

- [Simple, fast routing engine](https://laravel.com/rust/docs/routing).
- Modern frontends in React or Vue with [Inertia](https://laravel.com/rust/docs/inertia).
- Expressive [request validation](https://laravel.com/rust/docs/validation).
- Multiple back-ends for [session](https://laravel.com/rust/docs/session) and [cache](https://laravel.com/rust/docs/cache) storage.
- Expressive, intuitive [database ORM](https://laravel.com/rust/docs/models).
- Database agnostic [schema migrations](https://laravel.com/rust/docs/migrations).
- [Robust background job processing](https://laravel.com/rust/docs/queues).
- [Concurrent task management](https://laravel.com/rust/docs/tasks).
- [Durable, fault-tolerant workflows](https://laravel.com/rust/docs/workflows).
- [Real-time event broadcasting](https://laravel.com/rust/docs/broadcasting).

Laravel is accessible, powerful, and provides tools required for large, robust applications.

## Importing wallpaper metadata

Run these commands from the project root. The importer reads `public/wallpaper/json` by default and writes to the app's configured database.

```sh
cargo run -- wallpapers:import --dry-run
cargo run -- migrate
cargo run -- wallpapers:import
```

Pass a folder path after `wallpapers:import` to use a different batch. Each JSON file supplies the image filename, category, palette, and description. The importer adds or updates rows by `image_file` and keeps rows whose files are absent from the batch.

New rows default to `active = true` and get a `created_at` timestamp when first imported. Existing rows get the migration timestamp when those columns are added. Reimports preserve both values.

For an initial production load, apply the migrations on the server and restore a data-only dump into its empty `wallpapers` table. Replace `LOCAL_DB` and `LIVE_DB` with the database names, and supply MySQL connection options as needed.

```sh
mysqldump --no-create-info --complete-insert --skip-triggers --skip-add-locks --skip-disable-keys --single-transaction --set-gtid-purged=OFF --no-tablespaces --result-file=wallpapers.sql LOCAL_DB wallpapers
mysql LIVE_DB -e "source wallpapers.sql"
```

For later batches, run the deployed app's `wallpapers:import` command with the folder path to apply the same filename-based updates.

The public gallery shuffles wallpapers on a fresh visit and keeps that order when paging through the results. Imports preserve the `wallpapers.featured` and `wallpapers.featured_priority` fields for future use.

## Wallpaper images in Cloudflare R2

Set `WALLPAPER_DISK=s3` in the app environment to serve images from a private R2 bucket. Use `AWS_BUCKET`, `AWS_ENDPOINT`, `AWS_DEFAULT_REGION=auto`, `AWS_USE_PATH_STYLE_ENDPOINT=true`, and the `AWS_ACCESS_KEY_ID` and `AWS_SECRET_ACCESS_KEY` from a bucket-scoped Object Read only token. Use the S3 endpoint shown in Cloudflare. Leaving `WALLPAPER_DISK` empty serves images from `public/wallpaper`.

Upload image objects under `desktop/<width>x<height>/<filename>` and `mobile/<width>x<height>/<filename>` at the bucket root. The app caches the object list for two minutes, generates JPEG previews on demand, and streams original downloads from the private bucket. The metadata importer continues to read local JSON files.

## Learning Laravel

Laravel for Rust has extensive and thorough [documentation](https://laravel.com/rust/docs), making it a breeze to get started with the framework. If you're new to Laravel for Rust, start with the [installation guide](https://laravel.com/rust/docs/installation).

## Code of Conduct

In order to ensure that the Laravel community is welcoming to all, please review and abide by the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security Vulnerabilities

Please review [our security policy](https://github.com/laravel/rust/security/policy) on how to report security vulnerabilities.

## License

Laravel for Rust is open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).
