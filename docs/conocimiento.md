# Lo que no se deduce del código

Cada punto costó una medición o un fallo. Los significados de campos del OECE están en el [ADR 0002](adr/0002-significado-de-los-datos.md) y lo propio de cada fuente en [fuentes](fuentes.md).

## Las compras peruanas
- Un **proceso** (OCID) puede reunir **varias convocatorias**: si la primera queda desierta, la segunda sigue en el mismo OCID y las listas se mezclan.
- Los **contratos menores** (hasta 8 UIT) no exigen concurso. La UIT cambia cada año: 5 150 (2024), 5 350 (2025), 5 500 (2026) y 5 700 (2027, DS 325-2026-EF). **Cada diciembre o enero hay que añadir la del año nuevo** en `reglas/fraccionamiento.toml` y en su SQL, citando el decreto. Sin ella, la regla falla con un error que nombra el año, en vez de quedarse callada (DT-011 pagada).
- La Ley 32069 rige desde el **22 de abril de 2025**: a los 90 días del día siguiente a la publicación de su reglamento (DS 009-2025-EF, El Peruano, 22-01-2025; Vigésima Novena Disposición Complementaria Final). El OECE da la Ley 30225 por vigente hasta el 21-04-2025. Los procedimientos convocados antes siguen con la ley de su convocatoria (Cuarta Disposición Complementaria Transitoria). **Los umbrales que usan las reglas son los mismos en las dos leyes** (DT-007, comprobado el 2026-12-31):

  | Umbral (regla) | TUO de la Ley 30225 (DS 082-2019-EF, El Peruano, 13-03-2019), hasta el 21-04-2025 | Ley 32069, desde el 22-04-2025 |
  |---|---|---|
  | Contrato menor: hasta 8 UIT (`fraccionamiento`) | Art. 5.1.a: «iguales o inferiores a ocho (8) UIT, vigentes al momento de la transacción» | Art. 34.1: «iguales o inferiores a ocho UIT, vigentes al momento de la contratación» |
  | Prohibido fraccionar (`fraccionamiento`) | Art. 20, incluido «dar lugar a contrataciones iguales o inferiores a ocho (8) UIT» | Art. 50.1, incluido «dando lugar a contratos menores» |
  | Adicionales de bienes y servicios: 25 % (`monto-crece`) | Art. 34.3: «hasta por el veinticinco por ciento (25%) del monto del contrato original» | Art. 64.1: «hasta por el 25 % del monto del contrato original» |
  | Adicionales de obra: 15 % (`monto-crece`) | Art. 34.4: 15 %; más allá, hasta 50 %, con autorización previa de la Contraloría (34.5) | Art. 64.2: 15 % en obras de **solo construcción**; más allá, el titular hasta 30 % y la Contraloría hasta 50 % (64.3) |

  Las fichas citan las dos leyes (`norma` y `norma_anterior`), y el expediente elige por la fecha de convocatoria (DT-020).

  Los artículos 5, 20 y 34 del TUO no cambiaron desde el DL 1444 (2018) hasta su derogación, según el texto con modificatorias que publica el OECE. Lo que sí cambia cada año son los márgenes de cada procedimiento de selección (leyes de presupuesto, como la 32185 para 2025), y ninguna regla los usa. Fuentes: el TUO tal como se publicó en El Peruano (copia en gob.pe), la «Ley N° 30225 y modificatorias» del OECE (gob.pe) y el texto consolidado de la Ley 32069 del Congreso.
- Llegar **justo al 25 %** de adicional es legal y muy frecuente. Una regla que avise ahí genera ruido.
- El monto final puede sumar adicionales y **contratación complementaria**, que tiene su propio límite.
- Muchas órdenes que derivan de un concurso están registradas con el tipo equivocado, como si no lo hubiera. Por eso `fraccionamiento` descarta por texto (`descarta`) y no solo por tipo.
- La **misma orden** puede aparecer repetida con otro estado.
- Los pagos mensuales de locación a personas naturales parecen fraccionamiento y no lo son.
- En las descripciones de las órdenes, las primeras palabras suelen ser de **trámite** («OFICIO N° …», «ANEXO 5 … META 197», «la presente orden tiene por objeto…») o de **destino** («… para el hospital …»), no del objeto. Agrupar por ellas une compras distintas ([SPEC-0002](specs/SPEC-0002-validar-reglas.md#fase-1)).
- Los recibos de agua y luz llegan como «servicio de energía eléctrica correspondiente al mes…», no solo como «consumo» o «suministro».
- Razones inocentes habituales de una sola oferta: mantenimiento de una marca concreta, telefonía, seguros y segundas convocatorias.
- El código de un **consorcio** suele no ser un RUC. Crúzalo con la tabla `consorcio`: trae a los integrantes de cerca del 90 % de los que ganaron y de casi ninguno de los que perdieron ([SPEC-0026](specs/SPEC-0026-consorcios.md)).
- **Una empresa y su consorcio en el mismo ítem son la misma oferta**, contada dos veces por CONOSCE. No es una empresa compitiendo consigo misma ([OBS-0003](observaciones/OBS-0003-oferta-duplicada-del-consorcio.md)).

- Los XLSX de órdenes de CONOSCE traen saltos de línea y retornos de carro **dentro** de las descripciones (unas 9 000 por mes). Quien los pase a CSV debe fijar el fin de línea; el detector de DuckDB se confunde.

## Los documentos
- Las **actas** casi siempre vienen en ZIP; los **contratos**, a menudo como imágenes escaneadas.
- En los ZIP del SEACE hay dos clases de PDF: el **acta** que redacta la entidad (formato libre, a veces escaneada) y el **reporte** que genera el sistema (formato fijo, texto limpio). Para extraer datos, usa el reporte.
- En esos reportes el texto sale pegado y desordenado: `18:20486751151` es una hora seguida de un RUC. Exigir un espacio antes del RUC pierde postores.
- El OCR acierta en párrafos y falla en tablas, sellos y firmas. Un RUC leído por OCR se valida con su dígito verificador antes de usarlo.
- Las firmas digitales visibles incluyen DNI. No los guardes ni los muestres.
- **Qué respuesta habla del sitio y cuál de un documento** (DT-018, `resiliencia::pausa_del_sitio`): un 401, un 403 o una página de verificación humana dicen que el sitio rechaza al programa, así que se pausa todo el sitio 6 h para todo el equipo. Un 429 persistente pide bajar el ritmo: se pausa lo que diga Retry-After (15 min a 24 h; 1 h si no lo dice). Un 404 o 410 es solo ese documento: no se pausa nada. Un 5xx o la falta de respuesta son pasajeros y los cuenta el cortacircuito (3 seguidas, 15 min). El estado de cada sitio vive en `ritmo/` dentro de la carpeta de datos.

## DuckDB 2.0
- La sintaxis de lambda es `lambda x: …`; la flecha `->` está retirada.
- Los filtros de texto se adelantan y se aplican a **todas** las filas aunque los escribas después. Con 10,9 millones de órdenes agota la memoria: corta con una CTE `MATERIALIZED`.
- En los cruces, empieza por la tabla que deja pocas filas. `socios-comunes` y `fraccionamiento` agotaron la memoria hasta cambiar el orden.
- **Un solo proceso escribe.** Mientras corre `sync` o `analizar`, nadie más abre la base.
- Los límites (2 GB de memoria, 1 GB de disco temporal) son a propósito: si una consulta los supera, reescríbela; no los subas.
- **Una llamada ejecuta todas sus sentencias**, aunque se prepare: `SELECT 1) t; DROP …; SELECT (…` cuela un `DROP` dentro de cualquier envoltorio `SELECT * FROM (…)`. Por eso `corrup_sql` pasa antes la consulta por `json_serialize_sql` y exige un único SELECT. La conexión de solo lectura no basta: deja crear objetos temporales.
- Lo que va al detalle o al sujeto de una alerta entra en su `id`, así que debe salir igual en cada corrida. `any_value` y `arg_max` con empate se quedan con la fila que llegó primero. Desempata con una clave compuesta, como `arg_max(proveedor_id, (monto, proveedor_id))`, o usa `min`. Una suma `DOUBLE` cambia con el orden de los hilos y, al imprimirse, puede saltar un céntimo: si la muestras, suma en `DECIMAL(38, 6)`. Una regla nueva entra en `el_id_no_depende_del_orden_de_los_datos` con sus empates (DT-012, DT-013).

## Compilar y ejecutar
- DuckDB y PDFium son DLL ya compiladas en `vendor/` (compilarlas tardaba demasiado). `build.rs` las copia junto al ejecutable **solo si cambiaron**, porque Windows no deja reemplazar una DLL en uso.
- Si el servidor MCP está abierto en un cliente, el `.exe` queda bloqueado y la compilación falla al final. Ciérralo antes.
- El OCR usa el de Windows (`Windows.Media.Ocr`) y necesita el paquete de **español**. En GitHub Actions no está, así que las pruebas de imagen usan inglés.
- Las fichas de documentos llevan un número de versión (`LECTOR` en `documentos.rs`). Súbelo si mejoras la lectura: lo guardado se relee de la copia local, sin red.

## Dónde vive cada cosa fuera del repositorio
En `%LOCALAPPDATA%\corrup` (o `CORRUP_HOME`): `corrup.duckdb`, `documentos/` (original y ficha JSON, con el SHA-256 de la URL como nombre) y `fuentes/` (temporal: se vacía tras cargar). Todo se puede volver a generar, **menos los documentos que el SEACE retire**: esa copia es evidencia.
