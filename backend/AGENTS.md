# AGENTS.md — Rust backend (portfolio site)

Backend for a software engineer's portfolio site. It serves the Home, About, Repos, and Contact pages. The frontend is the source of truth for API shapes: this backend adapts to it, never the reverse.

Scope: backend only. Repo-wide conventions live in the root `AGENTS.md`; frontend work follows the frontend's own rules.

## Stack

- Stable Rust (edition 2024), strict typing, `Result` + `thiserror` error handling.
- HTTP framework: **Axum 0.8** on **Tokio**.
- Serialization: **serde** / **serde_json**.
- HTTP client: **reqwest 0.13** with `rustls` for direct calls to GitHub GraphQL and Resend REST APIs.
- Middleware: **tower-http 0.7** (CORS allowlist, security headers, HTTP tracing).
- Logging: **tracing** / **tracing-subscriber**.
- Cache: in-memory TTL cache with serve-stale-on-failure (`src/cache.rs`). No external cache unless asked.

## Setup

```bash
cp .env.example .env   # local config; never commit .env
cargo build
```

## Commands

Run these from the `backend/` directory. Agents may execute them, so they must work as-is.

```bash
cargo run                                   # run local dev server
cargo build --release                       # release binary
cargo test                                  # unit + integration tests
cargo clippy --all-targets -- -D warnings   # lint checks
cargo fmt --check                           # format check
```

Verify a single test fast: `cargo test get_repos`.

## Project structure

- `src/main.rs` — binary entrypoint; loads config, binds `0.0.0.0:$PORT`, handles `SIGINT`/`SIGTERM`.
- `src/lib.rs` — `build_app()`: wires routes, state, CORS, security headers, body limits, and tracing.
- `src/config.rs` — fail-fast environment configuration (`Config::from_env`, `Config::from_map`).
- `src/error.rs` — `ApiError`, `SuccessEnvelope`, and `ErrorEnvelope`.
- `src/cache.rs` — `Clock` and `TtlCache` (retains expired entries for serve-stale-on-failure).
- `src/models.rs` — `HealthStatus`, `Profile`, `Repository`, `ContactRequest`, and contact validation.
- `src/profile.rs` — static typed profile content (`default_profile`).
- `src/github.rs` — GitHub GraphQL client, rate-limit handling, caching, node mapping, and fixtures.
- `src/contact.rs` — Resend REST adapter and per-IP contact rate limiter.
- `src/routes.rs` — thin Axum handlers (`/api/health`, `/api/profile`, `/api/repos`, `/api/contact`, 404 fallback).
- `tests/integration.rs` — HTTP integration tests exercising the Axum `Router` directly via `oneshot`.
- `fixtures/` — seeded GitHub payloads for tokenless dev and tests.
- `openapi.yaml` — frozen contract that the frontend integrates against.

## API contract rules (frontend is authoritative)

- Before changing any endpoint, read `docs/frontend-analysis.md` and `docs/decisions.md`. Match the shapes the frontend expects exactly.
- Update Rust models in `src/models.rs`, `openapi.yaml`, and `docs/api.md` in the same commit as any route change.
- One success envelope and one error envelope for every response, with status codes for 400 (validation / malformed body), 404 (not found), 429 (rate limit), 502 (GitHub upstream failure), and 500 (internal error). Never return raw upstream errors.
- Never expose `GITHUB_TOKEN`, `RESEND_API_KEY`, contact PII, or stack traces in responses or logs.
- CORS allowlist from comma-separated `FRONTEND_ORIGIN`; never use `*`.
- The frontend must run against this backend by changing only `VITE_API_URL`.
- Serve only the public `/api` JSON surface; parking belongs in a separate private repository.

## Code style

- No `.unwrap()` or `.expect()` in non-test code.
- Prefer a small, flat module layout with plain structs and functions over deep trait hierarchies or macro frameworks.
- Write self-documenting code with concise `///` doc comments only on structs, enums, and functions; do not add inline `//` comments inside function bodies.
- Validate external input at the boundary (`src/models.rs`), then trust typed structs inward.
- Keep route handlers thin (`src/routes.rs`). Business logic lives in `src/github.rs` and `src/contact.rs`.
- Never hardcode secrets, usernames, or origins; read them from `src/config.rs`.

## Testing

- Unit tests live in `#[cfg(test)] mod tests` beside the code they cover; HTTP integration tests live in `tests/integration.rs` using `tower::ServiceExt::oneshot` without binding sockets.
- Never call the live GitHub or Resend APIs in tests.
- A change is done when `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and `cargo build --release` all pass.
- Rate-limit handling and stale-cache behavior must remain covered by tests.

## Git & PRs

1. Branch from `main`: `git switch -c feat/<short-name>`.
2. Keep commits small; use Conventional Commits (`feat:`, `fix:`, `chore:`).
3. Before pushing, run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`.
4. Open a PR with a one-line summary, plus screenshots for UI changes. Do not include "Files touched" or "How to verify" sections.
5. Never commit to `main` directly, never merge a PR, never force-push, never rewrite shared history.

### Commit attribution (strict)

- Commit messages and PR descriptions contain no AI/model attribution of any kind: no "Generated with ...", no model names, no robot emoji, no tool footers.
- Never add a `Co-Authored-By:` trailer for an AI or model.
- Before every push, verify with `git log origin/main..HEAD --format=%B` and remove any attribution line.

## Boundaries

- Always: read `.env.example` to learn required config keys.
- Always: keep `openapi.yaml`, `src/models.rs`, and `docs/api.md` in sync with behavior.
- Always: fix the root cause of clippy/compiler warnings instead of suppressing them.
- Never: commit secrets, `.env`, or real credentials.
- Never: log, return, or embed `GITHUB_TOKEN`, `RESEND_API_KEY`, or contact PII.
- Never: break a frozen API shape without updating the contract docs and getting sign-off.
- Never: add parking code, routes, or guest data to this public repository.
