# Handoff

> Historial anterior: `.ai/history/HANDOFF.md` (no se lee al iniciar un chat).

## Acerca de, documentación y tag dev (2026-12-13)

- Hecho: ver CURRENT_STATE. Sin commit.
- Pendiente: confirmar en pantalla el diálogo «Acerca de» y el visor; comprobar que los releases dev salen firmados (falta `RELEASE_SIGNING_KEY` en GitHub: `gh` no está autenticado aquí); la API de releases sin autenticar tiene límite de peticiones (hay respaldo a `vdev/Cargo.toml`); «Actualizar ahora» en Windows (MSI) y macOS; notas de versión dentro de la app; `install.ps1 -Uninstall` por canal; dos decisiones abiertas: carpetas de más de 2000 entradas y guardar `.env`.

## CLI por canal (2026-12-13)

- Hecho: `install.sh --uninstall --channel dev|stable` quita solo ese canal (sin `--channel`, ambos); corregido un bug que borraba el icono aunque quedara el `.desktop` del otro canal; README documenta los comandos por canal. 43 pruebas de empaquetado pasan.
- Pendiente: `install.ps1 -Uninstall` sigue quitando ambos canales; probar `install.ps1` y el MSI en Windows (el MSI no genera shims de CLI por canal); macOS sin probar. Sin commit.

## Actualización en la app por canal (2026-12-13)

- Hecho: ver CURRENT_STATE. `chxstudio update --dev` en una build estable ahora da error (se instala aparte con `install.sh --channel dev`).
- Pendiente: probar «Actualizar ahora» con dos releases dev reales firmadas (dev sin `RELEASE_SIGNING_KEY` sale sin firma y no se aplica); aplicar en Windows (MSI en silencio) y macOS; resolver el tag dev sin `raw.githubusercontent.com`; «Acerca de» y visor de documentación de solo lectura; notas de versión dentro de la app. Sin commit.

> Historial anterior: `.ai/history/HANDOFF.md` (no se lee al iniciar un chat).

## Canales estable, integración y pruebas (2026-12-07)

- Implementación lista localmente: `vdev` publica prereleases con tag inmutable `dev-X.Y.Z-dev.N`; los instaladores Bash/PowerShell y el autoactualizador consultan `vdev/Cargo.toml`; estable sigue resolviendo `latest` de `main`. El tag móvil ya no se publica ni se consume. Validado con `cargo fmt`, `cargo check --locked --features node`, Clippy estricto, `bash -n`, `py_compile` del generador y `git diff --check`. No se ejecutaron suites de pruebas.
- Commit de implementación en `admin`: `f70297f`. Se publicó en `dev` como `0982fbc` (incluye la licencia de `origin/main`), luego se corrigió la expectativa del sufijo prerelease y se avanzó a `0.7.5-dev.2` (`43111cc`). `dev` y `vdev` ya están publicados; el merge en `vdev` es `3acdef3` y conserva los tres commits experimentales locales.
- Actions falló para `0.7.5-dev.1` por una expectativa de prueba de versión anterior; `0.7.5-dev.2` está en ejecución. Pendiente comprobar el release `dev-0.7.5-dev.2`, ejecutar `packaging/install.sh --channel dev --dry-run` y completar la instalación versionada, manteniendo estable 0.7.4.
- `main` y el tag/release estable 0.7.4 siguen intactos. No publicar commits ni herramientas privadas de `admin`.

## Separación vdev, dev y main (2026-12-07)

- Pendiente implementar la petición: `vdev` experimental con releases/tags permanentes; `dev` integración y `main` estable, sin tag móvil. No borrar el release antiguo antes de definir transición: `packaging/install.sh`, `install.ps1` y `src/integrations/self_update.rs` dependen de `studio-dev-preview`. El generador de manifiestos también exige ese tag.
- Conservar cambios sin commit: el workflow ya contiene cambios locales para releases permanentes y `Cargo.toml` está en `0.7.5-dev.1`. Integrar y probar descubrimiento seguro de prereleases, firma, instaladores y actualización antes de publicar; no publicar `admin` privado. `origin/main` incluye licencia posterior a `dev`; `vdev` local es antepasado de `dev`.


## Canales estable y dev separados (2026-12-06)

- Cargo.toml pasa a `0.7.5-dev.1`; la estable sigue siendo `v0.7.4` (tag y release intactos). `release.yml` exige `X.Y.Z-dev.N` en el canal dev, mantiene `studio-dev-preview` como feed y crea además la prerelease permanente `dev-<versión>-<sha7>` con notas (commits desde la última estable). `is_newer` compara prereleases numéricamente.
- Regla: para que las máquinas en dev reciban algo, subir `N` en cada push a `dev`. Estable: versión `X.Y.Z` + tag `vX.Y.Z` desde `main`, nunca desde `dev`.
- Pendiente: llevar estos cambios a `dev` (no a `admin` solamente), verificar el workflow en GitHub (`gh` sin autenticar aquí), y pasar el cambio de la PC al canal dev con `install.sh --channel dev` tras la primera publicación. Sin commit ni push hechos.

> Historial anterior: `.ai/history/HANDOFF.md` (no se lee al iniciar un chat).

## Último cambio

- El test de recuperación del ProcessManager usa un handle simulado. Cubre persistencia, recuperación y selección del terminador sin iniciar un subprocess de larga duración, eliminando la espera de `taskkill` en Windows.
- El test de recuperación del ProcessManager ahora parchea el terminador correspondiente a la plataforma. En Windows evitaba un bloqueo al no ejecutar `taskkill` sobre el proceso largo de prueba.
- Los tests de ciclo de vida de la TUI esperan la finalización de acciones, dashboard y consola con un límite de 5 segundos, en vez de usar sleeps de 200–400 ms. Esto evita cerrar la app de prueba antes de que Textual procese el worker, como ocurrió en CI de Windows/Python 3.11 y 3.12.
- Corregido el eje del layout `Agentes`: encabezado y panel de uso ocupan el ancho; la orientación solo organiza los agentes.
- `agents_tab_layout` ahora genera el formato pane-only que espera `zellij action new-tab --layout`, y el adapter pasa el nombre con `--name`.
- La pestaña y los panes se crean desde el worker de attach después de que el cliente conecte. El worker repite el foco por un intervalo corto porque una acción antes del attach no selecciona la pestaña para el cliente nuevo.
- `prepare_agents` ya no crea panes dinámicos dentro de la última pestaña restaurada. Al abrir un agente, el attach enfoca la pestaña y luego el pane solicitado.
- Corregido `--root` del panel de uso. README actualizado sobre el layout y el diálogo de confianza propio de Codex/Claude.
- Se conservan el acceso directo `A` y el arreglo de foco por ID para panes de agentes.

## Pendiente

- El usuario debe salir de la TUI abierta, ejecutar `chxstudio tui .` y pulsar `A`.
- Si ya tiene una pestaña `Agentes` creada con el layout anterior, recrear esa sesión una vez con `chxstudio run . --recreate`. Claude Code puede pedir que se confirme su propia confianza de carpeta.

## Validación

- `UV_CACHE_DIR=/tmp/chichan-tech-lead-uv-cache uv run pytest tests/workspace/test_process_manager.py` (13 passed).
- `python -m compileall src tests scripts` (correcto).
- `UV_CACHE_DIR=/tmp/chichan-tech-lead-uv-cache uv run pytest` (165 passed, 1 skipped).
- `UV_CACHE_DIR=/tmp/chichan-tech-lead-uv-cache uv run pytest tests/workspace/test_process_manager.py` (13 passed).
- `python -m compileall src tests scripts` (correcto).
- `UV_CACHE_DIR=/tmp/chichan-tech-lead-uv-cache uv run pytest` (165 passed, 1 skipped).
- `python -m compileall src` (correcto).
- `UV_CACHE_DIR=/tmp/chichan-tech-lead-uv-cache uv run pytest tests/tui/test_lifecycle.py` (16 passed).
- `UV_CACHE_DIR=/tmp/chichan-tech-lead-uv-cache uv run pytest` (165 passed, 1 skipped).
- `UV_CACHE_DIR=/tmp/chxchx-uv-cache uv run --no-sync python -m compileall src`
- `UV_CACHE_DIR=/tmp/chxchx-uv-cache uv run --no-sync pytest` (165 passed, 1 skipped).
- Zellij real, sesión existente con Terminales: el attach agregó `Agentes`, mostró 4 panes (header 2×164, uso 8×164, agentes 27×82), imprimió contenido en ambos y enfocó Codex.
- Inicio real de las CLIs configuradas: Codex mostró su TUI y Claude pidió confirmar la confianza de la carpeta. Las sesiones de smoke test se eliminaron.
- `git diff --check`.
