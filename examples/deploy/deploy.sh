#!/usr/bin/env bash
# Build the new version, swap the binary, restart, and wait for /health.
set -euo pipefail
cd "$(dirname "$0")"
. "$HOME/.cargo/env"

git pull --ff-only
cargo build --release --locked

mkdir -p bin
install -m 755 target/release/matches_api bin/matches_api

sudo supervisorctl restart matches-api

for _ in $(seq 1 30); do
    if curl -fsS --max-time 2 http://127.0.0.1:8080/health >/dev/null; then
        echo "deployed $(git rev-parse --short HEAD)"
        exit 0
    fi
    sleep 1
done
echo "the new version did not answer /health within 30 seconds" >&2
exit 1
