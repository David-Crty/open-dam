use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::LimitUploads;
use laravel::{Application, inertia, model};

use crate::config::dam::Dam;
use crate::http::middleware::{HandleInertiaRequests, ensure_installed};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .routes(routes::media::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, config| {
            let max_upload_mb = config.section::<Dam>().max_upload_mb;
            middleware.append(LimitUploads::megabytes(
                usize::try_from(max_upload_mb).unwrap_or(usize::MAX),
            ));
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(ensure_installed);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
