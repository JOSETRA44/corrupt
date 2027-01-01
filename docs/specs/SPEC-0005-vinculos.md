# SPEC-0005: análisis de vínculos: ¿se reparte una compra entre empresas de las mismas personas?

Estado: en medición · 2026-12-31 · Encargo de la dueña: explorar estrategias nuevas de detección y medir si alguna aporta

## Problema
`fraccionamiento` v2 es precisa (38 de 40) pero ve más o menos la mitad de las celdas con pregunta (fase 2 de [SPEC-0002](SPEC-0002-validar-reglas.md#fase-2)). Por diseño agrupa por proveedor: si una entidad reparte la misma necesidad entre **dos empresas distintas**, ninguna supera el tope sola y no hay alerta. La fase 2 lo dejó fuera de alcance («necesidades repartidas entre proveedores distintos»).

Repartir entre proveedores cualesquiera es lo normal: comprar lo mismo a varios en un mes no dice nada. Repartir entre empresas que **comparten socio o representante** sí: la entidad compra a lo que, en la lista pública de conformación, es la misma gente, y cada orden queda bajo el tope. `socios-comunes` mira vínculos, pero entre **postores** de un procedimiento, y necesita el OECE, que aquí responde 403. Ninguna de las ocho reglas cruza socios con órdenes.

## Estrategias consideradas
La vara: una alerta es una pregunta verificable sobre un caso, con fuente, y una estrategia solo entra si gana a la más simple en una medida sellada. Complejidad no es valor.

| Estrategia | Decisión | Por qué |
|---|---|---|
| **Vínculos empresa-persona cruzados con las órdenes** | **Se prueba** | Los datos están aquí (CONOSCE: órdenes y socios). Produce una pregunta por caso, con fuente: «estas órdenes, a estas empresas, que comparten esta persona». Ataca el hueco medido de la v2 |
| Comunidades y centralidad en el grafo | No, por ahora | Las personas más centrales son estudios contables y apoderados de muchas empresas. Un puntaje de centralidad no es una pregunta sobre una compra. Se usa el grafo solo para unir, y se descartan esas personas (más de 10 empresas proveedoras) |
| Resolución de entidades por nombre | No | Constitución III.2: no se da por cierto un vínculo por coincidencia de nombre. Sí se usa la coincidencia exacta de documento: un RUC 10 es «10» + DNI + dígito, la misma persona que figura con ese DNI en la lista |
| Pantallas de colusión de la OCDE (rotación, precios de cobertura, ofertas perdedoras) | Espera datos del OECE o del SEACE | Necesitan las ofertas de cada postor. El OECE responde 403 aquí y no se rodea |
| Comités, consorcios, postores en el grafo | Espera datos | Los miembros de comité y los consorcios están en CONOSCE sin explorar (SPEC-0004, bloque A) o en el OECE |
| Ley de Benford, acumulación de montos bajo el tope | No | Miden a una entidad entera, no un caso: el resultado no es una pregunta verificable sobre una compra y castiga a quien compra mucho |
| Similitud de textos | Ya probada | Es lo que hizo la v3 (plurales y obras): no pasó su regla (SPEC-0002, fase 3; DEC-0006) |
| Puntaje que ensambla señales | No | Calibrar un puntaje exige etiquetas. Solo `fraccionamiento` tiene casos revisados, y una sola regla no es un ensamble |

## Estrategia: fraccionamiento entre empresas vinculadas
1. **Grafo.** Con la lista de conformación jurídica de CONOSCE (socios, órganos de administración y representantes legales), una arista une a dos proveedores que comparten persona. Se descartan las personas con más de 10 empresas proveedoras. La persona natural con RUC 10 se une con su DNI, sin nombres. El vínculo consta desde la fecha del cargo más reciente de los dos.
2. **Celda.** Entidad × objeto × tema × mes, con el tema de `fraccionamiento` v2 tal cual (mismos filtros, descartes y tope; `scripts/vinculos.py` toma el SQL de la regla y comprueba que sea la v2). La celda junta las órdenes menores de **dos o más proveedores conectados por aristas directas entre ellos, vigentes en ese mes**, con al menos 3 órdenes que juntas superan el tope.
3. **Nueva.** Solo cuenta si la v2 no la ve: ningún proveedor de la celda tiene, solo, 3 órdenes de ese tema que superen el tope. Además se contrasta con la salida real de la v2 (`alerta_fraccionamiento_v2`): si algún proveedor de la celda tiene alerta en ese tema y mes, la celda sale.

La pregunta que haría: «¿Se dividió una compra entre empresas que comparten socio o representante para no convocar un procedimiento de selección?».

## Línea base: lo mismo sin vínculo
Para saber si el vínculo aporta, la misma celda con proveedores **sin** ninguna persona en común, en ninguna fecha. Si esas celdas sostienen la pregunta igual de a menudo, el grafo no añade nada que no dé agrupar por tema y mes, y se descarta como análisis de vínculos. Agrupar por tema todas las órdenes agota la memoria en este equipo: la base se calcula en 1/16 de las celdas entidad × mes, elegido por `md5`, y su población se multiplica por 16. La rama vinculada junta casi siempre 2 empresas y, en la mitad de prueba, nunca más de 3; la base llega a 31. Para comparar lo comparable, **la muestra de la base solo toma celdas de 2 o 3 proveedores**. Esta restricción se fijó al ver los totales por número de proveedores, antes de sellar y sin mirar ninguna celda.

## Protocolo, fijado antes de mirar ninguna celda
- **Datos.** Órdenes de CONOSCE de 2024-01 a 2026-11 (las de SPEC-0002). Lista de conformación jurídica de CONOSCE, bajada una vez el 2026-12-31 (228 737 888 bytes). Al bajarla se seudonimiza con la fórmula del programa (`left(md5('corrup|' || tipo || '|' || número), 16)`), se quedan RUC, seudónimo, cargo y fecha, y el archivo crudo se borra. No se guardan nombres de personas ni números de documento.
- **Mitades propias.** Ajuste si el primer carácter de `md5('corrup-vinculos|' || entidad || '|' || objeto || '|' || tema || '|' || MM/AAAA)` es menor que `8`; si no, prueba. Es otra partición que la de `fraccionamiento`: no reabre su mitad de prueba ni revisa de nuevo ninguno de sus casos. **Nada se ajustó**: los parámetros (10 empresas por persona, 2 proveedores, aristas vigentes en el mes) se fijaron por el sentido del vínculo antes de contar celdas. De la mitad de ajuste solo se miran totales.
- **Muestra.** 30 celdas nuevas de cada rama (vinculada y base), de la mitad de prueba, ordenadas por `md5(semilla || '|' || clave)` con semilla **`spec0005-vinculos-1`**.
- **Hoja ciega.** Las 60 celdas barajadas y mostradas igual: entidad, objeto, mes, las órdenes con su fecha, monto y descripción, y el proveedor como letra (A, B, C…). No dice qué celdas comparten persona ni muestra nombres de proveedores, que podrían delatarlo. La llave va aparte; el sello (huellas de hoja, llave, regla, script y lista de socios) se publica antes de revisar.
- **Cajas**, como la fase 2 de SPEC-0002, pero exigiendo que la necesidad esté repartida:
  1. **Dato incorrecto.** Las órdenes no permiten juzgar: se repiten o los montos no cuadran.
  2. **Sin pregunta.** No hay al menos 3 órdenes de una misma necesidad, de **dos o más proveedores**, que sean compras nuevas y juntas superen el tope: son necesidades distintas, la descripción no dice qué se compró, o son recibos, actualizaciones o pagos de algo previo.
  3. **Explicación inocente visible.** Hay esas órdenes, pero el registro muestra pacientes o beneficiarios identificados, o una emergencia o desabastecimiento declarados.
  4. **Pregunta en pie.** Hay esas órdenes y el registro no muestra explicación.

  «Misma necesidad» se define como en la fase 1 de SPEC-0002.
- **Medidas.** *Pregunta en pie*, caja 4 sobre n, por rama, con su intervalo exacto del 95 % (Clopper-Pearson). La comparación entre ramas, con la prueba exacta de Fisher de una cola.

## Regla de decisión, fijada antes de sellar
La estrategia pasa a **candidata experimental** (una regla nueva, que nace experimental) solo si se cumplen las tres:
- **(a) Volumen.** Al menos 100 celdas nuevas de la rama vinculada en la mitad de prueba.
- **(b) Se sostiene.** En la rama vinculada, pregunta en pie en al menos el 80 % de la muestra y con el extremo inferior del IC95 en al menos el 60 % (con 30 casos: 24 o más).
- **(c) El vínculo aporta.** La rama vinculada supera a la base con p < 0,05 (Fisher, una cola).

Si falla (a) o (b): **descartada**. Si pasan (a) y (b) pero no (c): **descartada como análisis de vínculos**. Lo que sostendría la pregunta sería agrupar por tema y mes sin mirar al proveedor, que es otra estrategia con su propia spec y su propia medida; esta no la adopta. En cualquier caso, el resultado se publica. `scripts/vinculos.py abrir` aplica esta regla tal cual.

## Criterios de aceptación
- [x] CA-1. El prototipo corre sobre los datos locales y da, por mitad, las celdas nuevas de cada rama y cuántas ya vería la v2.
- [ ] CA-2. El sello (semilla, poblaciones, parámetros, huellas de la regla, del script, de la lista de socios, de hoja y llave) se publica en un commit **anterior** al del resultado.
- [ ] CA-3. 30 celdas por rama revisadas a ciegas, con la pregunta en pie y su intervalo por rama, y la prueba de Fisher.
- [ ] CA-4. El veredicto aplica la regla de arriba sin cambiarla. Sin nombres de personas ni de empresas: totales y claves.
- [ ] CA-5. `estado.md` y esta spec dicen qué se probó, qué no y qué sigue.
- [x] CA-6. `scripts/pruebas/probar_vinculos.py` comprueba, con datos inventados y sin red, que el prototipo ve la compra repartida entre empresas vinculadas, une la persona natural por su DNI, no cuenta un vínculo posterior al mes, no repite lo que ya ve la v2, no delata la rama en la hoja y aplica la regla de decisión. Corre en GitHub Actions.

## Fuera de alcance
- **Publicar alertas.** Aunque pase, nace experimental, y el repositorio es público: ni nombres ni RUC de los casos.
- **Historia de los cargos.** La lista publica la conformación **vigente a la fecha de corte**: una persona que salió antes no aparece, y una que entró después del mes se filtra por su fecha de inicio. DT-009 guarda la historia desde ahora, no hacia atrás.
- Lo que necesita el OECE o el SEACE: postores, ofertas, consorcios, comités. Con esos datos el grafo podría unir también a quienes compiten entre sí, pero aquí esa vía no está disponible (403).
- Pedir requerimientos a las entidades: sería enviar solicitudes (Constitución III.3).
- Órdenes por encima del tope, otras monedas y servicios de personas naturales: los mismos descartes de `fraccionamiento`.

## DUTIC-mcp: qué puede aportar
[DUTIC-mcp](https://github.com/JOSETRA44/DUTIC-mcp) es un servidor MCP y una CLI en TypeScript para el aula virtual de la UNSA: tareas, notas y materiales de la sesión del propio estudiante. Se leyó su README, su documentación y la estructura de `src/`.
- **Detección: nada.** No trae datos de compras ni técnicas de análisis.
- **Caché y candados: nada nuevo.** `corrup` ya guarda todo en su base local, reutiliza los documentos bajados (`LECTOR`) y coordina procesos con candados y pausas compartidas (DT-001, DT-017, DT-018).
- **Lo que no se debe copiar.** Su inicio de sesión toma la sesión del Chrome del usuario. Usar el navegador del usuario para pasar el 403 del OECE sería rodear un bloqueo: prohibido.
- **Lo único reutilizable.** `dutic setup` registra el servidor MCP en varios agentes y copia una skill. Un `corrup setup` parecido ahorraría pasos a quien instala. Es ergonomía, no detección, y no entra en esta spec.

## Evidencia
**CA-1, el prototipo sobre los datos de este equipo** (sin nombres; `scripts/vinculos.py grupos` y `celdas`, 2026-12-31). Es lo único que se miró antes de sellar: totales.

| Grafo | |
|---|---|
| Lista de conformación: filas, RUC, personas | 1 502 539 · 371 168 · 665 688 |
| Proveedores con órdenes en CONOSCE (2024-01 a 2026-11) | 1 266 053 (128 819 con RUC 20; 1 129 432 con RUC 10) |
| Personas con al menos una empresa proveedora | 218 489 |
| Aristas entre proveedores (personas con 2 a 10 empresas proveedoras) | 64 185, de ellas 43 968 con una persona natural unida por su DNI |
| Proveedores vinculados | 94 203, en grupos de 2 (28 011 grupos), 3 (6 833), 4 a 9 (3 327) y 10 o más (91; el mayor, 773, unido en cadena) |

El grupo de 773 se forma en cadena; por eso una celda exige aristas **directas** entre sus proveedores, no pertenecer al mismo grupo.

| Celdas (entidad × objeto × tema × mes) | Ajuste | Prueba |
|---|---|---|
| Vinculadas con 3+ órdenes que superan el tope | 2 265 en total; 1 235 ya las ve la v2 en algún proveedor | |
| **Vinculadas nuevas** (aristas directas vigentes en el mes, sin alerta de la v2) | 340 (S/ 26,5 millones) | **307** (S/ 24,7 millones) |
| de ellas, con 2 empresas | 315 | 282 |
| de ellas, con una persona natural | 95 de las 647 | |
| Base nueva en la submuestra de 1/16 | 904 | 896 (≈ 14 300 en el total) |
| Base nueva de 2 o 3 proveedores, en la submuestra | | 444 (≈ 7 100) |

La comprobación contra la salida real de la v2 sacó 2 celdas que la cuenta interna daba por nuevas. Una entidad y su proveedor pueden tener además alerta de la v2 **en otro tema** del mismo mes: pasa en 84 celdas vinculadas nuevas. Esas siguen contando, porque la necesidad es otra.

**Volumen.** Con 307 celdas en la mitad de prueba, (a) se cumple. Es poco al lado de las 23 104 alertas de la v2: si todo se sostuviera, añadiría del orden de 650 preguntas en 35 meses.
