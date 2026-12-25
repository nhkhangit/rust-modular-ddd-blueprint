//! Use route templates so customer-supplied slugs cannot create new labels.
use axum::extract::{MatchedPath, Request};
use axum::middleware::Next;
use axum::response::Response;
use prometheus::{
    register_histogram_vec, register_int_counter_vec, HistogramVec, IntCounterVec, TextEncoder,
};
use std::sync::LazyLock;
use std::time::Instant;

static TOTAL: LazyLock<IntCounterVec> = LazyLock::new(|| {
    register_int_counter_vec!(
        "catalog_requests_total",
        "Completed requests by stable route template and response code.",
        &["route", "code"]
    )
    .expect("unique counter name")
});

static LATENCY: LazyLock<HistogramVec> = LazyLock::new(|| {
    register_histogram_vec!(
        "catalog_request_duration_seconds",
        "Time to produce the HTTP response, excluding network transfer.",
        &["route"],
        vec![0.00001, 0.00005, 0.0001, 0.0005, 0.001, 0.005, 0.01, 0.05, 0.1, 0.25, 0.5, 1.0, 5.0]
    )
    .expect("unique histogram name")
});

pub async fn record(request: Request, next: Next) -> Response {
    let route = request.extensions().get::<MatchedPath>().cloned();
    let start = Instant::now();
    let response = next.run(request).await;
    let path = route.as_ref().map_or("unmatched", MatchedPath::as_str);
    LATENCY
        .with_label_values(&[path])
        .observe(start.elapsed().as_secs_f64());
    TOTAL
        .with_label_values(&[path, response.status().as_str()])
        .inc();
    response
}

pub async fn scrape() -> String {
    TextEncoder::new()
        .encode_to_string(&prometheus::gather())
        .expect("encode metrics")
}
