use std::collections::HashMap;
use std::fs;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, USER_AGENT};
use serde::{Deserialize, Serialize};
use tracing::warn;

use crate::cache::{Clock, TtlCache};
use crate::error::ApiError;
use crate::models::Repository;

pub const GITHUB_CACHE_TTL_MS: i64 = 10 * 60 * 1000;
pub const STALE_RESULTS_MESSAGE: &str = "Serving cached results; GitHub is currently unavailable";

const GITHUB_GRAPHQL_URL: &str = "https://api.github.com/graphql";
const GITHUB_USER_AGENT: &str = "portfolio-backend";
const PINNED_REPOS_COUNT: usize = 6;
const RATE_LIMIT_FALLBACK_MS: i64 = 60_000;

const PINNED_REPOS_QUERY: &str = r#"
    query PinnedRepositories($login: String!, $count: Int!) {
        user(login: $login) {
            pinnedItems(first: $count, types: REPOSITORY) {
                nodes {
                    ... on Repository {
                        databaseId
                        name
                        nameWithOwner
                        description
                        url
                        homepageUrl
                        primaryLanguage {
                            name
                        }
                        stargazerCount
                        forkCount
                        watchers {
                            totalCount
                        }
                        issues(states: OPEN) {
                            totalCount
                        }
                        repositoryTopics(first: 20) {
                            nodes {
                                topic {
                                    name
                                }
                            }
                        }
                        createdAt
                        updatedAt
                        pushedAt
                        isFork
                        isArchived
                    }
                }
            }
        }
    }
"#;

type BoxFuture<T> = Pin<Box<dyn Future<Output = T> + Send>>;

/// GraphQL query payload sent to GitHub.
#[derive(Debug, Clone, Serialize)]
pub struct GraphqlRequest {
    pub query: String,
    pub variables: GraphqlVariables,
}

/// Variables bound to the pinned repositories GraphQL query.
#[derive(Debug, Clone, Serialize)]
pub struct GraphqlVariables {
    pub login: String,
    pub count: usize,
}

/// Raw HTTP response returned by a GitHub GraphQL transport.
#[derive(Debug, Clone)]
pub struct UpstreamResponse {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: String,
}

/// Transport adapter executing GitHub GraphQL requests.
#[derive(Clone)]
pub struct GithubTransport {
    execute:
        Arc<dyn Fn(GraphqlRequest) -> BoxFuture<Result<UpstreamResponse, String>> + Send + Sync>,
}

impl GithubTransport {
    /// Creates a live transport backed by `reqwest`.
    pub fn reqwest(client: reqwest::Client, token: String) -> Self {
        let auth_header = format!("token {token}");
        Self {
            execute: Arc::new(move |payload| {
                let client = client.clone();
                let auth_header = auth_header.clone();
                Box::pin(async move {
                    let response = client
                        .post(GITHUB_GRAPHQL_URL)
                        .header(USER_AGENT, GITHUB_USER_AGENT)
                        .header(AUTHORIZATION, auth_header)
                        .header(CONTENT_TYPE, "application/json")
                        .json(&payload)
                        .send()
                        .await
                        .map_err(|_| "upstream network error".to_owned())?;

                    let status = response.status().as_u16();
                    let mut headers = HashMap::new();
                    for (name, value) in response.headers() {
                        if let Ok(val) = value.to_str() {
                            headers.insert(name.as_str().to_ascii_lowercase(), val.to_owned());
                        }
                    }

                    let body = response
                        .text()
                        .await
                        .map_err(|_| "failed to read upstream body".to_owned())?;

                    Ok(UpstreamResponse {
                        status,
                        headers,
                        body,
                    })
                })
            }),
        }
    }

    /// Creates a transport from an async closure for unit and integration tests.
    pub fn from_fn<F, Fut>(execute: F) -> Self
    where
        F: Fn(GraphqlRequest) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<UpstreamResponse, String>> + Send + 'static,
    {
        Self {
            execute: Arc::new(move |payload| Box::pin(execute(payload))),
        }
    }

    /// Executes the given GraphQL request through this transport.
    pub async fn execute(&self, request: GraphqlRequest) -> Result<UpstreamResponse, String> {
        (self.execute)(request).await
    }
}

/// GraphQL error entry extracted from a GitHub response body.
#[derive(Debug, Clone, Deserialize)]
pub struct GraphqlError {
    #[serde(rename = "type")]
    pub error_type: Option<String>,
}

/// Top-level GitHub GraphQL JSON envelope.
#[derive(Debug, Deserialize)]
struct GraphqlEnvelope {
    data: Option<PinnedReposData>,
    errors: Option<Vec<GraphqlError>>,
}

/// Data payload of the pinned repositories query.
#[derive(Debug, Deserialize)]
struct PinnedReposData {
    user: Option<GithubUser>,
}

/// GitHub user node carrying pinned items.
#[derive(Debug, Deserialize)]
struct GithubUser {
    #[serde(rename = "pinnedItems")]
    pinned_items: PinnedItems,
}

/// Connection wrapper containing pinned repository nodes.
#[derive(Debug, Deserialize)]
struct PinnedItems {
    nodes: Vec<PinnedRepoNode>,
}

/// Individual repository node returned by GitHub GraphQL.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PinnedRepoNode {
    pub database_id: i64,
    pub name: String,
    pub name_with_owner: String,
    pub description: Option<String>,
    pub url: String,
    pub homepage_url: Option<String>,
    pub primary_language: Option<PrimaryLanguage>,
    pub stargazer_count: i64,
    pub fork_count: i64,
    pub watchers: TotalCount,
    pub issues: TotalCount,
    pub repository_topics: TopicConnections,
    pub created_at: String,
    pub updated_at: String,
    pub pushed_at: Option<String>,
    pub is_fork: bool,
    pub is_archived: bool,
}

/// Primary language wrapper on a GitHub repository node.
#[derive(Debug, Deserialize)]
pub struct PrimaryLanguage {
    pub name: String,
}

/// Count wrapper returned for watchers and open issues.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TotalCount {
    pub total_count: i64,
}

/// Connection wrapper for repository topics.
#[derive(Debug, Deserialize)]
pub struct TopicConnections {
    pub nodes: Vec<TopicNode>,
}

/// Individual topic edge node.
#[derive(Debug, Deserialize)]
pub struct TopicNode {
    pub topic: TopicName,
}

/// Topic name wrapper.
#[derive(Debug, Deserialize)]
pub struct TopicName {
    pub name: String,
}

/// Result returned by `GithubService::list_pinned_repos`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReposResult {
    pub repos: Vec<Repository>,
    pub message: Option<String>,
}

/// Parsed rate-limit metadata extracted from a GitHub response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RateLimitInfo {
    pub rate_limited: bool,
    pub reset_at_ms: Option<i64>,
}

/// Configuration for building a `GithubService` instance.
pub struct GithubServiceOptions {
    pub username: String,
    pub ttl_ms: i64,
    pub clock: Clock,
    pub transport: Option<GithubTransport>,
    pub load_fixtures: Arc<dyn Fn() -> Result<Vec<Repository>, ApiError> + Send + Sync>,
}

/// Mutable cache and rate-limit window state protected by a mutex.
struct GithubCacheState {
    cache: TtlCache<Vec<Repository>>,
    blocked_until_ms: i64,
}

/// Service fetching, caching, and normalizing pinned GitHub repositories.
#[derive(Clone)]
pub struct GithubService {
    username: String,
    clock: Clock,
    transport: Option<GithubTransport>,
    load_fixtures: Arc<dyn Fn() -> Result<Vec<Repository>, ApiError> + Send + Sync>,
    state: Arc<Mutex<GithubCacheState>>,
}

impl GithubService {
    /// Creates a new GitHub service with the given options.
    pub fn new(options: GithubServiceOptions) -> Self {
        let cache = TtlCache::new(options.ttl_ms, options.clock.clone());
        Self {
            username: options.username,
            clock: options.clock,
            transport: options.transport,
            load_fixtures: options.load_fixtures,
            state: Arc::new(Mutex::new(GithubCacheState {
                cache,
                blocked_until_ms: 0,
            })),
        }
    }

    /// Creates a GitHub service for production or tokenless fixture operation.
    pub fn live(
        username: String,
        token: Option<String>,
        client: reqwest::Client,
        clock: Clock,
    ) -> Self {
        let transport = token.map(|tok| GithubTransport::reqwest(client, tok));
        Self::new(GithubServiceOptions {
            username,
            ttl_ms: GITHUB_CACHE_TTL_MS,
            clock,
            transport,
            load_fixtures: Arc::new(load_default_fixture_repos),
        })
    }

    /// Returns pinned repositories in pinned order with TTL caching and stale fallback.
    pub async fn list_pinned_repos(&self) -> Result<ReposResult, ApiError> {
        let Some(transport) = &self.transport else {
            let repos = (self.load_fixtures)()?;
            return Ok(ReposResult {
                repos,
                message: None,
            });
        };

        let now = self.clock.now_ms();
        {
            let state = self
                .state
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let cached = state.cache.get();
            if let Some(snapshot) = &cached
                && snapshot.fresh
            {
                return Ok(ReposResult {
                    repos: snapshot.value.clone(),
                    message: None,
                });
            }

            if state.blocked_until_ms > now {
                if let Some(snapshot) = cached {
                    return Ok(ReposResult {
                        repos: snapshot.value,
                        message: Some(STALE_RESULTS_MESSAGE.to_owned()),
                    });
                }
                return Err(ApiError::TooManyRequests(
                    "GitHub rate limit exceeded".to_owned(),
                ));
            }
        }

        let request = GraphqlRequest {
            query: PINNED_REPOS_QUERY.to_owned(),
            variables: GraphqlVariables {
                login: self.username.clone(),
                count: PINNED_REPOS_COUNT,
            },
        };

        let response = match transport.execute(request).await {
            Ok(resp) => resp,
            Err(reason) => {
                warn!(reason = %reason, "github request failed");
                return self.handle_failure(RateLimitInfo {
                    rate_limited: false,
                    reset_at_ms: None,
                });
            }
        };

        let parsed = serde_json::from_str::<GraphqlEnvelope>(&response.body);
        let parsed_errors = parsed
            .as_ref()
            .ok()
            .and_then(|envelope| envelope.errors.as_deref());
        let rate_limit = detect_rate_limit(response.status, &response.headers, parsed_errors);

        if rate_limit.rate_limited {
            warn!(status = response.status, "github rate limit encountered");
            return self.handle_failure(rate_limit);
        }

        if !(200..300).contains(&response.status) {
            warn!(
                status = response.status,
                "github returned non-success status"
            );
            return self.handle_failure(rate_limit);
        }

        let envelope = match parsed {
            Ok(env) => env,
            Err(_) => {
                warn!("github returned malformed payload");
                return self.handle_failure(rate_limit);
            }
        };

        if envelope
            .errors
            .as_ref()
            .is_some_and(|errors| !errors.is_empty())
        {
            warn!("github returned GraphQL errors");
            return self.handle_failure(rate_limit);
        }

        let Some(data) = envelope.data else {
            warn!("github response missing data field");
            return self.handle_failure(rate_limit);
        };

        let repos: Vec<Repository> = data
            .user
            .map(|user| {
                user.pinned_items
                    .nodes
                    .into_iter()
                    .map(map_pinned_repo)
                    .collect()
            })
            .unwrap_or_default();

        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        state.cache.set(repos.clone());
        state.blocked_until_ms = 0;

        Ok(ReposResult {
            repos,
            message: None,
        })
    }

    /// Updates rate-limit blocking state and returns stale cached data or an API error.
    fn handle_failure(&self, rate_limit: RateLimitInfo) -> Result<ReposResult, ApiError> {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if rate_limit.rate_limited {
            state.blocked_until_ms = rate_limit
                .reset_at_ms
                .unwrap_or_else(|| self.clock.now_ms() + RATE_LIMIT_FALLBACK_MS);
        }

        if let Some(stale) = state.cache.get() {
            return Ok(ReposResult {
                repos: stale.value,
                message: Some(STALE_RESULTS_MESSAGE.to_owned()),
            });
        }

        if rate_limit.rate_limited {
            return Err(ApiError::TooManyRequests(
                "GitHub rate limit exceeded".to_owned(),
            ));
        }

        Err(ApiError::BadGateway(
            "GitHub is currently unavailable".to_owned(),
        ))
    }
}

/// Maps a GitHub GraphQL repository node to the frontend `Repository` contract.
pub fn map_pinned_repo(node: PinnedRepoNode) -> Repository {
    let clone_url = format!("{}.git", node.url);
    let pushed_at = node.pushed_at.unwrap_or_else(|| node.updated_at.clone());

    Repository {
        id: node.database_id,
        name: node.name,
        full_name: node.name_with_owner,
        description: node.description,
        html_url: node.url,
        clone_url,
        language: node.primary_language.map(|lang| lang.name),
        stargazers_count: node.stargazer_count,
        forks_count: node.fork_count,
        watchers_count: node.watchers.total_count,
        open_issues_count: node.issues.total_count,
        topics: node
            .repository_topics
            .nodes
            .into_iter()
            .map(|entry| entry.topic.name)
            .collect(),
        created_at: node.created_at,
        updated_at: node.updated_at,
        pushed_at,
        fork: node.is_fork,
        archived: node.is_archived,
        homepage: node.homepage_url,
    }
}

/// Detects GitHub rate limiting from HTTP status, headers, and GraphQL errors.
pub fn detect_rate_limit(
    status: u16,
    headers: &HashMap<String, String>,
    errors: Option<&[GraphqlError]>,
) -> RateLimitInfo {
    let remaining_zero = headers
        .get("x-ratelimit-remaining")
        .and_then(|value| value.trim().parse::<i64>().ok())
        .is_some_and(|remaining| remaining == 0);

    let reset_at_ms = headers
        .get("x-ratelimit-reset")
        .and_then(|value| value.trim().parse::<i64>().ok())
        .filter(|seconds| *seconds > 0)
        .map(|seconds| seconds.saturating_mul(1000));

    let graphql_rate_limited = errors.is_some_and(|entries| {
        entries
            .iter()
            .any(|entry| entry.error_type.as_deref() == Some("RATE_LIMITED"))
    });

    RateLimitInfo {
        rate_limited: status == 429 || remaining_zero || graphql_rate_limited,
        reset_at_ms,
    }
}

/// Loads pinned repository fixtures from a specific JSON file path.
pub fn load_fixture_repos_from_path(path: &Path) -> Result<Vec<Repository>, ApiError> {
    let contents = fs::read_to_string(path)
        .map_err(|_| ApiError::Internal("Failed to load repository fixtures".to_owned()))?;
    serde_json::from_str(&contents)
        .map_err(|_| ApiError::Internal("Failed to parse repository fixtures".to_owned()))
}

/// Loads the default fixture file for tokenless local development.
pub fn load_default_fixture_repos() -> Result<Vec<Repository>, ApiError> {
    let local_path = PathBuf::from("fixtures/pinned-repos.json");
    if local_path.exists() {
        return load_fixture_repos_from_path(&local_path);
    }

    let manifest_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/pinned-repos.json");
    load_fixture_repos_from_path(&manifest_path)
}

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, VecDeque};
    use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    use axum::http::StatusCode;
    use serde_json::{Value, json};

    use crate::cache::Clock;
    use crate::models::Repository;

    use super::{
        GithubService, GithubServiceOptions, GithubTransport, GraphqlError, RateLimitInfo,
        STALE_RESULTS_MESSAGE, UpstreamResponse, detect_rate_limit, load_default_fixture_repos,
    };

    /// Creates a realistic GraphQL repository node JSON value with optional overrides.
    fn make_node_json(overrides: Value) -> Value {
        let mut node = json!({
            "databaseId": 1,
            "name": "alpha",
            "nameWithOwner": "demo/alpha",
            "description": "Demo repository",
            "url": "https://github.com/demo/alpha",
            "homepageUrl": null,
            "primaryLanguage": { "name": "TypeScript" },
            "stargazerCount": 5,
            "forkCount": 1,
            "watchers": { "totalCount": 5 },
            "issues": { "totalCount": 2 },
            "repositoryTopics": { "nodes": [{ "topic": { "name": "demo" } }] },
            "createdAt": "2024-01-01T00:00:00Z",
            "updatedAt": "2024-02-01T00:00:00Z",
            "pushedAt": "2024-02-01T00:00:00Z",
            "isFork": false,
            "isArchived": false
        });

        if let (Some(base), Some(patch)) = (node.as_object_mut(), overrides.as_object()) {
            for (key, value) in patch {
                base.insert(key.clone(), value.clone());
            }
        }
        node
    }

    /// Wraps GraphQL repository nodes in an HTTP 200 upstream response.
    fn ok_graphql_response(nodes: Vec<Value>) -> UpstreamResponse {
        UpstreamResponse {
            status: 200,
            headers: HashMap::new(),
            body: json!({
                "data": {
                    "user": {
                        "pinnedItems": {
                            "nodes": nodes
                        }
                    }
                }
            })
            .to_string(),
        }
    }

    /// Builds a simulated GitHub rate-limit response with reset timestamp headers.
    fn rate_limit_response(reset_at_seconds: i64) -> UpstreamResponse {
        UpstreamResponse {
            status: 403,
            headers: HashMap::from([
                ("x-ratelimit-remaining".to_owned(), "0".to_owned()),
                ("x-ratelimit-reset".to_owned(), reset_at_seconds.to_string()),
            ]),
            body: json!({
                "errors": [{ "type": "RATE_LIMITED" }]
            })
            .to_string(),
        }
    }

    /// Creates a sample fixture `Repository` for service tests.
    fn sample_repo() -> Repository {
        Repository {
            id: 99,
            name: "fixture".to_owned(),
            full_name: "demo/fixture".to_owned(),
            description: None,
            html_url: "https://github.com/demo/fixture".to_owned(),
            clone_url: "https://github.com/demo/fixture.git".to_owned(),
            language: None,
            stargazers_count: 0,
            forks_count: 0,
            watchers_count: 0,
            open_issues_count: 0,
            topics: Vec::new(),
            created_at: "2024-01-01T00:00:00Z".to_owned(),
            updated_at: "2024-01-01T00:00:00Z".to_owned(),
            pushed_at: "2024-01-01T00:00:00Z".to_owned(),
            fork: false,
            archived: false,
            homepage: None,
        }
    }

    /// Creates a scripted transport that replays responses in order and counts calls.
    fn scripted_transport(
        responses: Vec<Result<UpstreamResponse, String>>,
    ) -> (GithubTransport, Arc<AtomicUsize>) {
        let queue = Arc::new(Mutex::new(VecDeque::from(responses)));
        let calls = Arc::new(AtomicUsize::new(0));
        let calls_clone = Arc::clone(&calls);

        let transport = GithubTransport::from_fn(move |_| {
            let queue = Arc::clone(&queue);
            let calls = Arc::clone(&calls_clone);
            async move {
                calls.fetch_add(1, Ordering::SeqCst);
                let mut guard = queue.lock().expect("queue lock should succeed");
                guard
                    .pop_front()
                    .unwrap_or_else(|| Err("unexpected extra call".to_owned()))
            }
        });

        (transport, calls)
    }

    #[test]
    fn detects_rate_limits_from_status_headers_and_graphql_errors() {
        assert!(detect_rate_limit(429, &HashMap::new(), None).rate_limited);

        let headers = HashMap::from([
            ("x-ratelimit-remaining".to_owned(), "0".to_owned()),
            ("x-ratelimit-reset".to_owned(), "2000000".to_owned()),
        ]);
        let errors = vec![GraphqlError {
            error_type: Some("RATE_LIMITED".to_owned()),
        }];
        assert_eq!(
            detect_rate_limit(403, &headers, Some(&errors)),
            RateLimitInfo {
                rate_limited: true,
                reset_at_ms: Some(2_000_000_000),
            }
        );

        assert!(detect_rate_limit(200, &HashMap::new(), Some(&errors)).rate_limited);
        assert!(!detect_rate_limit(500, &HashMap::new(), None).rate_limited);
    }

    #[tokio::test]
    async fn serves_fixtures_when_no_transport_is_configured() {
        let fixtures = vec![sample_repo()];
        let expected = fixtures.clone();
        let service = GithubService::new(GithubServiceOptions {
            username: "test-user".to_owned(),
            ttl_ms: 500,
            clock: Clock::system(),
            transport: None,
            load_fixtures: Arc::new(move || Ok(fixtures.clone())),
        });

        let result = service
            .list_pinned_repos()
            .await
            .expect("fixture mode should succeed");
        assert_eq!(result.repos, expected);
        assert_eq!(result.message, None);
    }

    #[test]
    fn loads_committed_pinned_repos_fixture() {
        let repos = load_default_fixture_repos().expect("default fixture must load");
        assert_eq!(repos.len(), 3);
        assert_eq!(repos[0].name, "demo-latency-engine");
        assert_eq!(repos[1].description, None);
    }

    #[tokio::test]
    async fn maps_graphql_nodes_to_frontend_repository_shape() {
        let node = make_node_json(json!({
            "databaseId": 7,
            "name": "alpha",
            "nameWithOwner": "demo/alpha",
            "description": null,
            "homepageUrl": null,
            "primaryLanguage": null,
            "pushedAt": null,
            "isFork": true,
            "isArchived": true
        }));
        let (transport, _) = scripted_transport(vec![Ok(ok_graphql_response(vec![node]))]);
        let service = GithubService::new(GithubServiceOptions {
            username: "test-user".to_owned(),
            ttl_ms: 500,
            clock: Clock::system(),
            transport: Some(transport),
            load_fixtures: Arc::new(load_default_fixture_repos),
        });

        let result = service
            .list_pinned_repos()
            .await
            .expect("mapping should succeed");

        assert_eq!(
            result.repos,
            vec![Repository {
                id: 7,
                name: "alpha".to_owned(),
                full_name: "demo/alpha".to_owned(),
                description: None,
                html_url: "https://github.com/demo/alpha".to_owned(),
                clone_url: "https://github.com/demo/alpha.git".to_owned(),
                language: None,
                stargazers_count: 5,
                forks_count: 1,
                watchers_count: 5,
                open_issues_count: 2,
                topics: vec!["demo".to_owned()],
                created_at: "2024-01-01T00:00:00Z".to_owned(),
                updated_at: "2024-02-01T00:00:00Z".to_owned(),
                pushed_at: "2024-02-01T00:00:00Z".to_owned(),
                fork: true,
                archived: true,
                homepage: None,
            }]
        );

        let serialized = serde_json::to_value(&result.repos[0]).expect("should serialize");
        let object = serialized.as_object().expect("should be object");
        assert_eq!(object.get("description"), Some(&Value::Null));
        assert_eq!(object.get("language"), Some(&Value::Null));
        assert_eq!(object.get("homepage"), Some(&Value::Null));
    }

    #[tokio::test]
    async fn caches_fresh_results_and_refreshes_after_ttl() {
        let now = Arc::new(AtomicI64::new(1_000_000));
        let now_clone = Arc::clone(&now);
        let (transport, calls) = scripted_transport(vec![
            Ok(ok_graphql_response(vec![make_node_json(json!({}))])),
            Ok(ok_graphql_response(vec![make_node_json(json!({}))])),
        ]);
        let service = GithubService::new(GithubServiceOptions {
            username: "test-user".to_owned(),
            ttl_ms: 500,
            clock: Clock::from_fn(move || now_clone.load(Ordering::SeqCst)),
            transport: Some(transport),
            load_fixtures: Arc::new(load_default_fixture_repos),
        });

        service.list_pinned_repos().await.expect("first call");
        service.list_pinned_repos().await.expect("cached call");
        assert_eq!(calls.load(Ordering::SeqCst), 1);

        now.fetch_add(501, Ordering::SeqCst);
        service.list_pinned_repos().await.expect("refreshed call");
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn serves_stale_cached_results_with_message_when_github_fails() {
        let now = Arc::new(AtomicI64::new(1_000_000));
        let now_clone = Arc::clone(&now);
        let (transport, calls) = scripted_transport(vec![
            Ok(ok_graphql_response(vec![make_node_json(json!({}))])),
            Err("upstream down".to_owned()),
        ]);
        let service = GithubService::new(GithubServiceOptions {
            username: "test-user".to_owned(),
            ttl_ms: 500,
            clock: Clock::from_fn(move || now_clone.load(Ordering::SeqCst)),
            transport: Some(transport),
            load_fixtures: Arc::new(load_default_fixture_repos),
        });

        let first = service.list_pinned_repos().await.expect("first fetch");
        now.fetch_add(501, Ordering::SeqCst);
        let second = service.list_pinned_repos().await.expect("stale fallback");

        assert_eq!(second.repos, first.repos);
        assert_eq!(second.message.as_deref(), Some(STALE_RESULTS_MESSAGE));
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn blocks_upstream_calls_during_rate_limit_window() {
        let now = Arc::new(AtomicI64::new(1_000_000));
        let now_clone = Arc::clone(&now);
        let reset_at_seconds = (1_000_000 / 1000) + 60;
        let (transport, calls) = scripted_transport(vec![
            Ok(ok_graphql_response(vec![make_node_json(json!({}))])),
            Ok(rate_limit_response(reset_at_seconds)),
            Ok(ok_graphql_response(vec![make_node_json(
                json!({ "name": "recovered" }),
            )])),
        ]);
        let service = GithubService::new(GithubServiceOptions {
            username: "test-user".to_owned(),
            ttl_ms: 500,
            clock: Clock::from_fn(move || now_clone.load(Ordering::SeqCst)),
            transport: Some(transport),
            load_fixtures: Arc::new(load_default_fixture_repos),
        });

        service.list_pinned_repos().await.expect("initial fetch");
        now.fetch_add(501, Ordering::SeqCst);

        let second = service.list_pinned_repos().await.expect("rate limit stale");
        assert_eq!(second.message.as_deref(), Some(STALE_RESULTS_MESSAGE));

        now.fetch_add(501, Ordering::SeqCst);
        let third = service.list_pinned_repos().await.expect("blocked stale");
        assert_eq!(third.message.as_deref(), Some(STALE_RESULTS_MESSAGE));
        assert_eq!(calls.load(Ordering::SeqCst), 2);

        now.store((reset_at_seconds * 1000) + 1, Ordering::SeqCst);
        let fourth = service.list_pinned_repos().await.expect("recovered fetch");
        assert_eq!(fourth.message, None);
        assert_eq!(fourth.repos[0].name, "recovered");
        assert_eq!(calls.load(Ordering::SeqCst), 3);
    }

    #[tokio::test]
    async fn returns_429_when_rate_limited_without_cached_data() {
        let now = Arc::new(AtomicI64::new(1_000_000));
        let now_clone = Arc::clone(&now);
        let (transport, calls) = scripted_transport(vec![Ok(rate_limit_response(2_000_000))]);
        let service = GithubService::new(GithubServiceOptions {
            username: "test-user".to_owned(),
            ttl_ms: 500,
            clock: Clock::from_fn(move || now_clone.load(Ordering::SeqCst)),
            transport: Some(transport),
            load_fixtures: Arc::new(load_default_fixture_repos),
        });

        let first_err = service
            .list_pinned_repos()
            .await
            .expect_err("first call must return 429");
        assert_eq!(first_err.status_code(), StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(first_err.to_string(), "GitHub rate limit exceeded");

        let second_err = service
            .list_pinned_repos()
            .await
            .expect_err("blocked call must return 429");
        assert_eq!(second_err.status_code(), StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn returns_502_when_upstream_fails_without_cached_data() {
        let (transport, _) = scripted_transport(vec![Err("boom".to_owned())]);
        let service = GithubService::new(GithubServiceOptions {
            username: "test-user".to_owned(),
            ttl_ms: 500,
            clock: Clock::system(),
            transport: Some(transport),
            load_fixtures: Arc::new(load_default_fixture_repos),
        });

        let err = service
            .list_pinned_repos()
            .await
            .expect_err("upstream failure must return 502");
        assert_eq!(err.status_code(), StatusCode::BAD_GATEWAY);
        assert_eq!(err.to_string(), "GitHub is currently unavailable");
    }

    #[tokio::test]
    async fn rejects_malformed_upstream_payloads_with_502() {
        let malformed = UpstreamResponse {
            status: 200,
            headers: HashMap::new(),
            body: json!({ "data": { "user": { "pinnedItems": { "nodes": [{ "name": 1 }] } } } })
                .to_string(),
        };
        let (transport, _) = scripted_transport(vec![Ok(malformed)]);
        let service = GithubService::new(GithubServiceOptions {
            username: "test-user".to_owned(),
            ttl_ms: 500,
            clock: Clock::system(),
            transport: Some(transport),
            load_fixtures: Arc::new(load_default_fixture_repos),
        });

        let err = service
            .list_pinned_repos()
            .await
            .expect_err("malformed payload must return 502");
        assert_eq!(err.status_code(), StatusCode::BAD_GATEWAY);
    }

    #[tokio::test]
    async fn uses_60s_fallback_window_when_reset_header_is_absent() {
        let now = Arc::new(AtomicI64::new(1_000_000));
        let now_clone = Arc::clone(&now);
        let (transport, calls) = scripted_transport(vec![
            Ok(UpstreamResponse {
                status: 429,
                headers: HashMap::new(),
                body: String::new(),
            }),
            Ok(ok_graphql_response(vec![make_node_json(json!({}))])),
        ]);
        let service = GithubService::new(GithubServiceOptions {
            username: "test-user".to_owned(),
            ttl_ms: 500,
            clock: Clock::from_fn(move || now_clone.load(Ordering::SeqCst)),
            transport: Some(transport),
            load_fixtures: Arc::new(load_default_fixture_repos),
        });

        let err = service
            .list_pinned_repos()
            .await
            .expect_err("initial 429 must fail");
        assert_eq!(err.status_code(), StatusCode::TOO_MANY_REQUESTS);

        now.fetch_add(59_999, Ordering::SeqCst);
        let err = service
            .list_pinned_repos()
            .await
            .expect_err("still blocked before 60s");
        assert_eq!(err.status_code(), StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(calls.load(Ordering::SeqCst), 1);

        now.fetch_add(2, Ordering::SeqCst);
        let recovered = service
            .list_pinned_repos()
            .await
            .expect("should recover after 60s");
        assert_eq!(recovered.repos.len(), 1);
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }
}
