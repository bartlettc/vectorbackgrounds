use app::models::Wallpaper;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_gallery_keeps_the_same_shuffle_across_pages(app: Application) -> laravel::Result<()> {
    for index in 0..20 {
        let filename = format!("gallery-shuffle-{index}.png");
        let category = if index % 2 == 0 { "People" } else { "Vehicles" };
        create!(Wallpaper {
            image_file: filename,
            category: category,
            palette: "Blue",
            description: "A wallpaper for testing pagination.",
            featured: (index % 3 == 0),
        })
        .await?;
    }

    let first = app.get("/").await.assert_inertia();
    let shuffle = first.prop("shuffle").and_then(serde_json::Value::as_str).unwrap();
    let first_again = app.get(format!("/?shuffle={shuffle}")).await.assert_inertia();
    let second = app.get(format!("/?page=2&shuffle={shuffle}")).await.assert_inertia();
    let fresh = app.get("/").await.assert_inertia();

    assert_eq!(first.prop("wallpapers.data"), first_again.prop("wallpapers.data"));
    assert_ne!(first.prop("shuffle"), fresh.prop("shuffle"));
    let ids: std::collections::BTreeSet<_> = [&first, &second]
        .into_iter()
        .flat_map(|page| page.prop("wallpapers.data").unwrap().as_array().unwrap())
        .map(|card| card["id"].as_u64().unwrap())
        .collect();
    assert_eq!(ids.len(), 20);

    Ok(())
}

#[laravel::test]
async fn the_gallery_searches_and_filters_active_wallpapers(app: Application) -> laravel::Result<()> {
    let forest = create!(Wallpaper {
        image_file: "gallery-test-woodland.png",
        category: "Nature",
        palette: "Green",
        description: "Fog among the pines.",
    })
    .await?;
    create!(Wallpaper {
        image_file: "gallery-test-hidden.png",
        category: "Nature",
        palette: "Green",
        description: "Fog over a lake.",
        active: false,
    })
    .await?;
    create!(Wallpaper {
        image_file: "gallery-test-ship.png",
        category: "Space",
        palette: "Blue",
        description: "A spaceship in blue fog.",
    })
    .await?;

    app.get("/")
        .await
        .assert_inertia()
        .component("Wallpapers/Index")
        .equals("wallpapers.total", 2);
    app.get("/?category=Nature&q=fog+pines")
        .await
        .assert_inertia()
        .equals("wallpapers.total", 1)
        .equals("wallpapers.data.0.id", forest.id)
        .equals("wallpapers.data.0.title", "Gallery Test Woodland");
    app.get("/?q=%25").await.assert_inertia().equals("wallpapers.total", 0);

    Ok(())
}

#[laravel::test]
async fn wallpaper_pages_use_extensionless_filenames(app: Application) -> laravel::Result<()> {
    let wallpaper = create!(Wallpaper {
        image_file: "forest glade.v2.PNG",
        category: "Nature",
        palette: "Green",
        description: "A glade with ferns.",
    })
    .await?;
    let url = "/wallpapers/forest%20glade.v2";

    app.get("/")
        .await
        .assert_inertia()
        .equals("wallpapers.data.0.url", url)
        .equals("wallpapers.data.0.preview_url", format!("{url}/preview/desktop"));
    app.get(url)
        .await
        .assert_inertia()
        .component("Wallpapers/Show")
        .equals("wallpaper.id", wallpaper.id);
    app.get(format!("/wallpapers/{}?device=mobile&shuffle=abc", wallpaper.id))
        .await
        .assert_redirect_to(format!("{url}?device=mobile&shuffle=abc"));

    Ok(())
}

#[laravel::test]
async fn unpublished_wallpapers_have_no_public_detail_or_preview(app: Application) -> laravel::Result<()> {
    let wallpaper = create!(Wallpaper {
        image_file: "gallery-test-private.png",
        category: "Abstract",
        palette: "Blue",
        description: "A blue background.",
        active: false,
    })
    .await?;
    let url = format!("/wallpapers/{}", wallpaper.id);

    app.get(&url).await.assert_not_found();
    app.get(format!("{url}/preview/desktop")).await.assert_not_found();
    app.get("/wallpapers/gallery-test-private").await.assert_not_found();
    app.get("/wallpapers/gallery-test-private/preview/desktop")
        .await
        .assert_not_found();

    Ok(())
}
