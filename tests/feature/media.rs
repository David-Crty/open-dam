use app::models::{Asset, Derivative, Folder, Organization, Preset, Visibility};
use app::support::delivery::MediaUrls;
use laravel::model::create;
use laravel::testing::prelude::*;
use open_dam_sdk::OpenDam;

/// The path of a delivery URL, to request it from the test app.
fn media_path(url: &str) -> String {
    format!("/media/{}", url.split_once("/media/").unwrap().1)
}

/// Reads the newest rendition of an asset back from storage.
async fn latest_rendition(asset: &Asset) -> laravel::Result<image::DynamicImage> {
    let derivative = Derivative::query()
        .filter(Derivative::asset_id.eq(asset.id))
        .order_by(Derivative::id.desc())
        .first()
        .await?
        .expect("a rendition was stored");
    let bytes = asset.location().await?.disk()?.get(&derivative.path).await?;

    Ok(image::load_from_memory(&bytes).expect("the rendition is an image"))
}

#[laravel::test]
async fn originals_are_delivered_with_long_cache_headers(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    crate::storage().await?;
    let asset = crate::upload(&app, &editor, None).await?;

    app.get(format!("/media/{}.png", asset.public_id))
        .await
        .assert_ok()
        .assert_header("content-type", "image/png")
        .assert_header("cache-control", "public, max-age=31536000, immutable");

    Ok(())
}

#[laravel::test]
async fn transformations_render_once_and_are_cached(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    crate::storage().await?;
    let asset = crate::upload(&app, &editor, None).await?;
    let url = format!("/media/w_100,h_50,c_fill/{}.webp", asset.public_id);

    app.get(&url)
        .await
        .assert_ok()
        .assert_header("content-type", "image/webp");
    let image = latest_rendition(&asset).await?;
    assert_eq!((image.width(), image.height()), (100, 50));

    let count = || Derivative::query().filter(Derivative::asset_id.eq(asset.id)).count();
    let before = count().await?;
    app.get(format!("/media/c_fill,h_50,w_100/{}.webp", asset.public_id))
        .await
        .assert_ok();
    assert_eq!(count().await?, before, "an equivalent URL reuses the cached rendition");

    Ok(())
}

#[laravel::test]
async fn the_url_extension_converts_formats(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    crate::storage().await?;
    let asset = crate::upload(&app, &editor, None).await?;

    app.get(format!("/media/{}.jpg", asset.public_id))
        .await
        .assert_ok()
        .assert_header("content-type", "image/jpeg");

    Ok(())
}

#[laravel::test]
async fn automatic_formats_vary_by_accept_header(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    crate::storage().await?;
    let asset = crate::upload(&app, &editor, None).await?;

    app.get(format!("/media/w_50,f_auto/{}.png", asset.public_id))
        .header("accept", "image/webp,*/*")
        .await
        .assert_ok()
        .assert_header("vary", "Accept");

    Ok(())
}

#[laravel::test]
async fn presets_expand_into_their_transformation(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    crate::storage().await?;
    let asset = crate::upload(&app, &editor, None).await?;
    create!(Preset::factory() {
        name: "tiny",
        transformation: "c_fill,w_20,h_20"
    })
    .await?;

    app.get(format!("/media/t_tiny/{}.png", asset.public_id))
        .await
        .assert_ok();

    let image = latest_rendition(&asset).await?;
    assert_eq!((image.width(), image.height()), (20, 20));
    app.get(format!("/media/t_missing/{}.png", asset.public_id))
        .await
        .assert_bad_request();

    Ok(())
}

#[laravel::test]
async fn presets_come_from_the_assets_organization(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    crate::storage().await?;
    let asset = crate::upload(&app, &editor, None).await?;
    let elsewhere = Organization::factory().create().await?;
    create!(Preset::factory() {
        organization_id: elsewhere.id,
        name: "theirs",
        transformation: "c_fill,w_20,h_20"
    })
    .await?;

    app.get(format!("/media/t_theirs/{}.png", asset.public_id))
        .await
        .assert_bad_request();

    Ok(())
}

#[laravel::test]
async fn invalid_or_unknown_requests_fail_cleanly(app: Application) -> laravel::Result<()> {
    let asset = Asset::factory().create().await?;

    app.get(format!("/media/w_huge/{}.jpg", asset.public_id))
        .await
        .assert_bad_request();
    app.get("/media/nothing-here.jpg").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn trashed_assets_are_not_delivered(app: Application) -> laravel::Result<()> {
    let asset = Asset::factory().trashed().create().await?;

    app.get(format!("/media/{}.jpg", asset.public_id))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn private_assets_need_a_signed_url(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    crate::storage().await?;
    let folder = Folder::factory().private().create().await?;
    let asset = crate::upload(&app, &editor, Some(&folder)).await?;
    let visibility = asset.visibility().await?;

    app.get(format!("/media/{}.png", asset.public_id))
        .await
        .assert_not_found();

    let signed = MediaUrls::of(asset.organization_id)
        .await?
        .asset(&asset.public_id, "png", "w_10", visibility);
    let path = media_path(&signed);
    app.get(&path)
        .await
        .assert_ok()
        .assert_header("cache-control", "private, max-age=86400");

    let tampered = path.replace("w_10", "w_11");
    app.get(&tampered).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn signed_urls_expire(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    crate::storage().await?;
    let folder = Folder::factory().private().create().await?;
    let asset = crate::upload(&app, &editor, Some(&folder)).await?;
    let signed =
        MediaUrls::of(asset.organization_id)
            .await?
            .asset(&asset.public_id, "png", "", asset.visibility().await?);
    let path = media_path(&signed);

    app.travel(3.days());

    app.get(&path).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn root_assets_follow_the_default_visibility(app: Application) -> laravel::Result<()> {
    crate::configure_organization(Organization::DEFAULT_ID, |settings| {
        settings.default_visibility = Visibility::Private;
    })
    .await?;
    let asset = Asset::factory().create().await?;

    app.get(format!("/media/{}.jpg", asset.public_id))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn signed_mode_requires_signatures_except_for_presets(app: Application) -> laravel::Result<()> {
    crate::configure_organization(Organization::DEFAULT_ID, |settings| {
        settings.signed_transformations = true
    })
    .await?;
    let editor = crate::editor().await?;
    crate::storage().await?;
    let asset = crate::upload(&app, &editor, None).await?;
    create!(Preset::factory() {
        name: "tiny",
        transformation: "w_20"
    })
    .await?;

    app.get(format!("/media/w_30/{}.png", asset.public_id))
        .await
        .assert_unauthorized();
    app.get(format!("/media/t_tiny/{}.png", asset.public_id))
        .await
        .assert_ok();
    app.get(format!("/media/{}.png", asset.public_id)).await.assert_ok();

    let signed_with = |secret: &str| {
        let url = OpenDam::new("https://dam.example.com")
            .with_secret(secret)
            .signed_image_url(&asset.public_id, "png", "w_30", None);
        media_path(&url)
    };
    let ours = Organization::find_or_fail(Organization::DEFAULT_ID).await?;
    let theirs = Organization::factory().create().await?;
    app.get(signed_with(&ours.signing_secret)).await.assert_ok();
    app.get(signed_with(&theirs.signing_secret)).await.assert_unauthorized();

    Ok(())
}
