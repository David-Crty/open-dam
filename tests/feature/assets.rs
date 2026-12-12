use app::actions;
use app::models::{Asset, AssetKind, Derivative, Folder, Organization, Preset, ShareLink};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn editors_upload_images_that_get_analyzed(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    let location = crate::storage().await?;
    let folder = Folder::factory().create().await?;

    let asset = crate::upload(&app, &editor, Some(&folder)).await?;

    assert_eq!(asset.folder_id, Some(folder.id));
    assert_eq!(asset.kind, AssetKind::Image);
    assert_eq!(asset.extension, "png");
    assert_eq!(asset.title, "Summer Campaign");
    assert!(asset.public_id.starts_with("summer-campaign-"));
    assert_eq!((asset.width, asset.height), (Some(640), Some(480)));
    assert!(asset.analyzed_at.is_some());
    assert!(location.disk()?.exists(&asset.path).await?);
    assert!(
        Derivative::query()
            .filter(Derivative::asset_id.eq(asset.id))
            .exists()
            .await?,
        "the library thumbnail is rendered after the upload"
    );

    Ok(())
}

#[laravel::test]
async fn identical_uploads_share_one_stored_file(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    crate::storage().await?;

    let first = crate::upload(&app, &editor, None).await?;
    let second = crate::upload(&app, &editor, None).await?;

    assert_ne!(first.public_id, second.public_id);
    assert_eq!(first.path, second.path);

    Ok(())
}

#[laravel::test]
async fn images_held_in_memory_are_imported_like_uploads(_app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    let location = crate::storage().await?;
    let image = include_bytes!("../../resources/sample-library/white-dog.png");

    let asset = actions::assets::import(image, "white-dog.png", None, &editor, &location).await?;
    let asset = Asset::find_or_fail(asset.id).await?;

    assert_eq!(asset.kind, AssetKind::Image);
    assert_eq!(
        (asset.mime_type.as_str(), asset.extension.as_str()),
        ("image/png", "png")
    );
    assert_eq!(asset.title, "white dog");
    assert_eq!((asset.width, asset.height), (Some(600), Some(800)));
    assert_eq!(asset.metadata["has_alpha"], true);
    assert_eq!(location.disk()?.get(&asset.path).await?.as_ref(), image);

    Ok(())
}

#[laravel::test]
async fn any_file_type_can_be_uploaded(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    crate::storage().await?;

    let response = app
        .post("/assets")
        .acting_as(&editor)
        .header("accept", "application/json")
        .attach(
            "file",
            Attachment::from_data(b"name,total\nAda,42\n".to_vec(), "report.csv"),
        )
        .await;

    response.assert_created();
    assert_eq!(response.json()["kind"], "document");
    assert_eq!(response.json()["extension"], "csv");
    assert_eq!(response.json()["urls"]["thumbnail"], serde_json::Value::Null);

    Ok(())
}

#[laravel::test]
async fn viewers_cannot_upload(app: Application) -> laravel::Result<()> {
    let viewer = crate::viewer().await?;
    crate::storage().await?;

    app.post("/assets")
        .acting_as(&viewer)
        .header("accept", "application/json")
        .attach("file", Attachment::fake_image("photo.png", 10, 10))
        .await
        .assert_forbidden();
    app.assert_database_empty("assets").await;

    Ok(())
}

#[laravel::test]
async fn uploads_over_the_organizations_limit_are_refused(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    crate::storage().await?;
    crate::configure_organization(Organization::DEFAULT_ID, |settings| settings.max_upload_mb = 1).await?;

    app.post("/assets")
        .acting_as(&editor)
        .header("accept", "application/json")
        .attach("file", Attachment::from_data(vec![0; 1024 * 1024 + 1], "large.bin"))
        .await
        .assert_invalid(&["file"]);
    app.assert_database_empty("assets").await;

    Ok(())
}

#[laravel::test]
async fn the_asset_page_shows_details_and_urls(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    let folder = create!(Folder::factory() { name: "Campaigns" }).await?;
    let asset = create!(Asset::factory().in_folder(&folder).tagged(&["summer"]) {
        title: "Beach sunset",
        filename: "beach-sunset.jpg",
        alt_text: "A beach at dusk",
        metadata: json!({ "exif": { "camera_model": "X100V", "iso": "200" } }),
        analyzed_at: laravel::now(),
    })
    .await?;
    create!(Preset::factory() {
        name: "thumbnail",
        transformation: "c_fill,w_300,h_300"
    })
    .await?;
    create!(ShareLink::factory() { name: "For the agency", asset_id: asset.id }).await?;

    let response = app.get(format!("/assets/{}", asset.id)).acting_as(&editor).await;
    crate::export_page_fixture(&response, "default");
    response
        .assert_inertia()
        .component("Assets/Show")
        .equals("asset.public_id", asset.public_id.as_str())
        .equals("path", asset.path.as_str())
        .satisfies("asset.urls.original", |url: String| {
            url.ends_with(&format!("/media/{}.jpg", asset.public_id))
        })
        .equals("presets.data.0.name", "thumbnail")
        .satisfies("presets.data.0.url", |url: String| {
            url.ends_with(&format!("/media/t_thumbnail/{}.jpg", asset.public_id))
        });

    Ok(())
}

#[laravel::test]
async fn the_asset_page_pages_through_preset_links(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    let asset = Asset::factory().create().await?;
    for index in 0..10 {
        create!(Preset::factory() { name: format!("size-{index:02}") }).await?;
    }

    app.get(format!("/assets/{}?presets=2", asset.id))
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("presets.data", 2)
        .equals("presets.data.0.name", "size-08")
        .has_count("preset_names", 10);

    Ok(())
}

#[laravel::test]
async fn the_asset_page_searches_its_preset_links(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    let asset = Asset::factory().create().await?;
    for name in ["card-400", "card-800", "hero-1600"] {
        create!(Preset::factory() { name }).await?;
    }

    app.get(format!("/assets/{}?preset_search=card", asset.id))
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("presets.data", 2)
        .equals("preset_search", "card")
        .has_count("preset_names", 3);

    Ok(())
}

#[laravel::test]
async fn private_assets_get_preset_links_that_work(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    crate::storage().await?;
    let folder = Folder::factory().private().create().await?;
    let asset = crate::upload(&app, &editor, Some(&folder)).await?;
    create!(Preset::factory() { name: "tiny", transformation: "w_10" }).await?;

    let response = app.get(format!("/assets/{}", asset.id)).acting_as(&editor).await;
    crate::export_page_fixture(&response, "private");

    let link = response.assert_inertia().page().props["presets"]["data"][0]["url"]
        .as_str()
        .expect("the page links the preset")
        .to_owned();
    let path = link
        .split_once("/media/")
        .map(|(_, path)| format!("/media/{path}"))
        .unwrap();
    app.get(&path).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn trashed_assets_have_no_page(app: Application) -> laravel::Result<()> {
    let viewer = crate::viewer().await?;
    let asset = Asset::factory().trashed().create().await?;

    app.get(format!("/assets/{}", asset.id))
        .acting_as(&viewer)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn editors_update_details_and_tags(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    let folder = Folder::factory().create().await?;
    let asset = Asset::factory().create().await?;

    app.patch(format!("/assets/{}", asset.id))
        .acting_as(&editor)
        .json(json!({
            "title": "Hero",
            "alt_text": "A beach at dusk",
            "tags": [" Summer ", "beach", "summer"],
            "folder_id": folder.id,
        }))
        .await
        .assert_redirect();

    let asset = Asset::find_or_fail(asset.id).await?;
    assert_eq!(asset.title, "Hero");
    assert_eq!(asset.alt_text.as_deref(), Some("A beach at dusk"));
    assert_eq!(asset.tags.0, ["summer", "beach"]);
    assert_eq!(asset.folder_id, Some(folder.id));

    Ok(())
}

#[laravel::test]
async fn deleting_moves_assets_to_the_trash(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    let asset = Asset::factory().create().await?;

    app.delete(format!("/assets/{}", asset.id))
        .acting_as(&editor)
        .await
        .assert_redirect();

    assert!(Asset::find_or_fail(asset.id).await?.deleted_at.is_some());

    Ok(())
}

#[laravel::test]
async fn several_assets_move_or_trash_together(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    let folder = Folder::factory().create().await?;
    let first = Asset::factory().create().await?;
    let second = Asset::factory().create().await?;
    let ids = json!([first.id, second.id]);

    app.patch("/asset-batch")
        .acting_as(&editor)
        .json(json!({ "ids": ids, "folder_id": folder.id }))
        .await
        .assert_redirect();
    assert_eq!(Asset::query().filter(Asset::folder_id.eq(folder.id)).count().await?, 2);

    app.delete("/asset-batch")
        .acting_as(&editor)
        .json(json!({ "ids": ids }))
        .await
        .assert_redirect();
    assert_eq!(Asset::query().filter(Asset::is_trashed()).count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn signed_urls_are_built_for_transformations(app: Application) -> laravel::Result<()> {
    let viewer = crate::viewer().await?;
    let asset = Asset::factory().create().await?;

    app.post(format!("/assets/{}/urls", asset.id))
        .acting_as(&viewer)
        .json(json!({ "transformation": "h_100,w_200,c_fill", "extension": "webp" }))
        .await
        .assert_ok()
        .assert_json_path("transformation", "c_fill,w_200,h_100")
        .assert_json_path_where("url", |url: String| {
            url.ends_with(&format!("/media/c_fill,w_200,h_100/{}.webp", asset.public_id))
        });

    app.post(format!("/assets/{}/urls", asset.id))
        .acting_as(&viewer)
        .json(json!({ "transformation": "w_nope" }))
        .await
        .assert_unprocessable();

    Ok(())
}

#[laravel::test]
async fn files_other_than_images_have_a_page_without_transformations(app: Application) -> laravel::Result<()> {
    let viewer = crate::viewer().await?;
    let asset = create!(Asset::factory() {
        title: "Brand guidelines",
        filename: "brand-guidelines.pdf",
        kind: AssetKind::Document,
        mime_type: "application/pdf",
        extension: "pdf",
        width: None::<u32>,
        height: None::<u32>,
        analyzed_at: laravel::now(),
    })
    .await?;

    let response = app.get(format!("/assets/{}", asset.id)).acting_as(&viewer).await;

    response
        .assert_inertia()
        .equals("asset.transformable", false)
        .equals("asset.urls.thumbnail", serde_json::Value::Null);
    crate::export_page_fixture(&response, "document");

    Ok(())
}
