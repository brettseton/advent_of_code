set -e
for year in 20??/; do
    echo "Processing $year"
    (cd "$year" && cargo fmt && cargo clippy --all-targets -- -D warnings)
done
