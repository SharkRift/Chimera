set shell := ["bash", "-uc"]

# list all recipes
default:
    @just --list

# format the code
fmt:
    cargo fmt --all

# check formatting without changing files
fmt-check:
    cargo fmt --all -- --check

# host tests (unit + integration)
test:
    cargo test

# strict lint gate
lint:
    cargo clippy --all-targets -- -D warnings

# full quality gate: fmt + clippy + tests + release build
check: fmt-check lint test
    cargo build --release

# run the six fusion experiments
demo:
    cargo run --quiet --release
