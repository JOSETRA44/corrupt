# ADR 0001: Rust, DuckDB y PDFium

**Estado:** aceptado · 2026-12-28

**Decisión.** Rust para dominio, descargas, CLI y MCP. DuckDB (C++) para los cruces. PDFium (C++) para leer PDF. Reglas en SQL.

**Por qué**
- Un mes del OECE son 205 MB de JSON. Rust lo lee en flujo, registro por registro, sin cargarlo entero.
- Las reglas comparan millones de filas entre pares. Un motor columnar vectorizado en C++ lo hace mejor que código propio, y SQL permite que un periodista de datos lea la regla.
- PDFium es el motor de Chrome: tolera los PDF defectuosos que abundan en el SEACE.

**Descartado**
- Ensamblador: el tiempo se va en la red y en motores que ya usan instrucciones vectoriales. No hay un cuello de botella propio que lo justifique.
- Compilar DuckDB desde el código: varios GB y muchos minutos sin beneficio. Se usa el binario oficial con SHA-256 fijado.
- Cardinal como dependencia directa: varios de sus indicadores necesitan las ofertas económicas, que el OECE no publica. Se retomará al extraerlas de las actas.
