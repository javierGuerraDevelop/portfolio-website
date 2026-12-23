pub mod cache;
pub mod config;
pub mod contact;
pub mod error;
pub mod github;
pub mod models;
pub mod profile;
pub mod routes;

use std::time::Duration;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderName, HeaderValue, Method};
use axum::routing::{get, post};
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::trace::TraceLayer;

use crate::cache::Clock;
use crate::config::{Config, ConfigError};
use crate::contact::{ContactDelivery, ContactRateLimitConfig, ContactRateLimiter};
use crate::github::GithubService;

const UPSTREAM_TIMEOUT: Duration = Duration::from_secs(15);
const MAX_REQUEST_BODY_BYTES: usize = 64 * 1024;

/// Shared application state injected into Axum handlers.
#[derive(Clone)]
pub struct AppState {
    pub github: GithubService,
    pub contact_delivery: Option<ContactDelivery>,
    pub contact_rate_limiter: ContactRateLimiter,
}

/// Optional dependency overrides used when assembling the Axum router.
#[derive(Default)]
pub struct AppDependencies {
    pub github: Option<GithubService>,
    pub contact_delivery: Option<ContactDelivery>,
    pub contact_rate_limit: Option<ContactRateLimitConfig>,
    pub clock: Option<Clock>,
}

/// Builds the complete Axum router with CORS, security headers, tracing, and routes.
pub fn build_app(config: Config, deps: AppDependencies) -> Result<Router, ConfigError> {
    let clock = deps.clock.unwrap_or_else(Clock::system);
    let http_client = reqwest::Client::builder()
        .timeout(UPSTREAM_TIMEOUT)
        .build()
        .map_err(|err| ConfigError::HttpClient(err.to_string()))?;

    let github = deps.github.unwrap_or_else(|| {
        GithubService::live(
            config.github_username,
            config.github_token,
            http_client.clone(),
            clock.clone(),
        )
    });

    let contact_delivery = deps.contact_delivery.or_else(|| {
        config
            .contact
            .map(|contact_cfg| ContactDelivery::resend(http_client, contact_cfg))
    });

    let rate_limit_cfg = deps.contact_rate_limit.unwrap_or_default();
    let contact_rate_limiter = ContactRateLimiter::new(rate_limit_cfg, clock);

    let allowed_origins = parse_origin_headers(&config.frontend_origins)?;
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(allowed_origins))
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers([CONTENT_TYPE]);

    let state = AppState {
        github,
        contact_delivery,
        contact_rate_limiter,
    };

    let router = Router::new()
        .route("/api/health", get(routes::health))
        .route("/api/profile", get(routes::profile))
        .route("/api/repos", get(routes::repos))
        .route("/api/contact", post(routes::contact))
        .fallback(routes::not_found)
        .method_not_allowed_fallback(routes::not_found)
        .with_state(state)
        .layer(DefaultBodyLimit::max(MAX_REQUEST_BODY_BYTES))
        .layer(cors)
        .layer(SetResponseHeaderLayer::if_not_present(
            HeaderName::from_static("x-content-type-options"),
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            HeaderName::from_static("x-frame-options"),
            HeaderValue::from_static("SAMEORIGIN"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            HeaderName::from_static("referrer-policy"),
            HeaderValue::from_static("no-referrer"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            HeaderName::from_static("x-dns-prefetch-control"),
            HeaderValue::from_static("off"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            HeaderName::from_static("x-download-options"),
            HeaderValue::from_static("noopen"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            HeaderName::from_static("x-permitted-cross-domain-policies"),
            HeaderValue::from_static("none"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            HeaderName::from_static("cross-origin-opener-policy"),
            HeaderValue::from_static("same-origin"),
        ))
        .layer(TraceLayer::new_for_http());

    Ok(router)
}

/// Converts configured frontend origin strings into HTTP header values for CORS.
fn parse_origin_headers(origins: &[String]) -> Result<Vec<HeaderValue>, ConfigError> {
    origins
        .iter()
        .map(|origin| {
            HeaderValue::from_str(origin)
                .map_err(|_| ConfigError::InvalidFields("FRONTEND_ORIGIN".to_owned()))
        })
        .collect()
}
