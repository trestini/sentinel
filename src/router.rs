use crate::{features::flags::handlers::*, infra::metrics::init_metrics, state::AppState};
use axum::{
    Router,
    extract::State,
    routing::{get, patch, post},
};

pub fn setup_router(app_state: AppState) -> Router {
    let metrics_handler = init_metrics();

    Router::new()
        .route("/health", get(health_check))
        .route("/flag", post(create_flag))
        .route("/flag/{key}", get(get_flag))
        .route("/flag/{key}/rules", patch(update_rules))
        .route("/flag/{key}/toggle", patch(toggle_flag))
        .route("/flag/{key}/check", post(check_flag))
        .route(
            "/metrics",
            get(move || std::future::ready(metrics_handler.render())),
        )
        .with_state(app_state)
}

async fn health_check(State(_state): State<AppState>) -> &'static str {
    "OK"
}
