use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};
use open_dam_sdk::{InvalidSource, InvalidTransformation};

use crate::http::middleware::{HandleInertiaRequests, ensure_installed, set_current_organization};
use crate::models::{Role, User};
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_providers(|providers| {
            providers.add(spatie_permission::service_provider::<User, Role>());
        })
        .with_config(|config, _| {
            config.section_mut::<spatie_permission::PermissionConfig>().teams = true;
        })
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
        .with_errors(|errors, _| {
            errors.status::<InvalidTransformation>(422).status::<InvalidSource>(422);
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(set_current_organization)
                    .append(inertia::middleware(HandleInertiaRequests))
                    .append(ensure_installed);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
