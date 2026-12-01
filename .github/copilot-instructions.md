# Copilot instructions

## Build, test, and lint

This repository is a Rust 2024 Cargo project with a reusable library core and a binary entrypoint. Use `just` as the canonical task runner; Qt 6 support is enabled through the optional `qt-ui` feature.

- Build: `cargo build`
- Run: `cargo run`
- Test the full suite: `cargo test`
- Run one test or a matching group: `cargo test <test_name>`
- Check formatting: `cargo fmt --all -- --check`
- Run Clippy with warnings treated as errors: `cargo clippy --all-targets --no-default-features -- -D warnings`
- Run the Qt/QML shell: `cargo run --features qt-ui`
- Measure library coverage: `cargo llvm-cov --lib --workspace --summary-only --fail-under-lines 95`
- Recreate the local setup: `just setup`
- Run the standard checks: `just check`
- Run one exact library test: `just test-one <test_name>`

GitHub Actions runs formatting, Clippy, tests, library coverage with a 95% line threshold, and default builds on Linux, Windows, and macOS.

## Architecture

`src/lib.rs` exposes the testable Rust core. `src/elm.rs` parses ELM responses and manages command sessions, `src/frame.rs` owns validated CAN frame types, and `src/transport.rs` defines the byte-transport boundary and serial adapter. `src/main.rs` is a thin headless entrypoint; `src/qt_bridge.rs`, `build.rs`, and `qml/Main.qml` provide the optional CXX-Qt/QML shell.

The application is receive-only and hardware-independent at the domain boundary. USB serial and Bluetooth ELM devices should be represented as transport implementations, while parsing and capture logic must remain testable with deterministic in-memory transports and recorded responses.

## Repository conventions

- Use the Rust 2024 edition already declared in `Cargo.toml`.
- Manage dependencies and standard checks through Cargo rather than introducing a separate build system.
- Put repeatable project workflows in `justfile`; do not add a Makefile.
- Keep generated Cargo output under `target/`; it is already excluded by `.gitignore`.
- Keep Qt/QML integration behind the `qt-ui` feature so core tests and coverage do not require a graphical session or connected hardware.
- Keep protocol and transport logic covered by deterministic tests; physical-device checks belong in opt-in integration tests.
- Preserve the crate name `car-obd-reader` unless the package identity is intentionally being changed.
