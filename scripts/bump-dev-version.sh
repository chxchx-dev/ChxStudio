#!/usr/bin/env bash
# Sube N en `X.Y.Z-dev.N` (Cargo.toml y Cargo.lock) para ofrecer un build en el canal dev.
# Uso: scripts/bump-dev-version.sh [--dry-run]   (ejecutar en la rama vdev)
set -euo pipefail
cd "$(dirname "$0")/.."
current=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
if [[ ! $current =~ ^([0-9]+\.[0-9]+\.[0-9]+)-dev\.([0-9]+)$ ]]; then
  echo "Cargo.toml dice $current: no es X.Y.Z-dev.N. Esta rama no es de desarrollo." >&2
  exit 1
fi
base=${BASH_REMATCH[1]}
next="$base-dev.$((BASH_REMATCH[2] + 1))"
# El mayor N ya publicado (tags dev-X.Y.Z-dev.N locales tras `git fetch --tags`).
published=$(git tag -l "dev-$base-dev.*" | sed 's/.*dev\.//' | sort -n | tail -1 || true)
if [[ -n $published && $((BASH_REMATCH[2] + 1)) -le $published ]]; then
  next="$base-dev.$((published + 1))"
fi
echo "$current -> $next"
[[ ${1:-} == --dry-run ]] && exit 0
sed -i "0,/^version = \"$current\"/s//version = \"$next\"/" Cargo.toml
sed -i "/^name = \"chxstudio\"$/{n;s/^version = \".*\"/version = \"$next\"/}" Cargo.lock
