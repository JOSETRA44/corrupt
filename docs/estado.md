# Estado y rumbo

Actualizado el 2027-01-01. Si cambias algo de aquí, cambia también la fecha.

## Qué funciona

| Etapa | Estado | Detalle |
|---|---|---|
| 1. Bases | hecha | Constitución, capas, pruebas, CI |
| 2. Datos | hecha | OECE mensual; sanciones, socios y órdenes de CONOSCE |
| 3. Reglas | **experimentales** | Trece reglas; solo las seis de fraccionamiento tienen 30 o más casos revisados ([fase 1](specs/SPEC-0002-validar-reglas.md#fase-1)) |
| 4. Documentos | a medias | Lee PDF, ZIP y escaneados. Aún no extrae ofertas, adendas ni firmantes como datos |
| 5. Agente | hecha | Quince herramientas MCP de solo lectura, y una consola navegable (`corrup` sin comando) con las mismas consultas ([SPEC-0019](specs/SPEC-0019-consola-y-territorio.md)) |
| 6. Solicitudes de información | a medias | Redacta el borrador; no envía ni sigue el plazo |
| 7. Ampliación | sin empezar | Congreso, obras, declaraciones juradas, aportes de campaña |

Base local medida el 2026-12-30 (enero de 2024 a noviembre de 2026): 230 839 procesos, 10,9 millones de órdenes, 9 802 sanciones y 1,5 millones de vínculos societarios, en 1,5 GB. `corrup analizar` tarda unos 14 s. Las cifras de `fraccionamiento` y `fraccionamiento-repartido` se contaron con `medir.py` y el 2027-01-01 las repitió el binario real de Linux, alerta por alerta. Lo mismo vale para `fraccionamiento-corte-de-mes`, `fraccionamiento-persona` y `fraccionamiento-repartido-corte-de-mes` ([validación](validacion.md#conteo-con-el-binario-real-de-las-cinco-reglas-de-fraccionamiento-2027-01-01)). Tras SPEC-0021, el binario repitió también las versiones nuevas (v8, v3 y v2), alerta por alerta ([validación](validacion.md#conteo-con-el-binario-real-de-las-versiones-de-spec-0021-2027-01-01)).

| Regla | Alertas | Confianza |
|---|---|---|
| `postor-unico` | 1 622 | Lo que señala es cierto (8 de 8), pero se le escapa la mayoría: OBS-0001 |
| `socios-comunes` | 1 203 (v3) | Las dos empresas ofertaron al mismo ítem, según CONOSCE (SPEC-0001); antes eran 5 506 sin comprobarlo. En 952, una ganó. Precisión sin medir |
| `monto-crece` | 2 220 | La v1 acertó 6 de 8 por completo. La v2 sigue sin medir: necesita el OECE y los documentos del SEACE. Su muestra está fijada y lista ([fase 4](specs/SPEC-0002-validar-reglas.md#fase-4)) |
| `fraccionamiento-repartido` | 12 517 (v8) | Nueva: la misma compra repartida entre 2 o 3 proveedores, que `fraccionamiento` no ve. Con la v5, de 2 o 3 proveedores (bienes, servicios sobre bienes o locales y mantenimiento de vehículos): pregunta en pie en 42 de 50 (IC95 71–93 %, SPEC-0012). De 4 a 6 proveedores: 41 de 50 (IC95 69–91 %, SPEC-0011; pasó por un caso). La v6 quita 293 de temas solo de trámite: en 30 de ellas, 9 en pie (IC95 15–49 %, SPEC-0015). La v7 devuelve 81 de nombres de proyecto u obra: 22 de 27 en pie (IC95 62–94 %, SPEC-0016). La v8 usa la lista unida de temas sin objeto y quita 107 (SPEC-0021) |
| `fraccionamiento` | 23 104 (v2) | Precisa pero poco sensible: la afirmación se sostiene en 38 de 40 al azar (IC95 83–99 %), pero solo ve ~53 % (IC95 43–65 %) de las celdas con pregunta ([fase 2](specs/SPEC-0002-validar-reglas.md#fase-2)). Con las otras reglas de fraccionamiento, la familia ve ~70 % (59–83 %), o ~59 % si se exige que la alerta incluya 2 órdenes de la celda (SPEC-0022) |
| `fraccionamiento-corte-de-mes` | 2 853 (v3) | Nueva: la misma compra de un proveedor en 30 días, partida por el cambio de mes, que `fraccionamiento` no ve. Bienes y servicios sobre bienes de la entidad, sin temas sin objeto ni pagos de lo ya servido: pregunta en pie en 43 de 50 (IC95 73–94 %, SPEC-0014). La v1, sin esos filtros, dio 26 de 50 (SPEC-0013). La v3 usa la lista unida y quita 70 (SPEC-0021) |
| `fraccionamiento-repartido-corte-de-mes` | 5 224 (v2) | Nueva: la misma compra repartida entre 2 y 6 proveedores y partida por el cambio de mes, que ni `fraccionamiento-repartido` ni `fraccionamiento-corte-de-mes` ven. Pregunta en pie en 43 de 50 (IC95 73–94 %, SPEC-0017, v1). La v2 usa la lista unida y quita 41 (SPEC-0021) |
| `fraccionamiento-persona` | 324 (v1) | Nueva: servicios de alquiler, transporte o alimentación que una persona con negocio cobra en varias órdenes del mismo mes. Pregunta en pie en 44 de 50 (IC95 76–94 %, SPEC-0018) |
| `fraccionamiento-anual` | 7 420 (v2) | Nueva: la misma compra de un proveedor repetida durante el año, que ningún mes ni tramo de 30 días delata. Pregunta en pie en 45 de 50 (IC95 78–97 %, SPEC-0020) |
| `plazo-corto` | 3 753 | Sin validar; marca por diseño a los más rápidos de cada grupo |
| `proveedor-nuevo` | 2 115 (v1) | Sin validar (v2 desde DT-015: el texto aclara que la lista de socios es la vigente). Usa un sustituto de la fecha de creación |
| `concentracion` | 19 | Sin validar |
| `proveedor-sancionado` | 18 (v1) | Sin validar (v2 desde DT-014: describe cada sanción vigente ese día). La lista trae las vigentes y las cumplidas hace pocos años; las más antiguas no se ven |

`fraccionamiento` conoce la UIT de 2027 (DS 325-2026-EF). Ante un año sin UIT falla y lo nombra, en vez de callar (DT-011).

Desde DT-012 cada alerta tiene su propio `id` (incluye el detalle). `corrup alertas` ya no junta en una fila dos alertas de `fraccionamiento` del mismo par y fecha. Los `id` cambiaron respecto de los de antes del 2026-12-31. Desde DT-013 eso vale en todas las reglas: un empate ya no lo decide el orden de las filas, y `socios-comunes` no duplica una alerta cuando un RUC figura con dos nombres. Lo prueba `el_id_no_depende_del_orden_de_los_datos`. En los casos con empate, el `id` o el sujeto pueden diferir de los de antes. Cuántos son no se midió: falta el OECE.

`corrup_sql` solo admite un SELECT (INV-20): antes, una consulta que cerrara el envoltorio colaba otras sentencias, y solo la configuración de solo lectura frenaba lo peligroso. Tres pruebas lo vigilan en CI. Desde DT-016, una columna llamada `t` ya no rompe la consulta.

Desde DT-001 y DT-017, varios `corrup` a la vez respetan juntos la pausa por sitio y el cortacircuito: tres fallas seguidas de cualquiera de ellos pausan el sitio para todos durante 15 minutos. Desde DT-018, un rechazo (401, 403 o captcha) pausa el sitio 6 horas para todo el equipo, y un 429 persistente lo que pida el sitio (15 min a 24 h). Un 404 no pausa nada.

Desde DT-009, cada carga de sanciones y socios conserva lo que la lista deja de publicar, con su fecha (`sancion_historia`, `socio_historia`). Las reglas todavía no lo usan.

Desde DT-010, recargar un mes del OECE conserva lo que cambió respecto de la versión anterior (`version_oece`), como pide la Constitución (I.3).

Los umbrales de las reglas (8 UIT, 25 % y 15 %) se comprobaron en el TUO de la Ley 30225 y en la Ley 32069: son los mismos en todo el periodo cargado, 2024–2026 (DT-007). Queda una diferencia de la ley nueva, que el 15 % de obras solo rige para las de solo construcción (DT-019).

`corrup documento` lee DOCX (y pasa por OCR las imágenes de sus páginas sin texto) y `.doc` de Word 97-2003 además de PDF, sueltos o dentro de un ZIP (DT-006, en parte). Los RAR siguen sin leerse, y un `.doc` cifrado o de Word 6 o 95 se declara ilegible. De un DOCX se leen también los encabezados y pies de página (una vez, en la página 1) y las notas al pie y al final (en la página que las llama), desde el lector 6. Sus imágenes solo pasan por OCR si son PNG o JPEG, y sus objetos incrustados no se leen.

Desde DT-008, `sync` distingue `fuente_cambio` (revisa: cambió una columna, una fecha, el tamaño o la dirección; se conservó la foto anterior) de `sin_respuesta` y de `cargado`. Las columnas nuevas se ven en `corrup estado`.

Desde DT-020, el expediente y el informe citan la norma de la ley que regía cuando se convocó el proceso: el TUO de la Ley 30225 hasta el 21-04-2025 y la Ley 32069 después. Las alertas de `fraccionamiento` son de órdenes, no de procesos: no tienen expediente, y su ficha (`corrup reglas`) trae las dos normas.

Desde SPEC-0019, `--departamento` incluye las alertas de órdenes: antes escondía 25 369 de 40 622 (62 %) en la base local. Y `corrup estado` dice qué reglas falta reevaluar (`reglas_por_reevaluar`): tras actualizar el programa hay que ejecutar `corrup analizar`.

## Qué sigue, en orden
SPEC-0001 no se puede cerrar desde un equipo al que el OECE rechace (403, 2026-12-31): necesita el equipo de la dueña o su navegador. Lo mismo vale para medir cualquier regla salvo `fraccionamiento`: todas leen tablas del OECE. `fraccionamiento` sí corre con solo las órdenes de CONOSCE (DT-003 pagada): `corrup analizar` ya no la marca «no disponible» por falta del OECE. La medida de `monto-crece` v2 está lista para ejecutarse en ese equipo.

1. [SPEC-0001](specs/SPEC-0001-ofertas-reales.md): contar ofertas reales con los reportes del SEACE. Corrige dos reglas y abre la puerta a comparar precios.
2. [SPEC-0002](specs/SPEC-0002-validar-reglas.md): medir la precisión de cada regla. `fraccionamiento` ya está medida en precisión (fase 1) y en lo que no ve (fase 2). Se probó una v3 que agrupa plurales y obras: lo nuevo se sostuvo en 30 de 30 y contiene todas las celdas de la v2, pero no pasó la regla de decisión fijada (fase 3). Sigue la v2: la dueña decidió (2026-12-31) no hacer la medida emparejada de la v3 ni reabrir la mitad de prueba (DEC-0006). Falta que una persona repita 20 casos.
3. [SPEC-0003](specs/SPEC-0003-seguimiento-de-solicitudes.md): enviar solicitudes con aprobación y seguir su plazo.
4. [SPEC-0004](specs/SPEC-0004-mas-fuentes.md): más fuentes, de compras y de otros dominios.
5. [SPEC-0005](specs/SPEC-0005-vinculos.md): análisis de vínculos. Cruza la lista pública de socios y representantes con las órdenes para ver compras repartidas entre empresas que comparten persona, que `fraccionamiento` no ve. En 35 meses hay unas 650 celdas así (307 en la mitad de prueba). La primera muestra la dejó como candidata frágil (28 de 30). La **confirmación** (2027-01-01), con solo celdas de 2 proveedores, criterio escrito antes y 50 por rama, **no la sostuvo**: 30 de 50 vinculadas (IC95 45–74 %) frente a 33 de 50 sin vínculo (51–79 %), p = 0,80. **No nace ninguna regla**: el vínculo no aporta sobre agrupar la misma necesidad entre dos proveedores cualesquiera. Esa pregunta de la línea base queda para su propia spec. Prototipo en `scripts/vinculos.py`, con su prueba en CI. DUTIC-mcp no aporta a la detección (evaluación en la spec).
6. [SPEC-0006](specs/SPEC-0006-compra-repartida.md): la pregunta de la línea base de SPEC-0005, como regla aparte, solo para bienes. Nació `fraccionamiento-repartido` (experimental): 6 485 alertas, pregunta en pie en 42 de 50 (IC95 71–93 %). Siguiente: que una persona repita 20 casos y, quizá, afinar `sin_objeto`, siempre con una medida nueva.
7. [SPEC-0007](specs/SPEC-0007-repeticion-humana.md): la repetición humana, lista para ejecutar en unos 60 minutos (40 casos, una parte C con 20 del tramo que pasó por un caso en SPEC-0011 una parte D con 20 de `fraccionamiento-corte-de-mes`, SPEC-0014, y una parte E con 20 de `fraccionamiento-repartido-corte-de-mes`, SPEC-0017). Hay 40 casos ya revisados por el agente, en una hoja sellada que no muestra su decisión, y `repetir.py abrir` calcula el acuerdo. Solo falta que una persona la revise: ninguna regla puede pasar a `validada` sin eso.
8. [SPEC-0008](specs/SPEC-0008-repartida-servicios.md): `fraccionamiento-repartido` v2 añade servicios sobre bienes o locales de la entidad: alquiler, transporte, limpieza, seguros, refrigerios y difusión. Suma 1 166 alertas; la pregunta se sostiene en 47 de 50 (IC95 84–99 %). El mantenimiento sigue fuera: el tema no distingue un vehículo de un edificio.
9. [SPEC-0009](specs/SPEC-0009-repartida-mantenimiento.md): la v3 añade el mantenimiento de vehículos y maquinaria, contando solo las órdenes que nombran uno. Suma 389 alertas; la pregunta se sostiene en 44 de 50 (IC95 76–96 %). Siguiente: afinar la lista de palabras, que confunde «extractora», «barrera vehicular» o «cisterna» de agua, con una medida nueva.
10. [SPEC-0010](specs/SPEC-0010-repartida-mas-proveedores.md): **negativo**. Ampliar la regla a celdas de 4 a 6 proveedores añadiría 5 135 alertas, pero la pregunta se sostiene en 36 de 50 (IC95 57–84 %), bajo el 80 % fijado. Queda la v3. Casi todos los fallos son temas genéricos de salud y laboratorio («reactivos», «dispositivos médicos»).
11. [SPEC-0011](specs/SPEC-0011-repartida-v5.md): la v5 endurece los temas sin objeto y la lista de vehículos, y admite de 2 a 6 proveedores: 12 836 alertas. En las celdas de 4 a 6 proveedores la pregunta se sostiene en 41 de 50 (IC95 69–91 %). Pasó la regla fijada por un solo caso; la repetición humana es lo más valioso para este tramo.
12. [SPEC-0012](specs/SPEC-0012-v5-dos-tres.md): la v5 medida donde no se había medido, en celdas de 2 o 3 proveedores, sin tocar la regla: pregunta en pie en 42 de 50 (IC95 71–93 %). Se confirma; la ficha cita esta medida en lugar de las tres anteriores a la v5. Lo que se cuela son bienes distintos bajo una palabra amplia («accesorios», «bolsas») y descripciones sin objeto; corregirlo sería una v6 con su propia medida.
13. [SPEC-0013](specs/SPEC-0013-corte-de-mes.md): **negativo**. La misma compra de un proveedor partida por el cambio de mes, que `fraccionamiento` no ve: 5 249 ventanas de 30 días, pero la pregunta se sostiene en 26 de 50 (IC95 37–66 %), bajo el 80 % fijado. Fallan sobre todo temas de salud sin objeto y pagos de lo ya servido. Siguiente posible: la misma candidata con los filtros de `fraccionamiento-repartido`, medida con una muestra nueva.
14. [SPEC-0014](specs/SPEC-0014-corte-de-mes-v2.md): nació `fraccionamiento-corte-de-mes` (v2, experimental). Es la candidata de SPEC-0013 con los filtros de `fraccionamiento-repartido`, diseñada sobre sus 50 celdas y medida en otras 50 nunca vistas: 2 923 alertas, pregunta en pie en 43 de 50 (IC95 73–94 %). Falta que una persona repita 20 casos.
15. [SPEC-0015](specs/SPEC-0015-repartida-v6.md): la v6 de `fraccionamiento-repartido` quita los temas hechos solo de trámite: 293 alertas, de las que 9 de 30 tenían la pregunta en pie (IC95 15–49 %). Reemplaza a la v5. Pero MEJORAMIENTO quita sobre todo preguntas reales (4 de 5): sacarlo de la lista sería una v7 con su propia medida.
16. [SPEC-0016](specs/SPEC-0016-repartida-v7.md): la v7 devuelve los temas de nombre de proyecto u obra (MEJORAMIENTO, AMPLIACION, EJECUCION, OBRA) que la v6 quitaba: 81 alertas, de las que 22 de 27 tenían la pregunta en pie (IC95 62–94 %), por un caso sobre el umbral. Reemplaza a la v6: 12 624 alertas.
17. [SPEC-0018](specs/SPEC-0018-casos-conocidos.md): banco de 16 casos documentados ([`casos/`](../casos/casos.json)). De los ciegos visibles en los datos, las reglas detectaban 1 de 5. Nació `fraccionamiento-persona`; `directa-inusual` y `sin-proceso-habitual` no pasaron. Siguiente: la misma compra partida a lo largo de **todo el año**, que dos casos muestran y ninguna regla mira (necesita su spec y casos ciegos nuevos), y más casos.
18. [SPEC-0017](specs/SPEC-0017-repartida-corte-de-mes.md): nació `fraccionamiento-repartido-corte-de-mes` (experimental). Es la misma compra repartida entre varios proveedores y partida por el cambio de mes, el cruce que SPEC-0013 dejó fuera: 5 265 alertas, pregunta en pie en 43 de 50 (IC95 73–94 %). Falta que una persona repita 20 casos.
19. [SPEC-0021](specs/SPEC-0021-sin-objeto-unificada.md): una sola lista de temas sin objeto (59 palabras) para `fraccionamiento-repartido`, `fraccionamiento-corte-de-mes` y `fraccionamiento-repartido-corte-de-mes`, que se habían separado al medir cada una. No añade alertas y quita 218 (107, 70 y 41). De 25 quitadas al azar, 2 tenían la pregunta en pie (IC95 1–26 %); la regla fijada pedía a lo sumo 10. Reemplaza a las tres listas: v8, v3 y v2. El binario real de Linux da las mismas alertas que `medir.py` en las tres.
20. [SPEC-0020](specs/SPEC-0020-partida-en-el-anio.md): la misma compra partida a lo largo del año. Nació `fraccionamiento-anual` (v2, experimental): 7 420 alertas, 45 de 50 en pie. La v1 dio 40 de 50 y se retiró por depender de tres casos discutibles. No ve Monsefú, el caso que la inspiró, por su filtro de mes: una v3 debería aplicarlo solo a servicios. Falta que una persona repita 20 casos.
21. [SPEC-0022](specs/SPEC-0022-lo-que-ve-la-familia.md): de las 14 celdas con pregunta que `fraccionamiento` no veía en la fase 2, las otras reglas cubren 5 (IC95 13–65 %); la familia ve ~70 % (59–83 %). En 3 de las 5, solo con una orden de la celda. Lo que sigue escapando son sobre todo variantes de nombre de la misma compra, de un proveedor y en el mes: es trabajo de agrupar temas, con su propia medida.
22. [SPEC-0001](specs/SPEC-0001-ofertas-reales.md): conectado el «Listado de ofertantes» de CONOSCE (591 149 ofertas, 2024–2026). Siguiente: `postor-unico` con ofertas reales. Hubo un solo ofertante en 37 302 de 125 736 procesos; el OECE lo decía en 1 565. Hace falta compararlo con sus pares y una muestra sellada.

## Rumbo abierto
Ideas sin spec. No son compromisos ni un límite; cuando una se retome, se escribe su spec.
- **Reglas:** buena pro por encima de la cuantía (vista al revisar un caso); ofertas perdedoras casi idénticas; ganadores que se turnan; requisitos copiados de una sola marca.
- **Relaciones:** red de empresas, representantes, integrantes de consorcio y comités a lo largo del tiempo. La parte empresa-persona se midió en SPEC-0005 y no aportó como regla; consorcios y comités esperan datos.
- **Poderes:** votaciones, viajes y contratación de personal del Congreso; declaraciones juradas; aportes de campaña.
- **Obras:** avance físico frente a pagos, y ampliaciones de plazo.
- **Uso:** portal público, avisos periódicos por región o entidad, Linux y macOS.
- **Método:** buscar la metodología publicada de los índices de la Contraloría. Se buscó una vez y no apareció el detalle.
