# 2026-12-28: el disco quedó con 290 MB libres

**Qué pasó.** Al analizar tres años de órdenes (10,9 millones), `fraccionamiento` agotó la memoria y DuckDB volcó al disco hasta casi llenarlo.

**Por qué.** La regla aplicaba filtros de texto a todas las órdenes, y DuckDB no tenía tope de disco temporal.

**Qué se hizo.** Se borraron los intermedios de compilación del propio proyecto, en `target/`. La regla se reescribió: primero reduce candidatos y después mira el texto. Ahora tarda 9,4 s.

**Qué lo evita ahora.** Tope de 1 GB de disco temporal y 2 GB de memoria (`LIMITES` en `almacen.rs`). Los archivos masivos se borran tras cargarlos.

**Para quien siga.** Una compilación ocupa ~1,3 GB: mira el espacio libre antes. No borres nada fuera de `target/` sin preguntar.
