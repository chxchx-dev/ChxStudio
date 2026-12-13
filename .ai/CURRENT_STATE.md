# Current State


## Publicación local estricta (2026-12-13)

- `scripts/release.sh dev|stable` automatiza dev → vdev → main desde esta PC (sin servidor); `release.yml` añade el guard «estable debe venir de dev». Probado solo con `--dry-run`: el gate de estable bloqueó correctamente (origin/dev `d31cc08` va por delante del último build vdev `aebb9f2`). No se probó una publicación real ni el guard en Actions.
- `RELEASE_SIGNING_KEY` confirmado en GitHub; el release dev.5 trae manifiesto firmado.

## Flujo de versiones dev (2026-12-13)

- `scripts/bump-dev-version.sh [--dry-run]` sube `N` en Cargo.toml/Cargo.lock sobre el mayor tag `dev-X.Y.Z-dev.N` publicado; README documenta el flujo `dev` → `vdev` → `main`.
- Hallazgo: `origin/dev` y `origin/vdev` están en `0.7.5-dev.5`; `admin` sigue en `0.7.5-dev.1` (privada, no se alinea a propósito: al fusionar se tomaría la versión de `dev`). No se ejecutó el bump real; el script no probado en vdev ni en CI.

## Carpetas grandes y `.env` en el explorador (2026-12-13)

- Carpetas de más de 2000 entradas (`node_modules`…) ya no dan error: se ordenan (carpetas primero), se muestran las primeras 2000 y la barra de estado avisa. Se leen como máximo 50 000 entradas del disco.
- Los `.env*` ahora se guardan desde el editor con el mismo respaldo y control de cambios externos; en Unix el respaldo del `.env` es solo del propietario (0600). Los respaldos viven fuera del repo.
- Verificado: fmt, Clippy estricto, 744 pruebas. No probado en pantalla.
> Historial anterior: `.ai/history/CURRENT_STATE.md` (no se lee al iniciar un chat).

## «Acerca de», visor de documentación y tag dev publicado (2026-12-13)

- «Acerca de ChxStudio» es un diálogo (`studio_about.rs`) con marca, versión, canal, commit (`build.rs` lo embebe con `CHXSTUDIO_GIT_COMMIT`), licencia MIT, autor y enlaces. «Documentación del proyecto» y «Estado del proyecto» abren `README.md` y `.ai/CURRENT_STATE.md` en un visor Markdown de solo lectura (sin editor ni guardado; tope de 1 MiB; solo rutas relativas sin `..`; los enlaces relativos `.md` se abren dentro del visor).
- El canal dev resuelve su tag desde la lista de releases publicadas de GitHub (la más alta `dev-X.Y.Z-dev.N`, sin borradores) y solo si falla recurre a `vdev/Cargo.toml`. Así una `vdev` adelantada ya no apunta a una descarga inexistente.
- Verificado: fmt, Clippy estricto, check CLI mínimo, 743 pruebas + 36 + 6 + 22. No probado en pantalla ni contra GitHub real.

## CLI separado por canal (2026-12-13)

- Los canales ya no comparten comandos: estable conserva `chxstudio` / `chxstudio-gui`; dev usa `chxstudio-dev` (GUI) y `chxstudio-dev-cli` (CLI). Antes el shim `chxstudio` seguía a la última instalación y el dev redirigía el CLI estable. Cambio en `install.sh` y `install.ps1`.
- En esta PC: `chxstudio` = 0.7.4 (local con dev-admin) y `chxstudio-dev-cli` = 0.7.5-dev.5. `install.sh` pasa 42 pruebas de empaquetado (con `uv run --with pytest`). `install.ps1` y el MSI sin probar en Windows.

## Canales como apps separadas y actualización en la app (2026-12-13)

- Estable (LTS) y dev son dos instalaciones del mismo producto; no hay cambio de canal dentro de la app. Cada build conoce su canal por su versión (`X.Y.Z-dev.N` = dev, `Channel` en `studio_update.rs`) y solo se actualiza dentro de él.
- «Buscar actualizaciones» es consciente del canal (dev lee el tag `dev-X.Y.Z-dev.N`) y, en Linux x86_64 con clave de firma e instalación real, ofrece «Actualizar ahora»: usa `self_update` (firma, SHA-256, espera de jobs, respaldo y rollback) vía el nuevo `integrations/update_run.rs`, compartido con `chxstudio update`. Luego «Reiniciar». Windows/macOS siguen con el instalador.
- Verificado: fmt, Clippy estricto, check CLI mínimo, 738 pruebas + 36 + 6. No probado en pantalla ni contra una release real.

> Historial anterior: `.ai/history/CURRENT_STATE.md` (no se lee al iniciar un chat).

## Canales estable, integración y pruebas (2026-12-07)

- La release estable `v0.7.4` sigue publicada. El flujo experimental usa tags permanentes `dev-X.Y.Z-dev.N`, resuelve la versión desde `vdev/Cargo.toml` y ya no publica el tag móvil. `dev` y `vdev` se publicaron; `vdev` conserva tres commits de funciones experimentales y contiene la integración actual.
- GitHub rechazó el primer candidato `0.7.5-dev.1` por una expectativa antigua del test que comparaba la versión sin sufijo. Se corrigió la expectativa, se avanzó a `0.7.5-dev.2` y Actions está construyendo y verificando ese candidato.
- Pendiente: comprobar la publicación `dev-0.7.5-dev.2` e instalar el canal experimental en esta PC. La instalación estable local sigue intacta. Basic Memory no está disponible en esta sesión.

## Ramas y tags de prueba: revisión (2026-12-07)

- El usuario quiere `vdev` para experimentos con tags permanentes, `dev` para integración y `main` estable, eliminando el tag móvil. No se implementó todavía: instaladores y actualizador dependen de `studio-dev-preview`.
- Tras `git fetch`, `origin/main` avanzó a `55c8fb3` con licencia MIT; `dev` sigue en `dba60d8` y `vdev` local es antepasado de `dev`. No se movieron ramas.


> Historial anterior: `.ai/history/CURRENT_STATE.md` (no se lee al iniciar un chat).

## Canales estable y desarrollo: revisión inicial (2026-12-05)

- GitHub publica `v0.7.4` como estable (19 assets) y `studio-dev-preview` como prerelease (20 assets). El workflow actual reemplaza el preview de dev; no conserva un tag por cada actualización de desarrollo.
- El checkout `admin` conserva cambios sin commit y herramientas dev-admin privadas; todavía no se han integrado ni publicado para esta tarea. `gh` no tiene autenticación en esta sesión.


> Historial anterior: `.ai/history/CURRENT_STATE.md` (no se lee al iniciar un chat).

## Estado actual

- Producto: paquete Rust único con CLI, TUI y Studio Iced; `old-version/` conserva el ayudante Python, instaladores y actualización puenteados mientras se completa el port. La autoridad de las funciones nuevas está en Rust.
- Distribución Windows: se mantiene ZIP/`install.ps1` y se añadió el MSI per-user, aún pendiente de pasar por una release remota antes de estar disponible a usuarios.
- La suite de release publica los canales `stable` y `dev` con un manifiesto común. El CI remoto no se verificó en este checkout.
- Los límites de paridad del Studio y los portes pendientes permanecen en `.ai/EDITOR-PARITY.md` y `.ai/ROADMAP.md`.
