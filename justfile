set dotenv-load := false

default: check

setup:
    #!/usr/bin/env bash
    set -euo pipefail
    command -v cargo >/dev/null || { echo "Rust/Cargo is required." >&2; exit 1; }
    command -v just >/dev/null || { echo "just is required." >&2; exit 1; }
    cargo fetch --locked
    echo "Dependencies fetched. Install Qt 6 separately before running 'just qt'."

build:
    cargo build --locked

run:
    cargo run --locked

qt:
    cargo run --locked --features qt-ui

fmt:
    cargo fmt --all -- --check

clippy:
    cargo clippy --all-targets --no-default-features -- -D warnings

test filter="":
    cargo test --all-targets {{filter}}

test-one name:
    cargo test --lib {{name}}

coverage:
    #!/usr/bin/env bash
    set -euo pipefail
    command -v cargo-llvm-cov >/dev/null || {
        echo "Install cargo-llvm-cov before running this recipe." >&2
        exit 1
    }
    mkdir -p coverage
    cargo llvm-cov --lib --workspace --lcov --output-path coverage/lcov.info --fail-under-lines 95

check: fmt clippy test

linux-permissions:
    #!/usr/bin/env bash
    set -euo pipefail
    groups=()
    for group in dialout uucp; do
        if getent group "$group" >/dev/null; then
            groups+=("$group")
        fi
    done
    if [ "${#groups[@]}" -eq 0 ]; then
        echo "No supported serial-device group (dialout/uucp) exists on this system." >&2
        exit 1
    fi
    joined="$(IFS=,; echo "${groups[*]}")"
    sudo usermod --append --groups "$joined" "$USER"
    echo "Added $USER to $joined. Start a new login session before testing device access."
