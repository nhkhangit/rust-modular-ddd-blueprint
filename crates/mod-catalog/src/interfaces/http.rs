use crate::application::service::CatalogService;
use crate::infrastructure::in_memory_repo::InMemoryBlueprintRepo;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use shared_kernel::DomainError;
use std::sync::Arc;

#[derive(Debug, Deserialize)]
pub struct CreateBlueprintRequest {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub domain: String,
}

#[derive(Debug, Serialize)]
struct ErrorBody {
    error: String,
}

fn map_domain_error(err: DomainError) -> Response {
    let status = match &err {
        DomainError::Validation(_) => StatusCode::BAD_REQUEST,
        DomainError::NotFound(_) => StatusCode::NOT_FOUND,
        DomainError::Conflict(_) => StatusCode::CONFLICT,
    };
    (
        status,
        Json(ErrorBody {
            error: err.to_string(),
        }),
    )
        .into_response()
}

async fn list_blueprints(State(svc): State<CatalogService>) -> impl IntoResponse {
    Json(svc.list_blueprints())
}

async fn get_blueprint(State(svc): State<CatalogService>, Path(slug): Path<String>) -> Response {
    match svc.get_blueprint(&slug) {
        Ok(item) => Json(item).into_response(),
        Err(err) => map_domain_error(err),
    }
}

async fn create_blueprint(
    State(svc): State<CatalogService>,
    Json(req): Json<CreateBlueprintRequest>,
) -> Response {
    match svc.publish_blueprint(&req.id, &req.slug, &req.title, &req.domain) {
        Ok(item) => (StatusCode::CREATED, Json(item)).into_response(),
        Err(err) => map_domain_error(err),
    }
}

/// Exposes the self-contained HTTP router for the Catalog Bounded Context.
pub fn router() -> Router {
    let repo = Arc::new(InMemoryBlueprintRepo::seeded());
    let service = CatalogService::new(repo);

    Router::new()
        .route("/articles", get(list_blueprints).post(create_blueprint))
        .route("/articles/:slug", get(get_blueprint))
        .with_state(service)
}
