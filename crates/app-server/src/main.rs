//! Composition Root wiring independent Modular DDD crates via Cargo feature flags.

use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;
use shared_kernel::ModuleDescriptor;
use std::net::SocketAddr;

#[derive(Debug, Serialize)]
struct HealthResponse {
    status: &'static str,
    enabled_modules: usize,
}

fn enabled_modules() -> Vec<ModuleDescriptor> {
    vec![
        #[cfg(feature = "catalog")]
        mod_catalog::DESCRIPTOR,
    ]
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        enabled_modules: enabled_modules().len(),
    })
}

async fn list_modules() -> Json<Vec<ModuleDescriptor>> {
    Json(enabled_modules())
}

/// Builds the Axum router dynamically from enabled Cargo features.
pub fn build_app() -> Router {
    #[allow(unused_mut)]
    let mut app = Router::new()
        .route("/health", get(health))
        .route("/modules", get(list_modules));

    #[cfg(feature = "catalog")]
    {
        app = app.nest("/api/v1/catalog", mod_catalog::interfaces::http::router());
    }

    app
}

#[tokio::main]
async fn main() {
    let addr = SocketAddr::from(([0, 0, 0, 0], 8890));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("bind app-server port");
    println!("app-server listening on http://{addr}");
    axum::serve(listener, build_app())
        .await
        .expect("serve axum");
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    #[tokio::test]
    async fn health_endpoint_reports_active_modules() {
        let app = build_app();
        let res = app
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(res.status(), StatusCode::OK);
    }

    #[cfg(feature = "catalog")]
    #[tokio::test]
    async fn catalog_articles_returns_seeded_entries() {
        let app = build_app();
        let res = app
            .oneshot(
                Request::builder()
                    .uri("/api/v1/catalog/articles")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(res.status(), StatusCode::OK);
    }
}
