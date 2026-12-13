use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::LimitUploads;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{
    api_keys, asset_batches, asset_restorations, asset_urls, assets, current_organization, dynamic_image_urls,
    dynamic_images, folder_paths, folders, instance_settings, invitation_acceptances, invitations, library, members,
    organization_settings, organizations, parsed_transformations, passwords, presets, profile, roles, sessions, setup,
    share_links, share_unlocks, shared, shared_downloads, signing_secrets, storage_locations, trash,
};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/setup", setup::create);
        route.post("/setup", setup::store);
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/invitations/{token}", invitation_acceptances::create);
        route.post("/invitations/{token}", invitation_acceptances::store);
    });

    route.get("/s/{token}", shared::show);
    route.post("/s/{token}/unlock", share_unlocks::store);
    route.get("/s/{token}/assets/{asset}/download", shared_downloads::show);

    route.middleware(Authenticate).group(|route| {
        route.redirect("/", "/library");
        route.delete("/logout", sessions::destroy);
        route.put("/current-organization", current_organization::update);

        route.get("/library", library::index);
        resource!(folders::{store, update, destroy});
        route.post("/folder-paths", folder_paths::store);
        resource!(assets::{show, update, destroy});
        route.post("/assets", assets::store).middleware(LimitUploads::none());
        route.post("/assets/{asset}/urls", asset_urls::store);
        route.patch("/asset-batch", asset_batches::update);
        route.delete("/asset-batch", asset_batches::destroy);

        route.get("/trash", trash::index);
        route.delete("/trash/{asset}", trash::destroy);
        route.post("/trash/{asset}/restore", asset_restorations::store);

        resource!(presets::{index, store, update, destroy});
        route.post("/parsed-transformations", parsed_transformations::store);
        route.get("/dynamic-images", dynamic_images::index);
        route.post("/dynamic-images/urls", dynamic_image_urls::store);
        resource!(share_links::{index, store, destroy});

        route.prefix("/settings").group(|route| {
            route.redirect("/", "/settings/profile");
            resource!(profile::{show, update}).single();
            route.put("/password", passwords::update);
            resource!(api_keys::{index, store, destroy});
            route.get("/members", members::index);
            route.patch("/members/{user}", members::update);
            route.delete("/members/{user}", members::destroy);
            resource!(invitations::{store, destroy});
            resource!(storage_locations::{index, store, update, destroy});
            route.get("/general", organization_settings::show);
            route.put("/general", organization_settings::update);
            route.post("/signing-secret", signing_secrets::store);
            resource!(organizations::{index, store, update, destroy});
            route.get("/roles", roles::index);
            route.post("/roles", roles::store);
            route.put("/roles/{role}", roles::update);
            route.delete("/roles/{role}", roles::destroy);
            route.get("/instance", instance_settings::show);
            route.put("/instance", instance_settings::update);
        });
    });

    route.fallback(async || laravel::abort(404));
}
