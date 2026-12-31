# Agregar una regla

No hace falta tocar Rust. Crea dos archivos con el mismo nombre en `reglas/`, o en una carpeta tuya con `--reglas-propias`:

1. `mi-regla.toml`: la ficha pública. El programa rechaza una regla sin explicaciones inocentes, sin pasos de verificación o cuyo texto no sea una pregunta. También exige `requiere`: **todas** las fuentes cuyas tablas lee la consulta. Por ejemplo, `["oece"]` si toca `proceso`, `adjudicacion` o `contrato`, o `["ordenes"]` si solo lee `orden`. Si falta una de ellas, la regla dice «no disponible» en vez de «sin alerta». Una prueba comprueba que cada tabla leída tenga su fuente declarada.
2. `mi-regla.sql`: un `SELECT` que devuelve estas columnas, con estos nombres; el orden no importa:
   `ocid, entidad_id, entidad, sujeto_id, sujeto, valor, referencia, detalle, monto, fecha`

Los umbrales van en `[parametros]` y se usan como `{{nombre}}`. `detalle` es una frase con las cifras exactas.

Las reglas de `reglas/` van dentro del binario: recompila antes de `corrup analizar`. Con `--reglas-propias` no hace falta.

La ficha lleva `norma` (Ley 32069) y `norma_anterior` (el mismo punto en el TUO de la Ley 30225, para lo convocado antes del 22-04-2025). Una prueba exige las dos.

Luego añade en `crates/infra/tests/reglas.rs` un caso que deba alertar y otro que no, y nómbrala en el README. Añade también sus datos con empates en `con_empates`: `el_id_no_depende_del_orden_de_los_datos` falla si no están, y exige que el orden de las filas no cambie el `id`, el sujeto ni el detalle. Desempata con el id en vez de usar `any_value`.

Antes de fiarte de una columna, mira qué significa en el [ADR 0002](adr/0002-significado-de-los-datos.md) y qué trampas tiene en [conocimiento](conocimiento.md). `detalle` afirma algo sobre una empresa: escribe solo lo que el dato prueba. Si cambias lo que detecta o afirma, sube `version`.
Toda regla nace `experimental`; pasa a `validada` cuando se mide su precisión sobre casos revisados a mano.
