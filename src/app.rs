use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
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
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, config| {
            if let Ok(render_host) = std::env::var("RENDER_EXTERNAL_HOSTNAME") {
                let mut trusted_hosts = vec![render_host];

                if let Ok(app_url) = url::Url::parse(&config.app.url)
                    && let Some(host) = app_url.host_str()
                {
                    let host = host.to_owned();
                    if !trusted_hosts.contains(&host) {
                        trusted_hosts.push(host);
                    }
                }

                middleware.trust_hosts(trusted_hosts);
            }

            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
