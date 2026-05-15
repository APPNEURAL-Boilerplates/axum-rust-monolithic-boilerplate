# Codex instructions

This repository is an Axum modular monolith.

## Rules

- Keep the app as one deployable service.
- Put new features under `src/modules/<feature>`.
- Keep HTTP handlers thin.
- Keep business logic in services.
- Keep persistence behind repository files.
- Return the shared JSON response envelope from `src/common/response.rs`.
- Use `AppError` from `src/common/error.rs` for expected application errors.
- Do not commit `.env`, secrets, or generated `target/` artifacts.

## Before finishing a task

Run:

```bash
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

If you add dependencies, explain why they are needed.
