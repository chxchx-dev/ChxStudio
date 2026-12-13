#!/usr/bin/env bash
# Flujo de publicación local y estricto: dev -> vdev (build experimental) -> main (estable).
# No hay servidor: este script ejecuta las comprobaciones aquí y empuja ramas/tags; GitHub Actions
# (release.yml) construye y publica. Todo admite --dry-run, que no cambia nada ni empuja.
#
#   scripts/release.sh dev [--dry-run] [--skip-checks]   desde la rama dev
#   scripts/release.sh stable X.Y.Z [--dry-run]          desde cualquier rama (usa un worktree)
set -euo pipefail
cd "$(dirname "$0")/.."
cmd=${1:-}; shift || true
dry=0; skip=0; version=""
for arg in "$@"; do
  case $arg in
    --dry-run) dry=1 ;;
    --skip-checks) skip=1 ;;
    *) version=$arg ;;
  esac
done
say() { echo "• $*"; }
run() { if ((dry)); then echo "  [dry-run] $*"; else "$@"; fi; }
die() { echo "✗ $*" >&2; exit 1; }
cargo_version() { sed -n 's/^version = "\(.*\)"/\1/p' "${1:-Cargo.toml}" | head -1; }
require_clean() { [[ -z $(git status --porcelain) ]] || die "Hay cambios sin commit: confírmalos o guárdalos antes."; }
require_synced() { # la rama local debe igualar a su remota
  git fetch -q origin 'refs/tags/dev-*:refs/tags/dev-*' 'refs/tags/v*:refs/tags/v*' '+refs/heads/*:refs/remotes/origin/*'
  [[ $(git rev-parse HEAD) == "$(git rev-parse "origin/$1")" ]] || die "La rama $1 local no coincide con origin/$1 (haz pull o push)."
}
checks() {
  ((skip)) && { say "Comprobaciones omitidas (--skip-checks)"; return; }
  say "Comprobaciones: fmt, clippy, pruebas"
  cargo fmt --all -- --check
  cargo clippy --locked --all-targets --features node -- -D warnings
  cargo test --locked --features node
}

case $cmd in
dev)
  [[ $(git branch --show-current) == dev ]] || die "El flujo dev se ejecuta desde la rama dev."
  require_clean; require_synced dev
  checks
  say "Subiendo N de la versión dev"
  if ((dry)); then scripts/bump-dev-version.sh --dry-run; else scripts/bump-dev-version.sh; fi
  new=$(cargo_version)
  run git commit -aqm "chore(release): $new"
  run git push origin dev
  say "vdev avanza a dev (solo fast-forward) y dispara el build experimental dev-$new"
  run git push origin dev:vdev
  say "Listo. Sigue el build con: gh run watch   (tag esperado: dev-$new)"
  ;;
stable)
  [[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || die "Indica la versión estable: scripts/release.sh stable X.Y.Z"
  git fetch -q origin 'refs/tags/dev-*:refs/tags/dev-*' 'refs/tags/v*:refs/tags/v*' '+refs/heads/*:refs/remotes/origin/*'
  git rev-parse -q --verify "refs/tags/v$version" >/dev/null && die "El tag v$version ya existe."
  dev_version=$(git show origin/dev:Cargo.toml | sed -n 's/^version = "\(.*\)"/\1/p' | head -1)
  [[ $dev_version == "$version"-dev.* ]] || die "dev está en $dev_version: una estable $version sale de un dev $version-dev.N."
  git rev-parse -q --verify "refs/tags/dev-$dev_version" >/dev/null || die "dev-$dev_version no está publicado: pasa primero por vdev."
  state=$(gh run list --workflow release.yml --branch vdev --limit 20 --json headSha,conclusion \
    -q "[.[]|select(.headSha==\"$(git rev-parse origin/dev)\")][0].conclusion" 2>/dev/null || true)
  [[ $state == success ]] || die "El build dev de origin/dev no está en verde (estado: ${state:-desconocido})."
  say "Estable $version = dev $dev_version probado y publicado"
  tree=$(mktemp -d); trap 'git worktree remove --force "$tree" 2>/dev/null || true' EXIT
  git worktree add -q --detach "$tree" origin/main
  (
    cd "$tree"
    git merge --no-ff -q origin/dev -m "merge: ChxStudio $version desde dev" || die "Conflicto al integrar dev en main; resuélvelo en dev."
    sed -i "0,/^version = \".*\"/s//version = \"$version\"/" Cargo.toml
    sed -i "/^name = \"chxstudio\"$/{n;s/^version = \".*\"/version = \"$version\"/}" Cargo.lock
    cargo metadata --locked --format-version 1 >/dev/null || die "Cargo.lock no coincide con Cargo.toml."
    git commit -aqm "chore(release): $version"
    if ((dry)); then say "[dry-run] se empujaría main y el tag v$version"; git log --oneline -3
    else git tag "v$version" && git push origin HEAD:main "v$version"; fi
  )
  ((dry)) || say "Listo: el tag v$version dispara el release estable."
  ;;
*) sed -n 2,8p "$0"; exit 2 ;;
esac
