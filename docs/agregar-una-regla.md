# Agregar una regla

No hace falta tocar Rust. Crea dos archivos con el mismo nombre en `reglas/`, o en una carpeta tuya con `--reglas-propias`:

1. `mi-regla.toml`: la ficha pública. El programa rechaza una regla sin explicaciones inocentes, sin pasos de verificación o cuyo texto no sea una pregunta.
2. `mi-regla.sql`: un `SELECT` que devuelve estas columnas, con estos nombres; el orden no importa:
   `ocid, entidad_id, entidad, sujeto_id, sujeto, valor, referencia, detalle, monto, fecha`

Los umbrales van en `[parametros]` y se usan como `{{nombre}}`. `detalle` es una frase con las cifras exactas.

Luego añade en `crates/infra/tests/reglas.rs` un caso que deba alertar y otro que no, y ejecuta `corrup analizar`.
Toda regla nace `experimental`; pasa a `validada` cuando se mide su precisión sobre casos revisados a mano.
