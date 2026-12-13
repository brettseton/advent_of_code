set -e
for year in 20??/; do
    echo "Processing $year"
    (cd "$year" && cargo test --quiet --release)
done
