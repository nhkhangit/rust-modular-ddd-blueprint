//! Composition Root wiring independent Modular DDD crates via Cargo feature flags.

mod metrics;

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

    app.layer(axum::middleware::from_fn(metrics::record))
        .route("/metrics", get(metrics::scrape))
}

#[tokio::main]
async fn main() {
    let addr: SocketAddr = std::env::var("APP_BIND")
        .unwrap_or_else(|_| "0.0.0.0:8890".to_owned())
        .parse()
        .expect("APP_BIND must be an IP address and port");
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("bind app-server port");
    println!(
        "app-server listening on http://{}",
        listener.local_addr().expect("bound address")
    );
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
    async fn metrics_use_constant_labels_even_for_dynamic_paths() {
        let app = build_app();
        let req = Request::builder()
            .uri("/api/v1/catalog/articles/never-expose-this")
            .body(Body::empty())
            .unwrap();
        let response = app.oneshot(req).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        let text = metrics::scrape().await;
        assert!(text.contains("catalog_request_duration_seconds_bucket"));
        assert!(text.contains("code=\"404\""));
        assert!(!text.contains("never-expose-this"));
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
