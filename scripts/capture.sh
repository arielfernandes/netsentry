#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
profile="${1:-debug}"
bin="$root/target/$profile/netsentry"
image="archlinux:latest"

if [[ "$profile" == "release" ]]; then
  cargo build --release --manifest-path "$root/Cargo.toml"
else
  cargo build --manifest-path "$root/Cargo.toml"
fi

if ! docker image inspect "$image" >/dev/null 2>&1; then
  docker pull "$image"
fi

exec docker run --rm -it \
  --network host \
  --cap-add NET_RAW \
  -v "$bin":/app/netsentry:ro \
  -v "$HOME/.config/netsentry":/root/.config/netsentry \
  "$image" /app/netsentry
