#!/usr/bin/env bash
# Enlaza en este árbol de trabajo los módulos privados de una PC (fuera del repo) si existen.
# Origen: $CHXSTUDIO_PRIVATE o ~/.chxchx-tech-lead/dev-admin/private. Sin origen no hace nada.
# Los destinos deben estar en .git/info/exclude para que git no los vea.
set -euo pipefail
root="$(git rev-parse --show-toplevel)"
src="${CHXSTUDIO_PRIVATE:-$HOME/.chxchx-tech-lead/dev-admin/private}"
[ -d "$src/src" ] || { echo "Sin módulos privados en $src (no se enlaza nada)."; exit 0; }
cd "$src"
for rel in src/features/dev_admin src/interfaces/cli_dev.rs src/interfaces/studio_settings_dev.rs; do
  [ -e "$src/$rel" ] || continue
  if [ -e "$root/$rel" ] && [ ! -L "$root/$rel" ]; then echo "✗ $rel existe y no es un enlace; no lo toco." >&2; exit 1; fi
  ln -sfn "$src/$rel" "$root/$rel"; echo "✓ $rel"
done
