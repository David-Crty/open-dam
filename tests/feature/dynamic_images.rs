use std::io::Cursor;

use app::actions::dynamic_images;
use app::models::{DynamicRendition, InstanceSettings, Organization, Preset, StorageLocation};
use app::support::delivery::MediaUrls;
use laravel::config::filesystems::LocalDisk;
use laravel::http::client;
use laravel::model::{create, update};
use laravel::storage;
use laravel::testing::prelude::*;
use open_dam_sdk::{FetchRequest, Source};
use serde_json::Value;

/// Turns Dynamic Image Transformation on for the server and the default organization, reading local
/// sources from a fresh directory.
async fn enable() -> laravel::Result<()> {
    let root = std::env::temp_dir()
        .join("open-dam-tests")
        .join(laravel::str::random(16));
    crate::configure_instance(|settings| {
        settings.dynamic_images = true;
        settings.dynamic_local_root = root.to_string_lossy().into_owned();
    })
    .await?;

    crate::configure_organization(Organization::DEFAULT_ID, |settings| settings.dynamic_images = true).await
}

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    image::RgbImage::from_pixel(width, height, image::Rgb([200, 80, 40]))
        .write_to(&mut Cursor::new(&mut bytes), image::ImageFormat::Png)
        .unwrap();
    bytes
}

/// Puts a 640×480 PNG at `products/shoe.png` in the local source directory.
async fn local_image() -> laravel::Result<()> {
    storage::build(LocalDisk::new(InstanceSettings::current().await?.dynamic_local_root))?
        .put("products/shoe.png", png(640, 480))
        .await
}

/// Asks for the signed URLs of a source, returning the transformed and the untouched one as paths.
async fn urls(app: &Application, body: Value) -> laravel::Result<(String, String)> {
    let editor = crate::editor().await?;
    let response = app.post("/dynamic-images/urls").acting_as(&editor).json(body).await;
    response.assert_ok();
    let json = response.json();
    let path = |key: &str| {
        let url = json[key].as_str().unwrap();
        format!("/media/{}", url.split_once("/media/").unwrap().1)
    };

    Ok((path("url"), path("original")))
}

async fn saved_image(rendition: &DynamicRendition) -> laravel::Result<image::DynamicImage> {
    let location = StorageLocation::find_or_fail(rendition.storage_location_id).await?;
    let bytes = location.disk()?.get(&rendition.path).await?;

    Ok(image::load_from_memory(&bytes).expect("the output is an image"))
}

#[laravel::test]
async fn local_images_are_transformed_once_and_saved(app: Application) -> laravel::Result<()> {
    enable().await?;
    let location = crate::storage().await?;
    local_image().await?;

    let (url, _) = urls(
        &app,
        json!({ "source": "local", "path": "products/shoe.png", "transformation": "h_50,w_100,c_fill" }),
    )
    .await?;
    assert!(url.starts_with("/media/s--"));
    assert!(url.contains("/fetch/c_fill,w_100,h_50/"));

    app.get(&url)
        .await
        .assert_ok()
        .assert_header("content-type", "image/png")
        .assert_header("cache-control", "public, max-age=31536000, immutable");
    app.get(&url).await.assert_ok();

    let renditions = DynamicRendition::query().get().await?;
    assert_eq!(renditions.len(), 1, "the second request reads the saved output");
    let rendition = &renditions[0];
    assert_eq!(rendition.storage_location_id, location.id);
    assert!(rendition.path.starts_with("dynamic/"));
    assert_eq!(rendition.transformation, "c_fill,w_100,h_50");
    let image = saved_image(rendition).await?;
    assert_eq!((image.width(), image.height()), (100, 50));

    Ok(())
}

#[laravel::test]
async fn a_fixed_format_names_the_url_and_the_output(app: Application) -> laravel::Result<()> {
    enable().await?;
    crate::storage().await?;
    local_image().await?;

    let (url, _) = urls(
        &app,
        json!({ "source": "local", "path": "products/shoe.png", "transformation": "w_100,f_webp" }),
    )
    .await?;

    assert!(url.ends_with(".webp"));
    app.get(&url)
        .await
        .assert_ok()
        .assert_header("content-type", "image/webp");

    Ok(())
}

#[laravel::test]
async fn untouched_sources_pass_through_without_being_saved(app: Application) -> laravel::Result<()> {
    enable().await?;
    crate::storage().await?;
    local_image().await?;

    let (_, original) = urls(&app, json!({ "source": "local", "path": "products/shoe.png" })).await?;

    app.get(&original)
        .await
        .assert_ok()
        .assert_header("content-type", "image/png");
    assert_eq!(DynamicRendition::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn presets_come_from_the_organization_that_built_the_url(app: Application) -> laravel::Result<()> {
    enable().await?;
    crate::storage().await?;
    local_image().await?;
    create!(Preset::factory() {
        name: "tiny",
        transformation: "c_fill,w_20,h_20"
    })
    .await?;

    let (url, _) = urls(
        &app,
        json!({ "source": "local", "path": "products/shoe.png", "transformation": "t_tiny" }),
    )
    .await?;
    app.get(&url).await.assert_ok();

    let rendition = DynamicRendition::query().first().await?.unwrap();
    let image = saved_image(&rendition).await?;
    assert_eq!((image.width(), image.height()), (20, 20));

    Ok(())
}

#[laravel::test]
async fn storage_locations_are_read_with_their_saved_connection(app: Application) -> laravel::Result<()> {
    enable().await?;
    let location = crate::storage().await?;
    location.disk()?.put("brand/logo.png", png(400, 400)).await?;

    let (url, _) = urls(
        &app,
        json!({ "source": "storage", "location_id": location.id, "path": "brand/logo.png", "transformation": "w_100" }),
    )
    .await?;
    app.get(&url).await.assert_ok();

    let rendition = DynamicRendition::query().first().await?.unwrap();
    assert!(
        rendition
            .source
            .contains(&format!(r#""type":"storage","location":{}"#, location.id))
    );
    let image = saved_image(&rendition).await?;
    assert_eq!((image.width(), image.height()), (100, 100));

    Ok(())
}

#[laravel::test]
async fn other_organizations_storage_is_out_of_reach(app: Application) -> laravel::Result<()> {
    enable().await?;
    let editor = crate::editor().await?;
    crate::storage().await?;
    let elsewhere = Organization::factory().create().await?;
    let theirs = create!(StorageLocation::factory() { organization_id: elsewhere.id }).await?;
    theirs.disk()?.put("secret.png", png(10, 10)).await?;

    app.post("/dynamic-images/urls")
        .acting_as(&editor)
        .json(json!({ "source": "storage", "location_id": theirs.id, "path": "secret.png" }))
        .await
        .assert_not_found();

    let request = FetchRequest {
        organization: Organization::DEFAULT_ID,
        source: Source::Storage {
            location: theirs.id,
            path: "secret.png".to_owned(),
        },
    };
    let signed = MediaUrls::of(request.organization).await?.fetch(&request, "w_10", None);
    app.get(format!("/media/{}", signed.split_once("/media/").unwrap().1))
        .await
        .assert_not_found();

    for (body, field) in [
        (json!({ "source": "storage", "path": "a.png" }), "location_id"),
        (json!({ "source": "storage", "location_id": theirs.id }), "path"),
    ] {
        app.post("/dynamic-images/urls")
            .acting_as(&editor)
            .json(body)
            .await
            .assert_invalid(&[field]);
    }

    Ok(())
}

#[laravel::test]
async fn fetch_urls_only_work_signed(app: Application) -> laravel::Result<()> {
    enable().await?;
    crate::storage().await?;
    local_image().await?;
    let (url, _) = urls(
        &app,
        json!({ "source": "local", "path": "products/shoe.png", "transformation": "w_100" }),
    )
    .await?;
    let (_, unsigned) = url.split_once("/fetch/").unwrap();

    app.get(format!("/media/fetch/{unsigned}")).await.assert_unauthorized();
    app.get(url.replace("w_100", "w_900")).await.assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn public_urls_are_fetched(app: Application) -> laravel::Result<()> {
    enable().await?;
    crate::storage().await?;
    let http = client::fake()
        .with("203.0.113.10/hero.png", client::response().body(png(300, 200)))
        .with(
            "203.0.113.10/moved.png",
            client::response().status(302).header("location", "http://127.0.0.1/"),
        );

    let (url, _) = urls(
        &app,
        json!({ "source": "url", "url": "http://203.0.113.10/hero.png", "transformation": "w_150" }),
    )
    .await?;
    app.get(&url).await.assert_ok();
    let rendition = DynamicRendition::query().first().await?.unwrap();
    let image = saved_image(&rendition).await?;
    assert_eq!((image.width(), image.height()), (150, 100));

    let (moved, _) = urls(
        &app,
        json!({ "source": "url", "url": "http://203.0.113.10/moved.png", "transformation": "w_150" }),
    )
    .await?;
    app.get(&moved).await.assert_status(502);
    http.assert_sent_count(2);

    Ok(())
}

#[laravel::test]
async fn private_addresses_are_never_fetched(app: Application) -> laravel::Result<()> {
    enable().await?;
    let editor = crate::editor().await?;
    crate::storage().await?;
    let http = client::fake();

    for address in [
        "http://127.0.0.1/a.png",
        "http://169.254.169.254/latest/meta-data/",
        "http://[::1]/a.png",
        "http://localhost:8000/media/hero.png",
    ] {
        let response = app
            .post("/dynamic-images/urls")
            .acting_as(&editor)
            .json(json!({ "source": "url", "url": address, "transformation": "w_10" }))
            .await;
        response.assert_forbidden();
        assert!(
            response.json()["message"]
                .as_str()
                .unwrap()
                .contains("localhost and private networks")
        );

        let request = FetchRequest {
            organization: 1,
            source: Source::Url {
                url: address.to_owned(),
            },
        };
        let signed = MediaUrls::of(request.organization).await?.fetch(&request, "w_10", None);
        app.get(format!("/media/{}", signed.split_once("/media/").unwrap().1))
            .await
            .assert_forbidden();
    }
    http.assert_sent_count(0);

    Ok(())
}

#[laravel::test]
async fn development_can_allow_private_urls(app: Application) -> laravel::Result<()> {
    enable().await?;
    crate::configure_instance(|settings| settings.dynamic_allow_private_urls = true).await?;
    crate::storage().await?;
    let http = client::fake().with("127.0.0.1:8000/media/hero.png", client::response().body(png(300, 200)));

    let (url, _) = urls(
        &app,
        json!({ "source": "url", "url": "http://127.0.0.1:8000/media/hero.png", "transformation": "w_150" }),
    )
    .await?;

    app.get(&url).await.assert_ok();
    http.assert_sent_count(1);

    Ok(())
}

#[laravel::test]
async fn missing_sources_are_not_found(app: Application) -> laravel::Result<()> {
    enable().await?;
    crate::storage().await?;

    let (url, _) = urls(
        &app,
        json!({ "source": "local", "path": "products/nope.png", "transformation": "w_10" }),
    )
    .await?;

    app.get(&url).await.assert_not_found();
    assert_eq!(DynamicRendition::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn sources_are_checked_before_urls_are_signed(app: Application) -> laravel::Result<()> {
    enable().await?;
    let editor = crate::editor().await?;

    app.post("/dynamic-images/urls")
        .acting_as(&editor)
        .json(json!({ "source": "s3", "key": "a.png" }))
        .await
        .assert_invalid(&["bucket"]);
    app.post("/dynamic-images/urls")
        .acting_as(&editor)
        .json(json!({ "source": "url", "url": "ftp://example.com/a.png" }))
        .await
        .assert_invalid(&["url"]);
    for (body, message) in [
        (
            json!({ "source": "local", "path": "../.env" }),
            "The path is relative, without empty, \".\", or \"..\" segments.",
        ),
        (
            json!({ "source": "s3", "bucket": "Not_A_Bucket", "key": "a.png" }),
            "That isn't a valid S3 bucket name.",
        ),
    ] {
        app.post("/dynamic-images/urls")
            .acting_as(&editor)
            .json(body)
            .await
            .assert_unprocessable()
            .assert_json_path("message", message);
    }

    let response = app
        .post("/dynamic-images/urls")
        .acting_as(&editor)
        .json(json!({ "source": "s3", "bucket": "photos", "key": "summer/beach.jpg", "region": "eu-west-1" }))
        .await;
    response.assert_ok().assert_json_path(
        "request",
        json!({
            "organization": 1,
            "type": "s3",
            "bucket": "photos",
            "key": "summer/beach.jpg",
            "region": "eu-west-1",
        }),
    );

    Ok(())
}

#[laravel::test]
async fn viewers_cannot_build_fetch_urls(app: Application) -> laravel::Result<()> {
    enable().await?;
    let viewer = crate::viewer().await?;

    app.post("/dynamic-images/urls")
        .acting_as(&viewer)
        .json(json!({ "source": "local", "path": "a.png" }))
        .await
        .assert_forbidden();
    app.get("/dynamic-images").acting_as(&viewer).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn api_keys_build_fetch_urls(app: Application) -> laravel::Result<()> {
    enable().await?;
    let editor = crate::editor().await?;
    let token = crate::api::key_for(&editor).await?;

    app.post("/api/v1/dynamic-images")
        .token(&token)
        .json(json!({ "source": "url", "url": "https://203.0.113.10/hero.jpg", "transformation": "w_400,f_avif" }))
        .await
        .assert_ok()
        .assert_json_path("transformation", "w_400,f_avif")
        .assert_json_path_where("url", |url: String| {
            url.contains("/fetch/w_400,f_avif/") && url.ends_with(".avif")
        });

    Ok(())
}

#[laravel::test]
async fn the_feature_is_off_unless_enabled(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;

    app.post("/dynamic-images/urls")
        .acting_as(&editor)
        .json(json!({ "source": "url", "url": "https://cdn.example.com/hero.jpg" }))
        .await
        .assert_not_found();
    app.get("/media/s--abc--/fetch/w_10/eyJvcmdhbml6YXRpb24iOjF9.png")
        .await
        .assert_not_found();

    let response = app.get("/dynamic-images").acting_as(&editor).await;
    response
        .assert_inertia()
        .component("DynamicImages/Index")
        .equals("enabled", false);
    crate::export_page_fixture(&response, "disabled");

    Ok(())
}

#[laravel::test]
async fn organizations_turn_the_feature_on_once_the_instance_allows_it(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    crate::storage().await?;
    enable().await?;
    local_image().await?;
    let (url, _) = urls(
        &app,
        json!({ "source": "local", "path": "products/shoe.png", "transformation": "w_10" }),
    )
    .await?;

    crate::configure_organization(Organization::DEFAULT_ID, |settings| settings.dynamic_images = false).await?;
    app.get(&url).await.assert_not_found();
    app.get("/dynamic-images")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals("enabled", false)
        .equals("allowed", true);

    crate::configure_organization(Organization::DEFAULT_ID, |settings| settings.dynamic_images = true).await?;
    crate::configure_instance(|settings| settings.dynamic_images = false).await?;
    app.get(&url).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_page_offers_the_organizations_presets(app: Application) -> laravel::Result<()> {
    enable().await?;
    let editor = crate::editor().await?;
    create!(Preset::factory() { name: "thumbnail" }).await?;

    create!(StorageLocation::factory() { name: "Website" }).await?;
    create!(StorageLocation::factory() { name: "Website archive" }).await?;

    let response = app.get("/dynamic-images").acting_as(&editor).await;

    response
        .assert_inertia()
        .component("DynamicImages/Index")
        .equals("enabled", true)
        .has_count("presets", 1)
        .equals("locations.0.name", "Website")
        .equals("locations.0.description", "Local disk");
    crate::export_page_fixture(&response, "default");

    Ok(())
}

#[laravel::test]
async fn outputs_nobody_requested_lately_are_purged(app: Application) -> laravel::Result<()> {
    enable().await?;
    let location = crate::storage().await?;
    local_image().await?;
    for width in [100, 200] {
        let (url, _) = urls(
            &app,
            json!({ "source": "local", "path": "products/shoe.png", "transformation": format!("w_{width}") }),
        )
        .await?;
        app.get(&url).await.assert_ok();
    }
    let stale = DynamicRendition::first_where(DynamicRendition::transformation.eq("w_100"))
        .await?
        .unwrap();
    let long_ago = laravel::now().timestamp() - (31 * 24).hours();
    update!(DynamicRendition::query().filter(DynamicRendition::id.eq(stale.id)) { last_used_at: long_ago }).await?;

    assert_eq!(dynamic_images::purge_unused().await?, 1);

    assert!(location.disk()?.missing(&stale.path).await?);
    assert_eq!(DynamicRendition::query().count().await?, 1);

    Ok(())
}
