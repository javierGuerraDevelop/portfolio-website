use std::net::SocketAddr;

use axum::Json;
use axum::body::Bytes;
use axum::extract::rejection::BytesRejection;
use axum::extract::{ConnectInfo, State};
use axum::http::{Extensions, HeaderMap};
use serde_json::Value;
use tracing::error;

use crate::AppState;
use crate::error::{ApiError, SuccessEnvelope};
use crate::models::{HealthStatus, Profile, Repository, parse_and_validate_contact};
use crate::profile::default_profile;

/// Handles `GET /api/health`.
pub async fn health() -> Json<SuccessEnvelope<HealthStatus>> {
    Json(SuccessEnvelope::new(HealthStatus {
        status: "ok".to_owned(),
    }))
}

/// Handles `GET /api/profile`.
pub async fn profile() -> Json<SuccessEnvelope<Profile>> {
    Json(SuccessEnvelope::new(default_profile()))
}

/// Handles `GET /api/repos`.
pub async fn repos(
    State(state): State<AppState>,
) -> Result<Json<SuccessEnvelope<Vec<Repository>>>, ApiError> {
    let result = state.github.list_pinned_repos().await?;
    Ok(Json(SuccessEnvelope::with_message(
        result.repos,
        result.message,
    )))
}

/// Handles `POST /api/contact`.
pub async fn contact(
    State(state): State<AppState>,
    headers: HeaderMap,
    extensions: Extensions,
    body: Result<Bytes, BytesRejection>,
) -> Result<Json<SuccessEnvelope<Option<()>>>, ApiError> {
    let client_ip = extract_client_ip(&headers, &extensions);
    if !state.contact_rate_limiter.allow(&client_ip) {
        return Err(ApiError::TooManyRequests(
            "Too many requests. Please try again later.".to_owned(),
        ));
    }

    let raw_body = body.map_err(|_| ApiError::BadRequest("Invalid request".to_owned()))?;
    let parsed_json: Value = serde_json::from_slice(&raw_body)
        .map_err(|_| ApiError::BadRequest("Invalid request".to_owned()))?;

    let message = parse_and_validate_contact(&parsed_json).map_err(|fields| {
        ApiError::BadRequest(format!("Invalid contact request: {}", fields.join(", ")))
    })?;

    if message
        .website
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty())
    {
        return Ok(Json(SuccessEnvelope::new(None)));
    }

    let Some(delivery) = &state.contact_delivery else {
        return Err(ApiError::Internal(
            "Contact delivery is not configured".to_owned(),
        ));
    };

    if let Err(err) = delivery.send(message).await {
        error!(error = %err, "contact delivery failed");
        return Err(ApiError::Internal("Failed to send the message".to_owned()));
    }

    Ok(Json(SuccessEnvelope::new(None)))
}

/// Fallback handler returning a JSON 404 envelope for unknown routes.
pub async fn not_found() -> ApiError {
    ApiError::NotFound("Not found".to_owned())
}

/// Resolves client IP from reverse-proxy headers with peer socket fallback.
fn extract_client_ip(headers: &HeaderMap, extensions: &Extensions) -> String {
    if let Some(forwarded) = headers
        .get("x-forwarded-for")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(',').next())
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        return forwarded.to_owned();
    }

    if let Some(real_ip) = headers
        .get("x-real-ip")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        return real_ip.to_owned();
    }

    if let Some(ConnectInfo(addr)) = extensions.get::<ConnectInfo<SocketAddr>>() {
        return addr.ip().to_string();
    }

    "unknown".to_owned()
}
