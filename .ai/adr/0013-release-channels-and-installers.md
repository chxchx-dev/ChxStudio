# ADR-0013: Canales de release e instaladores por sistema

- Estado: Aceptada (Windows, macOS, NSIS y publicación real pendientes de validar en CI)
- Fecha: 2026-11-03
- Relacionada: ADR 0005 (distribución del preview)

## Contexto

El preview se instalaba con scripts distintos por sistema (`install-studio.sh`,
`install-studio.ps1`, `Setup.exe`), solo existía el canal rodante `studio-dev-preview` y el
manifiesto se armaba con un bloque embebido en el CI. No había versión estable, ni desinstalador,
ni forma de probar los instaladores sin publicar.

## Decisión

- **Tres ramas y dos canales de descarga.** `main` publica `stable` con tags `vX.Y.Z`; `dev` integra
  cambios aprobados; `vdev` publica builds experimentales con versión `X.Y.Z-dev.N` y tag inmutable
  `dev-X.Y.Z-dev.N`. Cada build experimental incrementa `N`. La versión de `vdev/Cargo.toml` permite
  a los instaladores resolver el tag sin una referencia móvil. Conviven en carpetas distintas
  (`stable-X.Y.Z`, `dev-<commit12>`; en macOS `ChxStudio[ Dev]-<sufijo>.app`) y con launchers distintos
  (`chxstudio`, `chxstudio-dev`).
- **Un manifiesto, un generador.** `scripts/release_assets.py` copia los paquetes y escribe
  `studio-manifest.txt` (esquema 1: canal, tag, commit, versión, `asset.*`, `sha256.*`) y `SHA256SUMS`.
  Cada release experimental conserva su propio tag y assets; no existe tag móvil. El CI usa solo este script.
- **Un instalador por familia** (`install.sh` para Linux/macOS, `install.ps1` para Windows), publicados
  como assets del release y accesibles por `releases/latest/download/…`. Opciones comunes: canal,
  versión, `--update`, `--cli-only`, `--uninstall`, `--dry-run`. Verifican el SHA-256 de cada descarga
  contra el manifiesto antes de instalar, instalan en el perfil del usuario (sin administrador), usan
  carpetas por versión con marcador `.chxchx-managed`, conservan la versión anterior y **nunca
  sobrescriben rutas, launchers, accesos o shims que no lleven su marcador**. Desinstalar quita solo lo
  administrado y no toca `~/.chxstudio` ni `.ai/`.
- **Linux**: TGZ + entrada `.desktop` + icono; familias por `ID`/`ID_LIKE` (Debian/Ubuntu, Fedora/RHEL);
  se comprueba glibc ≥ 2.35. **Windows**: ZIP, accesos en el menú Inicio, entrada en *Aplicaciones
  instaladas* (HKCU), `PATH` de usuario editado en el registro. `Setup.exe` (NSIS) solo empaqueta `install.ps1`.
- **Origen de pruebas.** `CHXSTUDIO_TEST_BASE` redirige las descargas, pero solo a `http://127.0.0.1` o
  `localhost`. El CI (`installer-smoke`) sirve el release preparado desde localhost y ejecuta
  instalar → lanzar `--version` → actualizar → desinstalar en Ubuntu, macOS (ambas arquitecturas) y Windows.
- **Actualizador de Studio** sigue el canal de la instalación en curso y reconoce ambos nombres de
  carpeta; reescribe el launcher y el shim `chxstudio` solo si son de ChxStudio.
- **Versión única.** `pyproject.toml` manda: CMake la lee y Studio responde `--version` sin abrir ventana.
- **Firma preparada, desactivada.** `scripts/sign-windows.ps1` (Authenticode) y `scripts/sign-macos.sh`
  (Developer ID, notarytool, staple) se ejecutan en CI solo si existen los secretos; hasta entonces los
  paquetes salen sin firmar y el README lo dice.

## Consecuencias

- Publicar una versión estable es empujar un tag `vX.Y.Z` desde un commit de `main`. Publicar una versión
  experimental requiere incrementar `X.Y.Z-dev.N` en `vdev`; su release crea el tag permanente correspondiente.
- El SHA-256 del manifiesto protege contra descargas corruptas, no contra quien controle el release: la firma
  de código es el siguiente paso cuando haya certificados.
- Los scripts de Windows y los flujos de macOS no se pudieron ejecutar localmente; hasta que pase
  `installer-smoke` en CI se consideran sin verificar.
