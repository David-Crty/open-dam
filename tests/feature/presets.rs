use app::models::{Derivative, Preset};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn editors_create_presets_in_canonical_form(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;

    app.post("/presets")
        .acting_as(&editor)
        .form([("name", "Card"), ("transformation", "h_200,w_300,c_fill")])
        .await
        .assert_redirect_to("/presets");

    app.assert_database_has(
        "presets",
        json!({ "name": "card", "transformation": "c_fill,w_300,h_200" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn invalid_transformations_are_rejected(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    create!(Preset::factory() {
        name: "base",
        transformation: "w_10"
    })
    .await?;

    for transformation in ["w_nope", "t_base", ""] {
        app.post("/presets")
            .acting_as(&editor)
            .from("/presets")
            .form([("name", "broken"), ("transformation", transformation)])
            .await
            .assert_redirect_back_with_errors(&["transformation"]);
    }

    Ok(())
}

#[laravel::test]
async fn viewers_cannot_manage_presets(app: Application) -> laravel::Result<()> {
    let viewer = crate::viewer().await?;

    app.post("/presets")
        .acting_as(&viewer)
        .form([("name", "card"), ("transformation", "w_10")])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn changing_a_preset_drops_its_cached_renditions(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    crate::storage().await?;
    let asset = crate::upload(&app, &editor, None).await?;
    let preset = create!(Preset::factory() {
        name: "tiny",
        transformation: "w_20"
    })
    .await?;
    app.get(format!("/media/t_tiny/{}.png", asset.public_id))
        .await
        .assert_ok();
    let cached = || {
        Derivative::query()
            .filter(Derivative::transformation.eq("t_tiny"))
            .exists()
    };
    assert!(cached().await?);

    app.put(format!("/presets/{}", preset.id))
        .acting_as(&editor)
        .form([("name", "tiny"), ("transformation", "w_30")])
        .await
        .assert_redirect();

    assert!(!cached().await?);

    Ok(())
}

#[laravel::test]
async fn the_presets_page_is_paginated(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    for index in 0..30 {
        create!(Preset::factory() { name: format!("size-{index:02}") }).await?;
    }

    app.get("/presets?page=2")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("presets.data", 6)
        .equals("presets.total", 30)
        .equals("presets.data.0.name", "size-24");

    Ok(())
}

#[laravel::test]
async fn the_presets_page_searches_names_descriptions_and_parameters(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    create!(Preset::factory() { name: "card", transformation: "c_fill,w_400,h_300", description: "Product cards" })
        .await?;
    create!(Preset::factory() { name: "hero", transformation: "c_fill,w_1600,h_900" }).await?;
    create!(Preset::factory() { name: "avatar", transformation: "c_fill,w_96,h_96,e_grayscale" }).await?;

    for (search, found) in [("HERO", "hero"), ("product", "card"), ("grayscale", "avatar")] {
        app.get(format!("/presets?q={search}"))
            .acting_as(&editor)
            .await
            .assert_inertia()
            .has_count("presets.data", 1)
            .equals("presets.data.0.name", found)
            .equals("filters.q", search);
    }
    app.get("/presets?q=50%25")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("presets.data", 0);

    Ok(())
}

#[laravel::test]
async fn the_presets_page_lists_presets_and_sample_images(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    create!(Preset::factory() {
        name: "thumbnail",
        transformation: "c_fill,w_300,h_300",
        description: "Square thumbnail"
    })
    .await?;
    create!(Preset::factory() {
        name: "hero",
        transformation: "c_fill,w_1600,h_600"
    })
    .await?;
    app::models::Asset::factory().count(2).create().await?;

    let response = app.get("/presets").acting_as(&editor).await;

    response
        .assert_inertia()
        .component("Presets/Index")
        .has_count("presets.data", 2)
        .has_count("samples", 2);
    crate::export_page_fixture(&response, "default");

    Ok(())
}
