# AGENTS.md — Portfolio site

Repo-wide conventions for this monorepo. Package-specific rules live in:

- `frontend/AGENTS.md` — React + Vite SPA (Home, About, Repos, Contact).
- `backend/AGENTS.md` — Rust + Axum API serving the SPA.

## Layout

- `frontend/` — React 19 + TypeScript 6 + Vite 8 + Tailwind CSS 4.
- `backend/` — Rust (edition 2024) + Axum 0.8 + Tokio + reqwest 0.13 (rustls) + tower-http 0.7 + tracing.
- `docs/` — `plan.md` (phases and status), `decisions.md` (decision log), `api.md`, and `frontend-analysis.md`.
- Deploy target: AWS EC2 VPS running `docker-compose.yml` (nginx + Rust backend), per `docs/decisions.md` D-001 and D-019.

## Packages and tooling

- Frontend: pnpm 12 (`frontend/pnpm-lock.yaml`) on Node.js 24 LTS with strict TypeScript. Never use npm or yarn.
- Backend: Cargo (`backend/Cargo.toml`, `backend/Cargo.lock`) on stable Rust.

## Git and PRs

- Branch from `main`: `feat/<short-name>` or `chore/<short-name>`.
- Never commit to `main`, never merge PRs, never force-push, never rewrite shared history.
- Conventional Commits (`feat:`, `fix:`, `chore:`, `docs:`).
- One slice per branch; open the PR with `gh`; the owner reviews and merges before the next slice starts.
- PR descriptions: one-line summary, plus screenshots for UI changes. Do not include "Files touched" or "How to verify" sections.

## Commit attribution (strict)

- No AI/model attribution in commits or PR descriptions of any kind: no "Generated with ...", no model names, no robot emoji, no tool footers, no AI `Co-Authored-By:` trailers.
- If tooling inserts an attribution footer, strip it before committing. Before every push, run `git log origin/main..HEAD --format=%B` and remove any attribution line.

## Secrets and private data

- Never commit `.env` or real credentials. `.env.example` is the committed template; only `VITE_*` values may reach the client, and they must never be secrets.
- This repository is public. Real personal data stays out of commits (see `docs/decisions.md` D-008).

## Internal planning

- `implementation_instructions.md` is local-only, gitignored, and must never appear in git history.

## Docs upkeep

- Update `docs/plan.md` after each task or phase and `docs/decisions.md` for every decision with alternatives.
