use axum::{
    response::IntoResponse,
    Json,
    http::StatusCode,
};
use serde::Serialize;
use crate::commands;
#[derive(Serialize)]
pub struct Response {
    pub success: bool,
    pub message: String,
}

pub async fn run_tests_handler() -> impl IntoResponse {
    // commands::run_tests() es blocking, ejecutarlo en un thread pool
    let result = tokio::task::spawn_blocking(|| commands::run_tests())
        .await
        .unwrap_or(false);
    
    if result {
        (StatusCode::OK, Json(Response { 
            success: true, 
            message: "Tests passed".to_string() 
        }))
    } else {
        (StatusCode::INTERNAL_SERVER_ERROR, Json(Response { 
            success: false, 
            message: "Tests failed".to_string() 
        }))
    }}
