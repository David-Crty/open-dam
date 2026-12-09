use laravel::prelude::*;

use crate::http::handlers::media;

/// Asset delivery, outside the `web` group so responses carry no session cookie and can be cached.
pub fn routes(route: &mut Router) {
    route.get("/media/{*path}", media::show);
}
