# Contribuir

1. Lee [`AGENTS.md`](AGENTS.md) y [`constitution.md`](constitution.md), que manda sobre cualquier decisión. Se trabaja según [`docs/metodo.md`](docs/metodo.md).
2. Prepara el entorno: `scripts/preparar.ps1` y `cargo test --release --workspace`.
3. Una regla nueva necesita ficha, SQL, un caso que alerte y otro que no.
4. Las pruebas no usan red. Un cambio de arquitectura necesita un ADR.
