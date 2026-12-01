# Copilot instructions

## Build, test, and lint

This repository is a Rust binary crate using Cargo and Rust edition 2024.

- Build: `cargo build`
- Run: `cargo run`
- Test the full suite: `cargo test`
- Run one test or a matching group: `cargo test <test_name>`
- Check formatting: `cargo fmt --all -- --check`
- Run Clippy with warnings treated as errors: `cargo clippy --all-targets --all-features -- -D warnings`

There are currently no project-specific dependencies, tests, or lint configuration files.

## Architecture

The crate is currently a single executable. `src/main.rs` contains the `main` entrypoint and all application behaviour; the current implementation is only a hello-world placeholder. `Cargo.toml` defines the package metadata, edition, and dependencies. As functionality is added, keep the executable entrypoint focused on orchestration and place substantial domain or hardware-integration logic in separate Rust modules.

## Repository conventions

- Use the Rust 2024 edition already declared in `Cargo.toml`.
- Manage dependencies and standard checks through Cargo rather than introducing a separate build system.
- Keep generated Cargo output under `target/`; it is already excluded by `.gitignore`.
- Preserve the crate name `car-obd-reader` unless the package identity is intentionally being changed.
