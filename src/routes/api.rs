use laravel::auth::Authenticate;
use laravel::http::middleware::LimitUploads;
use laravel::prelude::*;
use laravel::routing::resource;
use serde_json::json;

use crate::http::guards::ApiKeys;
use crate::http::handlers::api::{assets, folders};
use crate::http::handlers::dynamic_image_urls;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route
        .prefix("/v1")
        .middleware(Authenticate::via::<ApiKeys>())
        .group(|route| {
            route.post("/assets", assets::store).middleware(LimitUploads::none());
            resource!(assets::{index, show, update, destroy});
            resource!(folders::{index, store});
            route.post("/dynamic-images", dynamic_image_urls::store);
        });
}
