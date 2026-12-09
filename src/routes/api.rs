use laravel::auth::Authenticate;
use laravel::prelude::*;
use laravel::routing::resource;
use serde_json::json;

use crate::http::guards::ApiKeys;
use crate::http::handlers::api::{assets, folders};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route
        .prefix("/v1")
        .middleware(Authenticate::via::<ApiKeys>())
        .group(|route| {
            resource!(assets::{index, show, store, update, destroy});
            resource!(folders::{index, store});
        });
}
