use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{
    api_keys, asset_batches, asset_restorations, asset_urls, assets, folders, invitation_acceptances, invitations,
    library, passwords, presets, profile, sessions, setup, share_links, share_unlocks, shared, shared_downloads,
    storage_locations, trash, users,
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

        route.get("/library", library::index);
        resource!(folders::{store, update, destroy});
        resource!(assets::{show, update, destroy});
        route.post("/assets", assets::store);
        route.post("/assets/{asset}/urls", asset_urls::store);
        route.patch("/asset-batch", asset_batches::update);
        route.delete("/asset-batch", asset_batches::destroy);

        route.get("/trash", trash::index);
        route.delete("/trash/{asset}", trash::destroy);
        route.post("/trash/{asset}/restore", asset_restorations::store);

        resource!(presets::{index, store, update, destroy});
        resource!(share_links::{index, store, destroy});

        route.prefix("/settings").group(|route| {
            route.redirect("/", "/settings/profile");
            resource!(profile::{show, update}).single();
            route.put("/password", passwords::update);
            resource!(api_keys::{index, store, destroy});
            resource!(users::{index, update, destroy});
            resource!(invitations::{store, destroy});
            resource!(storage_locations::{index, store, update, destroy});
        });
    });

    route.fallback(async || laravel::abort(404));
}
