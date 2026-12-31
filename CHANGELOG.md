# Cambios

## [Sin publicar]
### Corregido
- DT-014: `proveedor-sancionado` (v2) describe cada sanción que regía el día de la buena pro con lo que trae la lista: «R-3, desde 2010-01-01, sin fecha de fin en la lista; R-4, desde 2026-01-15 hasta 2026-12-31». La v1 mostraba solo la de inicio más reciente, con la fecha de fin más lejana de cualquiera, y llamaba «definitiva» a la que no tenía fin, algo que la lista no dice. Lo que detecta no cambia: con las 9 802 sanciones reales de CONOSCE (corte 2026-12-26) y 78 416 adjudicaciones inventadas, v1 y v2 dan las mismas 14 405 alertas, iguales en todo salvo el detalle. En esa simulación, 4 855 alertas tenían más de una sanción vigente y en 702 el texto viejo daba fecha de fin aunque regía una sanción sin ella. La ficha corrige su límite: la lista no trae solo las vigentes, sino también las cumplidas desde el 2022-12-26 (6 886 de 9 802 filas). La v1 tenía 0 casos revisados, así que el cambio de versión no invalida ninguna medida (CA-5).
- DT-013: la promesa de DT-012, «mismos datos, mismo id», vale para las ocho reglas. Cinco elegían al azar ante un empate, según el orden en que DuckDB leyera las filas: `postor-unico` y `plazo-corto`, al ganador si dos empataban en monto; `monto-crece`, al miembro de un consorcio; `concentracion`, el «proceso mayor» si varios empataban, además del nombre del proveedor y la entidad cuando se escriben de dos formas; `proveedor-sancionado`, la resolución si dos empiezan el mismo día. Ahora desempata el id (o el nombre), y `concentracion` suma en decimal. `socios-comunes` duplicaba la alerta, con el mismo `id`, cuando un RUC aparecía con dos nombres entre los postores: ahora sale una. Lo que detecta cada regla no cambia, ni su versión. **En los casos con empate, el `id`, el sujeto o el proceso mostrado pueden diferir de los de una corrida anterior**, que eran al azar. No se pudo contar cuántos son con datos reales: esas reglas leen el OECE, que responde 403 a este equipo. Una prueba con datos inventados carga las filas de cada regla en un orden y en el inverso, y exige las mismas alertas sin `id` repetidos.
- DT-011: `fraccionamiento` conoce la UIT de 2027 (S/ 5 700, DS 325-2026-EF, El Peruano, 30-12-2026). Un año sin UIT ya no deja el tope vacío ni calla la regla: `corrup analizar` falla con «falta la UIT de AAAA. Añade uit_AAAA…». Con las órdenes de 2024 a 2026 da las mismas 23 104 alertas. La suma que muestra el detalle ahora es exacta (decimal): antes, al caer justo en medio céntimo, el texto podía cambiar entre corridas y, desde DT-012, también el `id`. Le pasaba a 1 o 2 alertas de 23 104 por corrida. Ahora tres corridas dan los mismos `id`. Frente a la versión anterior cambian 4 detalles, solo en el último céntimo impreso.
- DT-012: el `id` de alerta incluye el detalle. Antes, dos alertas del mismo par con la misma fecha compartían `id`: en `fraccionamiento` v2, de 2024-01 a 2026-11, 23 104 alertas tenían 22 306 `id` (703 repetidos). Ahora tiene 23 104. Además, `corrup alertas`, que agrupa por `coalesce(ocid, id)`, juntaba en una fila dos alertas distintas de `fraccionamiento`. **Cambian los `id` de todas las reglas**: el orden `md5('muestra1' || id)` de `validar.py regla` ya no reproduce las muestras del 2026-12-28 (sus OCID siguen registrados en `validacion.md`). Las muestras selladas de SPEC-0002 no usan el `id` y siguen valiendo.
- DT-003: `faltantes()` exige solo las fuentes que cada regla declara en `requiere`. `fraccionamiento` corre con las órdenes de CONOSCE aunque el OECE no responda. Las siete reglas que leen tablas del OECE lo declaran (`"oece"`) y, sin él, siguen diciendo «no disponible: falta cargar oece». Una regla sin `requiere` se rechaza, y una prueba comprueba que cada tabla que lee el SQL tenga su fuente declarada.
- `validar.py` y su prueba dicen con claridad cuándo falta el paquete `duckdb` o cuándo el programa llamado no devuelve JSON, en vez de fallar con un `JSONDecodeError`.
- `fraccionamiento` (v2) toma el tema del objeto de la orden, no del destino («… para el hospital»), de la fórmula de trámite («la presente orden tiene por objeto…») ni de los códigos de documento; ya no cuenta recibos de agua y luz, actualizaciones de órdenes ni reconocimientos de deuda. En una muestra sellada de 40 alertas, lo que afirma se sostiene en 38 (IC95 83–99 %), frente a 33 de la v1 (67–93 %), y conserva las 33 preguntas en pie de la v1. Alertas de 2024-01 a 2026-11: 25 369 → 23 104 (SPEC-0002, fase 1).
- `postor-unico` y `socios-comunes` (v2) ya no llaman «ofertas» a los postores que cuenta el OECE: en 20 de 21 procesos revisados son más que las ofertas reales. La detección no cambia todavía (OBS-0001).
### Añadido
- `validar.py sellar` y `abrir`: muestras selladas para cualquier regla usando el binario, en la mitad de prueba por OCID y con caja «no verificable». La medida de `monto-crece` v2 queda fijada (SPEC-0002, fase 4). No se ejecutó aquí: necesita el OECE, que responde 403.
- `scripts/pruebas/probar_validar.py`: prueba de punta a punta con un sustituto del binario. Corre en GitHub Actions.
- Prueba de una v3 de `fraccionamiento` (raíz singular y grupos por obra), con muestras selladas (SPEC-0002, fase 3). Lo nuevo se sostiene en 30 de 30 (IC95 88–100 %), pero la regla de decisión fijada no se cumplió: escapes 20/40 frente a 14/40 de la v2. **Sigue la v2.** La candidata queda en `docs/candidatas/` y su prueba, con `#[ignore]`.
- `medir.py sellar-nuevas`.
- Medida de lo que `fraccionamiento` no ve (SPEC-0002, fase 2): en 14 de 40 celdas sin alerta tomadas al azar había una pregunta en pie (IC95 21–52 %); la sensibilidad estimada de la v2 es 53 % (43–65 %). `medir.py sellar-celdas` y `abrir-celdas`.
- `scripts/medir.py`: carga las órdenes de CONOSCE sin el binario y en cualquier sistema, ejecuta el SQL de `reglas/` tal cual (reproduce las 25 369 alertas del binario), y saca muestras selladas por mitades fijas de ajuste y prueba, con hoja ciega, llave aparte e intervalo exacto.
- DT-012: el `id` de alerta se repite dentro de una misma regla.
- Documentación para continuar el proyecto: `AGENTS.md`, método por especificaciones, conocimiento, fuentes, invariantes, observaciones, incidentes y specs.
- `scripts/validar.py` y `scripts/probar_mcp.py`. Una prueba vigila que la documentación no cite enlaces, pruebas ni reglas inexistentes.
- OCR local para páginas escaneadas (Windows, hasta 300 por documento), marcadas con `ocr`. Lo ya descargado se relee sin bajarlo.
- Pruebas en GitHub Actions.
### Cambiado
- `fraccionamiento` cabe en memoria con tres años de órdenes, y las consultas no usan más de 1 GB de disco temporal.
- `monto-crece` (v2) ya no avisa de contratos que llegan justo al tope legal del 25 %.
- Los archivos masivos se borran tras cargarlos: la base conserva su URL, fecha y huella.
- Las fuentes vigentes no se vuelven a bajar; las listas de sanciones y socios caducan a los 7 días.

## [0.1.0] - 2026-12-28
### Añadido
- Carga incremental y verificada del OECE; sanciones, socios y órdenes de compra de CONOSCE.
- Ocho reglas experimentales con ficha pública y pruebas.
- Lectura de documentos por página con copia local y huella.
- CLI con el contrato ARSENAL-SPEC y servidor MCP con diez herramientas.
- Informes neutrales y borradores de solicitud de información.
