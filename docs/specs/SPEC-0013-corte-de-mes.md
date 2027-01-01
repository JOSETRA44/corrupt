# SPEC-0013: la misma compra de un proveedor, partida por el cambio de mes

Estado: **medida; negativo, no nace** · 2027-01-01 · Sigue a [SPEC-0002, fase 2](SPEC-0002-validar-reglas.md#fase-2), que midió lo que `fraccionamiento` no ve

## Problema
`fraccionamiento` v2 agrupa por **mes calendario**. Si una entidad compra lo mismo al mismo proveedor el 25 de marzo, el 28 de marzo y el 5 de abril, ningún mes llega al tope y no hay alerta, aunque las tres órdenes caben en 30 días. La ley no habla de meses: prohíbe fraccionar la **necesidad anual** (Ley 32069, art. 50; antes, TUO de la Ley 30225, art. 20). El mes es un recorte que eligió la regla.

La fase 2 de SPEC-0002 estimó que v2 ve más o menos la mitad de lo que debería. Sus escapes medidos fueron otros: nombres distintos para lo mismo, compras para una obra y proveedores repartidos (SPEC-0006). El corte de mes no se midió. Es un hueco de diseño que se puede enunciar antes de mirar los datos: no sale de pescar en ellos.

## Por qué esto y no otra cosa
Solo necesita las órdenes de CONOSCE: no el OECE (403 aquí) ni una persona. Es el hueco de la regla que más alerta. Lo que queda por medir en `fraccionamiento-repartido` ya se midió (SPEC-0012) o pide una persona (SPEC-0007).

## La candidata: `fraccionamiento-corte-de-mes` v1
Está en [`docs/candidatas/fraccionamiento-corte-de-mes/`](../candidatas/fraccionamiento-corte-de-mes/). Es una regla aparte, no una versión de `fraccionamiento`: no toca la v2 ni reabre la v3.
- **Igual que la v2:** tema, tope, descartes y exclusión de personas naturales (el SQL copia sus expresiones y sus parámetros).
- **La celda** es entidad × proveedor × objeto × tema, en una **ventana de 30 días** que empieza en una orden y cruza el cambio de mes, **dentro del mismo año** (diciembre y enero son presupuestos distintos).
- Al menos **3 órdenes** en la ventana que juntas **superan el tope**.
- **No ve lo que ya ve `fraccionamiento`:** si uno de los dos meses ya da su alerta con ese tema, esta no sale.
- **Una alerta** por entidad, proveedor, objeto, tema y mes de inicio: la ventana de mayor suma; con la misma suma, la que empieza antes.
- `requiere = ["ordenes"]`.

30 días y 3 órdenes se fijaron antes de contar nada, por ser un mes y el mínimo de la v2. No se ajustan con la muestra.

**Conteo, antes de sellar** (solo cifras; `corte_mes.py alertas`, 42 s con 500 MB): **5 249 alertas** (5 249 `id` distintos), por S/ 363 millones, en 2024-01 a 2026-11: 3 358 de bienes, 1 884 de servicios y 7 de consultorías de obra. 3 153 tienen 3 órdenes. La reconstrucción por celdas del instrumento da la misma cifra. Ninguna cae en una celda que ya vea la v2 con el mismo objeto y tema. Ninguna cruza de diciembre a enero, y todas caben en 30 días.

## Protocolo, fijado antes de sellar
- **Universo de medida.** Las alertas cuyos **dos meses** caen en la **mitad de ajuste** de la partición de SPEC-0002 (`md5('corrup-particion|' || entidad || '|' || proveedor || '|' || MM/AAAA)` empieza por `0`–`7`): **1 345**. Así ninguna hoja muestra órdenes de la mitad de prueba de SPEC-0002, que no se reabre. Ninguna muestra sellada anterior tomó celdas de esta mitad. Al diseñar la v2 se miraron órdenes de esta mitad, pero nunca para esta pregunta.
- **Muestra.** Semilla **`spec0013-corte-1`**, 50 alertas ordenadas por `md5(semilla || '|' || clave)`. Sin control: no hay filtros nuevos que comparar.
- **Hoja ciega.** Entidad, objeto, fechas de la ventana, y cada orden con fecha, monto y descripción. No muestra el proveedor. El sello (huellas de la regla, del script, de la hoja y de la llave) se sube a main antes de revisar.
- **Cajas y criterio.** Las cuatro cajas y las reglas 1 a 7 de «misma necesidad» de la [confirmación de SPEC-0005](SPEC-0005-vinculos.md#confirmacion), tal como están escritas. La regla 8 se lee con un solo proveedor: las órdenes de la misma necesidad que sean compras nuevas deben ser 3 o más, estar en la ventana y superar juntas el tope; si solo se llega sumando otra cosa, caja 2. Se añade una regla:
  9. **Que cada orden cubra un mes distinto no rompe la necesidad.** La ley habla de la necesidad anual. Solo es caja 2 si la orden paga un periodo ya ejecutado (regla 7).
- **Medida.** Pregunta en pie (caja 4) sobre n, con su IC95 exacto (Clopper-Pearson).

## Regla de decisión, fijada antes de sellar
La de SPEC-0006. La candidata **nace como regla experimental** solo si se cumplen las dos:
- (a) al menos 100 alertas en los 35 meses;
- (b) pregunta en pie en al menos 40 de 50 (80 %), con el extremo inferior del IC95 en al menos el 60 %.

Si nace: pasa a `reglas/` sin cambios de lógica, con sus pruebas en `crates/infra/tests/reglas.rs` (alerta la compra partida, no alertan lo que ve la v2, diciembre-enero, más de 30 días, temas distintos; un caso en `con_empates`), y la ficha cita la medida. Si no nace: el negativo se documenta aquí, la candidata queda en `docs/candidatas/`, y la ficha de `fraccionamiento` lo anota como hueco medido. `scripts/corte_mes.py abrir` aplica esta regla tal cual.

## Criterios de aceptación
- [x] CA-1. `corte_mes.py alertas` cuenta las alertas de la candidata, y su reconstrucción por celdas da la misma cifra.
- [x] CA-2. El sello se sube a main en un commit anterior al del resultado.
- [x] CA-3. 50 alertas revisadas a ciegas, con su IC95.
- [x] CA-4. Veredicto según la regla de arriba, sin cambiarla.
- [x] CA-5. `scripts/pruebas/probar_corte_mes.py`, sin red y en CI. La candidata ve la compra partida entre marzo y abril. No alerta con lo que ve la v2, ni de diciembre a enero, ni con más de 30 días, ni con temas distintos, ni cuando dos órdenes del mismo día de inicio contarían doble. También comprueba que la hoja no muestra al proveedor y que la regla de decisión se aplica como está escrita.

## Fuera de alcance
- Ventanas de más de 30 días o del año entero: serían otra pregunta, con su propia spec.
- Varios proveedores a los dos lados del cambio de mes (sería cruzar esta spec con SPEC-0006).
- Pedir requerimientos o el PAC a las entidades: sería enviar solicitudes.

## Evidencia
**CA-1.** Ver «Conteo, antes de sellar»: 5 249 alertas, con la reconstrucción por celdas de `corte_mes.py` en la misma cifra.

**CA-2, sello antes de revisar.** El commit `8001980` subió esta spec, la candidata, el instrumento y su prueba. El commit `4464a38` subió el [sello](../muestras/fraccionamiento-corte-de-mes-spec0013-corte-1.sello.json) antes de revisar. Recoge la semilla `spec0013-corte-1`, 5 249 alertas, 1 345 en la mitad de ajuste, y las huellas de la regla (`95eee49a…`), del script (`2de01fde…`, el de `8001980`), de la hoja y de la llave. `corte_mes.py abrir` comprobó que la llave coincide con el sello. Resultado sin nombres: [`…spec0013-corte-1.resultado.json`](../muestras/fraccionamiento-corte-de-mes-spec0013-corte-1.resultado.json).

**CA-3, medida.** Revisó un agente, a ciegas, las 50 ventanas con el criterio escrito arriba.

| | n | Pregunta en pie | IC95 exacto |
|---|---|---|---|
| **Todas** | 50 | **26 (52 %)** | **37–66 %** |
| Bienes | 35 | 20 | 39–74 % |
| Servicios | 15 | 6 | 16–68 % |

Las filas por objeto son descriptivas. Cajas: 0 dato incorrecto, 23 sin pregunta, 1 explicación inocente (una emergencia declarada en la orden), 26 pregunta en pie. La afirmación se sostiene (cajas 3 y 4) en 27 de 50 (IC95 39–68 %).

**CA-4, veredicto según la regla fijada: no nace.** (a) 5 249 alertas ≥ 100; (b) 26 de 50 < 40, y el extremo inferior del IC95, 37 %, queda bajo el 60 %. La candidata queda en `docs/candidatas/`, y la ficha de `fraccionamiento` anota el hueco medido.

**Por qué falla** (los 23 «sin pregunta»):
- **Temas de salud sin objeto**, 11: «medicamentos», «productos farmacéuticos», «insumos», «dispositivos médicos» o «material médico», sin decir cuáles (regla 6).
- **No son compras nuevas**, 5: valorizaciones de obra, recibos de agua, combustible de quincenas ya consumidas (regla 7). Dos de ellos son pagos de agua que el filtro `descarta` de la v2 no reconoce («pago de suministro de agua potable», «servicio de agua y desagüe»).
- **Proyectos, sitios o clases distintos**, 4 (reglas 3, 5 y 8).
- **Sin objeto de otro tipo**, 3: solo códigos, «finalidad genérica», una sigla.

Casi todo es lo mismo que ya filtran `sin_objeto` y `ya_servido` en `fraccionamiento-repartido` (SPEC-0006 y SPEC-0011). Esta candidata copió a propósito la v2 sin esos filtros, para no ajustar nada antes de medir.

**Lo que esta medida no dice.**
- No mide la precisión de `fraccionamiento` v2. Su medida (SPEC-0002, fase 1) usó otro criterio: si lo que afirma la alerta sobre las órdenes es cierto. El criterio de aquí es más estricto: si hay una pregunta en pie sobre la misma necesidad.
- Revisó un agente, no una persona.

**Siguiente paso posible.** Una v2 de la candidata con los filtros `sin_objeto` y `ya_servido` de `fraccionamiento-repartido` v5, tal como están, sin retocarlos con esta muestra. Se mediría con una semilla nueva y sin estas 50 celdas. Esta muestra solo sirvió para ver qué falla: no mide esa v2.
