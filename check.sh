#!/bin/sh
# Same steps as .github/workflows/rust.yml, so a local pass predicts CI.
set -eu
cd "$(dirname "$0")"
for year in 20??/; do
    echo "== ${year%/}"
    (
        cd "$year"
        cargo fmt --check
        cargo clippy --all-targets --release -- -D warnings
        cargo test --profile ci
    )
done
