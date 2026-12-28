# ADR 0002: Qué significan de verdad los campos del OECE

**Estado:** aceptado · 2026-12-28 · Comprobado sobre 71 161 procesos de enero a noviembre de 2026

- `tenderers` son los **inscritos**, no los postores. Quien se inscribió y no ofertó aparece con nombre e identificador al azar.
- `numberOfTenderers` sigue a las **ofertas**. Ejemplo: 30 inscritos, 24 anónimos y 6 ofertas. En los procesos competitivos adjudicados coincide exactamente con las empresas identificadas en 39 316 de 39 754 casos (98,9 %).
- El resto parecen procesos con **varias convocatorias**: la lista acumula empresas de todas y el número es de la última (comprobado a mano en un solo caso, `2026-2426-60`). En ellos no se puede afirmar quién compitió con quién.
- Una regla que contara `tenderers` no detectaría casi ningún postor único.
- `tenderPeriod` termina el mismo día de la publicación en casi todos los casos: **no sirve** para medir plazos. Se usa publicación → buena pro.
- `implementation.finalValue` existe en muy pocos contratos (31 de 2 468 en noviembre).
- No existen `bids` ni `amendments`: las ofertas económicas y las adendas solo están en los documentos.
- La huella SHA-256 oficial corresponde al JSON interior, no al ZIP.
- CONOSCE publica solo las sanciones **vigentes** y la conformación societaria **vigente**.
- SUNAT rechaza la consulta automática de RUC (HTTP 403). No se elude: la fecha de creación de la empresa queda como «no disponible».

## Desde dónde se puede cargar
Probado el 2026-12-28: el portal del OECE rechaza las conexiones desde los servidores de GitHub Actions, aunque CONOSCE las acepta. No se intenta esquivar ese bloqueo. La carga se hace desde un equipo propio y la nube solo ejecuta pruebas con datos inventados.
