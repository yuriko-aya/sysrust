use axum::{
    extract::Request,
    http::{StatusCode, HeaderMap},
    middleware::Next,
    response::{IntoResponse, Response},
};

use crate::config;

pub async fn auth_middleware(
    headers: HeaderMap,
    request: Request,
    next: Next,
) -> Result<Response, Response> {
    // Skip auth for health check
    if request.uri().path() == "/health" {
        return Ok(next.run(request).await);
    }

    let auth_header = headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok());

    match auth_header {
        Some(header) if header.starts_with("Bearer ") => {
            let token = &header[7..]; // Skip "Bearer "
            if token == config::get_token() {
                Ok(next.run(request).await)
            } else {
                Err((StatusCode::UNAUTHORIZED, "Invalid token").into_response())
            }
        }
        _ => Err((StatusCode::UNAUTHORIZED, "Missing or invalid Authorization header").into_response()),
    }
}
