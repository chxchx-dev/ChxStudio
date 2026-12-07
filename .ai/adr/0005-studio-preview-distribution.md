# ADR 0005: Distribución experimental de ChxStudio

- Estado: Reemplazada por ADR 0013
- Fecha: 2026-10-14

La decisión original publicaba un release rodante desde `dev`, reutilizaba el tag
`studio-dev-preview` y copiaba el manifiesto como `studio-preview.txt`. Esa decisión
se retiró: la rama `dev` integra cambios, `vdev` publica cada versión experimental
con un tag inmutable `dev-X.Y.Z-dev.N`, y `main` publica las versiones estables
`vX.Y.Z`. Los detalles vigentes están en
[ADR 0013](0013-release-channels-and-installers.md).
