use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

use portfolio_backend::cache::Clock;
use portfolio_backend::config::Config;
use portfolio_backend::contact::{ContactDelivery, ContactDeliveryError, ContactRateLimitConfig};
use portfolio_backend::github::{
    GithubService, GithubServiceOptions, GithubTransport, STALE_RESULTS_MESSAGE, UpstreamResponse,
    load_default_fixture_repos,
};
use portfolio_backend::models::{ContactRequest, Profile, Repository};
use portfolio_backend::{AppDependencies, build_app};

/// Builds a default test configuration allowing `http://localhost:5173`.
fn test_config() -> Config {
    Config {
        port: 8080,
        frontend_origins: vec!["http://localhost:5173".to_owned()],
        github_username: "test-user".to_owned(),
        github_token: None,
        contact: None,
    }
}

/// Builds a test Axum router with default config and optional dependency overrides.
fn make_app(deps: AppDependencies) -> Router {
    build_app(test_config(), deps).expect("test app must build")
}

/// Sends a request through the router and returns status, headers, and parsed JSON body.
async fn send_json(
    app: &Router,
    request: Request<Body>,
) -> (StatusCode, axum::http::HeaderMap, Value) {
    let response = app
        .clone()
        .oneshot(request)
        .await
        .expect("router oneshot must succeed");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body collection must succeed")
        .to_bytes();
    let body: Value = serde_json::from_slice(&bytes).expect("response must be valid json");
    (status, headers, body)
}

/// Creates a recording contact delivery fake returning all delivered messages.
fn recording_delivery() -> (ContactDelivery, Arc<Mutex<Vec<ContactRequest>>>) {
    let sent = Arc::new(Mutex::new(Vec::new()));
    let sent_clone = Arc::clone(&sent);
    let delivery = ContactDelivery::from_fn(move |message| {
        let sent = Arc::clone(&sent_clone);
        async move {
            sent.lock().expect("lock should succeed").push(message);
            Ok(())
        }
    });
    (delivery, sent)
}

/// Builds a valid contact JSON payload for integration tests.
fn valid_contact_payload() -> Value {
    json!({
        "name": "Jane Doe",
        "email": "jane@example.com",
        "subject": "Hello",
        "message": "Hi there"
    })
}

/// Builds a GraphQL response containing a single pinned repository node.
fn single_repo_graphql_response() -> UpstreamResponse {
    UpstreamResponse {
        status: 200,
        headers: HashMap::new(),
        body: json!({
            "data": {
                "user": {
                    "pinnedItems": {
                        "nodes": [{
                            "databaseId": 1,
                            "name": "alpha",
                            "nameWithOwner": "demo/alpha",
                            "description": "Demo repository",
                            "url": "https://github.com/demo/alpha",
                            "homepageUrl": null,
                            "primaryLanguage": { "name": "TypeScript" },
                            "stargazerCount": 3,
                            "forkCount": 1,
                            "watchers": { "totalCount": 3 },
                            "issues": { "totalCount": 0 },
                            "repositoryTopics": { "nodes": [{ "topic": { "name": "demo" } }] },
                            "createdAt": "2024-01-01T00:00:00Z",
                            "updatedAt": "2024-06-01T00:00:00Z",
                            "pushedAt": "2024-06-01T00:00:00Z",
                            "isFork": false,
                            "isArchived": false
                        }]
                    }
                }
            }
        })
        .to_string(),
    }
}

/// Builds a `GithubService` backed by a scripted queue of upstream responses.
fn scripted_github_service(
    responses: Vec<Result<UpstreamResponse, String>>,
    ttl_ms: i64,
    clock: Clock,
) -> GithubService {
    let queue = Arc::new(Mutex::new(VecDeque::from(responses)));
    let transport = GithubTransport::from_fn(move |_| {
        let queue = Arc::clone(&queue);
        async move {
            queue
                .lock()
                .expect("queue lock")
                .pop_front()
                .unwrap_or_else(|| Err("unexpected call".to_owned()))
        }
    });

    GithubService::new(GithubServiceOptions {
        username: "test-user".to_owned(),
        ttl_ms,
        clock,
        transport: Some(transport),
        load_fixtures: Arc::new(load_default_fixture_repos),
    })
}

#[tokio::test]
async fn get_health_returns_envelope_and_security_headers() {
    let app = make_app(AppDependencies::default());
    let req = Request::builder()
        .method(Method::GET)
        .uri("/api/health")
        .body(Body::empty())
        .expect("request");

    let (status, headers, body) = send_json(&app, req).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({ "success": true, "data": { "status": "ok" } }));
    assert!(body.get("message").is_none());
    assert_eq!(
        headers
            .get("x-content-type-options")
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    assert_eq!(
        headers.get("x-frame-options").and_then(|v| v.to_str().ok()),
        Some("SAMEORIGIN")
    );
    assert_eq!(
        headers.get("referrer-policy").and_then(|v| v.to_str().ok()),
        Some("no-referrer")
    );
}

#[tokio::test]
async fn get_profile_returns_camel_case_profile_contract() {
    let app = make_app(AppDependencies::default());
    let req = Request::builder()
        .method(Method::GET)
        .uri("/api/profile")
        .body(Body::empty())
        .expect("request");

    let (status, _, body) = send_json(&app, req).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["success"], json!(true));
    assert!(body.get("message").is_none());

    let data = body.get("data").expect("data field").clone();
    assert!(data.get("shortBio").is_some());
    assert!(data.get("socialLinks").is_some());

    let parsed: Profile = serde_json::from_value(data).expect("must match Profile schema");
    assert_eq!(parsed.name, "Javier Guerra");
    assert_eq!(parsed.title, "Systems Software Engineer");
    assert!(parsed.bio.contains("C++"));
    assert!(parsed.bio.contains("Rust"));
    assert!(!parsed.bio.contains("Golang"));
    assert!(!parsed.skills.is_empty());
    assert_eq!(parsed.social_links.len(), 2);
}

#[tokio::test]
async fn get_repos_serves_fixtures_when_token_is_unset() {
    let app = make_app(AppDependencies::default());
    let req = Request::builder()
        .method(Method::GET)
        .uri("/api/repos")
        .body(Body::empty())
        .expect("request");

    let (status, _, body) = send_json(&app, req).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["success"], json!(true));
    assert!(body.get("message").is_none());
    let repos: Vec<Repository> =
        serde_json::from_value(body["data"].clone()).expect("repos must parse");
    assert_eq!(repos.len(), 3);
    assert_eq!(body["data"][0]["homepage"], Value::Null);
    assert_eq!(body["data"][1]["description"], Value::Null);
}

#[tokio::test]
async fn get_repos_returns_normal_and_stale_responses() {
    let now = Arc::new(AtomicI64::new(1_000_000));
    let now_clone = Arc::clone(&now);
    let github = scripted_github_service(
        vec![
            Ok(single_repo_graphql_response()),
            Err("upstream down".to_owned()),
        ],
        500,
        Clock::from_fn(move || now_clone.load(Ordering::SeqCst)),
    );
    let app = make_app(AppDependencies {
        github: Some(github),
        ..AppDependencies::default()
    });

    let first_req = Request::builder()
        .method(Method::GET)
        .uri("/api/repos")
        .body(Body::empty())
        .expect("request");
    let (status, _, body) = send_json(&app, first_req).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["success"], json!(true));
    assert!(body.get("message").is_none());
    assert_eq!(body["data"][0]["full_name"], json!("demo/alpha"));
    assert_eq!(
        body["data"][0]["clone_url"],
        json!("https://github.com/demo/alpha.git")
    );
    assert_eq!(body["data"][0]["homepage"], Value::Null);

    now.fetch_add(501, Ordering::SeqCst);

    let second_req = Request::builder()
        .method(Method::GET)
        .uri("/api/repos")
        .body(Body::empty())
        .expect("request");
    let (status, _, body) = send_json(&app, second_req).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["success"], json!(true));
    assert_eq!(body["message"], json!(STALE_RESULTS_MESSAGE));
    assert_eq!(body["data"].as_array().map(Vec::len), Some(1));
}

#[tokio::test]
async fn get_repos_maps_rate_limit_to_429_and_upstream_failure_to_502() {
    let rate_limited_github = scripted_github_service(
        vec![Ok(UpstreamResponse {
            status: 429,
            headers: HashMap::new(),
            body: String::new(),
        })],
        500,
        Clock::system(),
    );
    let app_429 = make_app(AppDependencies {
        github: Some(rate_limited_github),
        ..AppDependencies::default()
    });

    let req = Request::builder()
        .method(Method::GET)
        .uri("/api/repos")
        .body(Body::empty())
        .expect("request");
    let (status, _, body) = send_json(&app_429, req).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(
        body,
        json!({ "success": false, "error": "GitHub rate limit exceeded" })
    );

    let failing_github = scripted_github_service(
        vec![Err("network failure".to_owned())],
        500,
        Clock::system(),
    );
    let app_502 = make_app(AppDependencies {
        github: Some(failing_github),
        ..AppDependencies::default()
    });

    let req = Request::builder()
        .method(Method::GET)
        .uri("/api/repos")
        .body(Body::empty())
        .expect("request");
    let (status, _, body) = send_json(&app_502, req).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert_eq!(
        body,
        json!({ "success": false, "error": "GitHub is currently unavailable" })
    );
}

#[tokio::test]
async fn post_contact_delivers_valid_message_and_trims_fields() {
    let (delivery, sent) = recording_delivery();
    let app = make_app(AppDependencies {
        contact_delivery: Some(delivery),
        ..AppDependencies::default()
    });

    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/contact")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "name": "  Jane Doe  ",
                "email": "jane@example.com",
                "subject": "",
                "message": "  Hi there  "
            })
            .to_string(),
        ))
        .expect("request");

    let (status, _, body) = send_json(&app, req).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({ "success": true, "data": null }));
    assert_eq!(body.get("data"), Some(&Value::Null));

    let delivered = sent.lock().expect("lock");
    assert_eq!(delivered.len(), 1);
    assert_eq!(delivered[0].name, "Jane Doe");
    assert_eq!(delivered[0].email, "jane@example.com");
    assert_eq!(delivered[0].subject, "");
    assert_eq!(delivered[0].message, "Hi there");
}

#[tokio::test]
async fn post_contact_rejects_invalid_input_and_does_not_deliver() {
    let (delivery, sent) = recording_delivery();
    let app = make_app(AppDependencies {
        contact_delivery: Some(delivery),
        ..AppDependencies::default()
    });

    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/contact")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({ "name": "", "email": "nope", "subject": "", "message": "" }).to_string(),
        ))
        .expect("request");

    let (status, _, body) = send_json(&app, req).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["success"], json!(false));
    let error = body["error"].as_str().expect("error text");
    assert!(error.starts_with("Invalid contact request:"));
    assert!(error.contains("name"));
    assert!(error.contains("email"));
    assert!(error.contains("message"));
    assert!(sent.lock().expect("lock").is_empty());
}

#[tokio::test]
async fn post_contact_silently_accepts_filled_honeypot() {
    let (delivery, sent) = recording_delivery();
    let app = make_app(AppDependencies {
        contact_delivery: Some(delivery),
        ..AppDependencies::default()
    });

    let mut payload = valid_contact_payload();
    payload["website"] = json!("http://spam.example");

    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/contact")
        .header("content-type", "application/json")
        .body(Body::from(payload.to_string()))
        .expect("request");

    let (status, _, body) = send_json(&app, req).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({ "success": true, "data": null }));
    assert!(sent.lock().expect("lock").is_empty());
}

#[tokio::test]
async fn post_contact_returns_500_when_unconfigured_or_provider_fails() {
    let unconfigured_app = make_app(AppDependencies::default());
    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/contact")
        .header("content-type", "application/json")
        .body(Body::from(valid_contact_payload().to_string()))
        .expect("request");
    let (status, _, body) = send_json(&unconfigured_app, req).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        body,
        json!({ "success": false, "error": "Contact delivery is not configured" })
    );

    let failing_delivery =
        ContactDelivery::from_fn(|_| async { Err(ContactDeliveryError::Rejected(500)) });
    let failing_app = make_app(AppDependencies {
        contact_delivery: Some(failing_delivery),
        ..AppDependencies::default()
    });
    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/contact")
        .header("content-type", "application/json")
        .body(Body::from(valid_contact_payload().to_string()))
        .expect("request");
    let (status, _, body) = send_json(&failing_app, req).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        body,
        json!({ "success": false, "error": "Failed to send the message" })
    );
}

#[tokio::test]
async fn post_contact_rate_limits_repeated_submissions_per_ip() {
    let (delivery, sent) = recording_delivery();
    let app = make_app(AppDependencies {
        contact_delivery: Some(delivery),
        contact_rate_limit: Some(ContactRateLimitConfig {
            max_requests: 2,
            window_ms: 60_000,
        }),
        ..AppDependencies::default()
    });

    for _ in 0..2 {
        let req = Request::builder()
            .method(Method::POST)
            .uri("/api/contact")
            .header("content-type", "application/json")
            .header("x-forwarded-for", "203.0.113.10, 10.0.0.1")
            .body(Body::from(valid_contact_payload().to_string()))
            .expect("request");
        let (status, _, _) = send_json(&app, req).await;
        assert_eq!(status, StatusCode::OK);
    }

    let blocked_req = Request::builder()
        .method(Method::POST)
        .uri("/api/contact")
        .header("content-type", "application/json")
        .header("x-forwarded-for", "203.0.113.10, 10.0.0.1")
        .body(Body::from(valid_contact_payload().to_string()))
        .expect("request");
    let (status, _, body) = send_json(&app, blocked_req).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(
        body,
        json!({ "success": false, "error": "Too many requests. Please try again later." })
    );
    assert_eq!(sent.lock().expect("lock").len(), 2);

    let other_ip_req = Request::builder()
        .method(Method::POST)
        .uri("/api/contact")
        .header("content-type", "application/json")
        .header("x-real-ip", "198.51.100.7")
        .body(Body::from(valid_contact_payload().to_string()))
        .expect("request");
    let (status, _, _) = send_json(&app, other_ip_req).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sent.lock().expect("lock").len(), 3);
}

#[tokio::test]
async fn post_contact_returns_error_envelope_for_malformed_json() {
    let (delivery, _) = recording_delivery();
    let app = make_app(AppDependencies {
        contact_delivery: Some(delivery),
        ..AppDependencies::default()
    });

    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/contact")
        .header("content-type", "application/json")
        .body(Body::from(r#"{"name":"#))
        .expect("request");

    let (status, _, body) = send_json(&app, req).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        body,
        json!({ "success": false, "error": "Invalid request" })
    );
}

#[tokio::test]
async fn unknown_routes_return_404_error_envelope() {
    let app = make_app(AppDependencies::default());
    let req = Request::builder()
        .method(Method::GET)
        .uri("/api/does-not-exist")
        .body(Body::empty())
        .expect("request");

    let (status, _, body) = send_json(&app, req).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({ "success": false, "error": "Not found" }));
}

#[tokio::test]
async fn cors_allows_configured_origins_and_preflight_and_rejects_unknown_origins() {
    let app = make_app(AppDependencies::default());

    let allowed_req = Request::builder()
        .method(Method::GET)
        .uri("/api/health")
        .header("origin", "http://localhost:5173")
        .body(Body::empty())
        .expect("request");
    let (status, headers, _) = send_json(&app, allowed_req).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers
            .get("access-control-allow-origin")
            .and_then(|v| v.to_str().ok()),
        Some("http://localhost:5173")
    );

    let disallowed_req = Request::builder()
        .method(Method::GET)
        .uri("/api/health")
        .header("origin", "https://evil.example")
        .body(Body::empty())
        .expect("request");
    let (status, headers, _) = send_json(&app, disallowed_req).await;
    assert_eq!(status, StatusCode::OK);
    assert!(headers.get("access-control-allow-origin").is_none());

    let preflight_req = Request::builder()
        .method(Method::OPTIONS)
        .uri("/api/repos")
        .header("origin", "http://localhost:5173")
        .header("access-control-request-method", "GET")
        .header("access-control-request-headers", "content-type")
        .body(Body::empty())
        .expect("request");
    let preflight_resp = app
        .clone()
        .oneshot(preflight_req)
        .await
        .expect("preflight must succeed");
    assert_eq!(preflight_resp.status(), StatusCode::OK);
    assert_eq!(
        preflight_resp
            .headers()
            .get("access-control-allow-origin")
            .and_then(|v| v.to_str().ok()),
        Some("http://localhost:5173")
    );
    let allow_headers = preflight_resp
        .headers()
        .get("access-control-allow-headers")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_ascii_lowercase();
    assert!(allow_headers.contains("content-type"));

    let post_preflight_req = Request::builder()
        .method(Method::OPTIONS)
        .uri("/api/contact")
        .header("origin", "http://localhost:5173")
        .header("access-control-request-method", "POST")
        .header("access-control-request-headers", "content-type")
        .body(Body::empty())
        .expect("request");
    let post_preflight_resp = app
        .clone()
        .oneshot(post_preflight_req)
        .await
        .expect("post preflight must succeed");
    assert_eq!(post_preflight_resp.status(), StatusCode::OK);
    assert_eq!(
        post_preflight_resp
            .headers()
            .get("access-control-allow-origin")
            .and_then(|v| v.to_str().ok()),
        Some("http://localhost:5173")
    );
}
