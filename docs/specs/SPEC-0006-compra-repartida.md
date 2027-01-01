# SPEC-0006: una misma compra repartida entre dos o tres proveedores

Estado: en medición · 2027-01-01 · Sigue a [SPEC-0005](SPEC-0005-vinculos.md), que dejó esta pregunta para su propia spec

## Problema
`fraccionamiento` v2 agrupa por proveedor y ve más o menos la mitad de las celdas con pregunta ([SPEC-0002, fase 2](SPEC-0002-validar-reglas.md#fase-2)). Si una entidad reparte la misma necesidad entre dos proveedores, ninguno supera el tope solo y no hay alerta. SPEC-0005 probó si compartir socio o representante aportaba y no aportó. Con el mismo criterio, la línea base sin vínculo se sostuvo en 33 de 50 celdas (IC95 51–79 %): la pregunta existe, pero con esa precisión no basta para una regla.

## Por qué esto y no otra cosa
Es lo único medible aquí que ataca el hueco medido de la regla que más alerta. Todo lo demás (postores, ofertas, consorcios) necesita el OECE o el SEACE, que responden 403 a este equipo.

## Diseño (sobre casos ya revisados; no mide)
El **conjunto de diseño** son las 160 celdas revisadas en SPEC-0005 (60 de la primera muestra y 100 de la confirmación). Todas son celdas de 2 o 3 proveedores de la mitad de prueba de `corrup-vinculos`, con o sin vínculo: el vínculo no importa aquí. Sirven para diseñar, **no para medir**.

| En el conjunto de diseño | Celdas | Pregunta en pie |
|---|---|---|
| Bienes | 92 | 70 (76 %) |
| Servicios | 68 | 41 (60 %) |

Lo que falla en **servicios** es estructural: el mismo tema («mantenimiento correctivo», «consultoría») junta obras, estudios o mantenimientos de sitios y clases distintas. Un texto de dos palabras no lo separa. Lo que falla en **bienes** casi siempre tiene una forma reconocible:
1. **Temas sin objeto**: «insumos», «dispositivos», «delegado local», «material estratégico», «medicamentos», «productos farmacéuticos», «equipos» solos, «apoyo general», «rubro edificios», «transferencia».
2. **Pagos de lo ya servido**: «correspondiente al mes de…», «para efectos de pago», «para registrar».
3. **Emergencias** declaradas en la propia orden.

### La candidata: `fraccionamiento-repartido` v1
Archivos en [`docs/candidatas/fraccionamiento-repartido/`](../candidatas/fraccionamiento-repartido/fraccionamiento-repartido.toml).
- Mismo tope, mismos descartes y mismo tema que `fraccionamiento` v2 (el SQL copia su expresión).
- **Solo bienes.**
- La celda es entidad × tema × mes, con órdenes menores de **2 o 3 proveedores**: en el conjunto de diseño no hubo más.
- Al menos 3 órdenes que juntas superen el tope, y **ningún proveedor que solo lo haga**: eso ya lo ve `fraccionamiento`.
- Fuera los temas hechos solo de palabras de familia o trámite (`sin_objeto`), los pagos de lo ya servido (`ya_servido`) y lo que la orden atribuye a una emergencia (`emergencia`).
- `requiere = ["ordenes"]`: no necesita ni socios ni el OECE.

Las listas salen del conjunto de diseño. Por eso la precisión se mide en otras celdas, nunca vistas.

## Protocolo, fijado antes de sellar
- **Universo de medida.** Las alertas de la candidata cuya celda cae en la **mitad de ajuste** de `corrup-vinculos` (`md5('corrup-vinculos|' || entidad || '|BIENES|' || tema || '|' || MM/AAAA)` empieza por `0`–`7`). Nadie ha mirado una celda de esa mitad. Órdenes de CONOSCE de 2024-01 a 2026-11, como en SPEC-0002 y SPEC-0005.
- **Muestra.** Semilla **`spec0006-repartida-1`**, 50 alertas de la candidata, ordenadas por `md5(semilla || '|' || clave)`.
- **Control (diagnóstico).** 25 celdas de la misma mitad que la candidata emitiría sin los tres filtros nuevos y que con ellos deja de emitir. Sirve para ver si los filtros separan algo; no decide.
- **Hoja ciega.** Las 75 celdas barajadas, mostradas igual: entidad, mes, órdenes con fecha, monto y descripción, y el proveedor como letra. No dice la rama. El sello (huellas de regla, script, hoja y llave) se sube a main antes de revisar.
- **Cajas y criterio.** Las cuatro cajas y las ocho reglas de «misma necesidad» de la [confirmación de SPEC-0005](SPEC-0005-vinculos.md#confirmacion), tal como están escritas. La regla 8 exige órdenes de **los dos** proveedores (o de al menos dos, si son tres).
- **Medida.** Pregunta en pie (caja 4) sobre n, con su IC95 exacto (Clopper-Pearson).

## Regla de decisión, fijada antes de sellar
La candidata **nace como regla experimental** solo si se cumplen las dos:
- (a) al menos 100 alertas en los 35 meses;
- (b) pregunta en pie en al menos 40 de 50 (80 %), con el extremo inferior del IC95 en al menos el 60 %.

Si nace: pasa a `reglas/` sin cambios, con sus pruebas en `crates/infra/tests/reglas.rs` (un caso que alerta, otros que no, y empates), y se cuentan sus alertas. Si no nace: el negativo se documenta aquí y la candidata queda en `docs/candidatas/`. La comparación con el control (Fisher, una cola) se informa, pero no decide. `scripts/repartida.py abrir` aplica esta regla tal cual.

## Criterios de aceptación
- [x] CA-1. `repartida.py alertas` cuenta las alertas de la candidata, y su reconstrucción por celdas da la misma cifra.
- [ ] CA-2. El sello se sube a main en un commit anterior al del resultado.
- [ ] CA-3. 50 alertas y 25 controles revisados a ciegas, con su IC95.
- [ ] CA-4. Veredicto según la regla de arriba, sin cambiarla.
- [x] CA-5. `scripts/pruebas/probar_repartida.py`, sin red y en CI: la candidata ve el cemento repartido entre dos proveedores, y no alerta con 4 proveedores, temas sin objeto, pagos de lo ya servido, servicios ni lo que ya ve la v2. También comprueba que la hoja no delata nombres ni rama y que la regla de decisión se aplica como está escrita.

## Fuera de alcance
- Servicios y celdas de 4 o más proveedores.
- Pedir requerimientos a las entidades: sería enviar solicitudes.
- Reabrir `fraccionamiento` v2 o v3, la mitad de prueba de SPEC-0002 o la regla de vínculos.
- Que el programa vea la alerta de `fraccionamiento` y la de esta regla juntas: son celdas distintas por construcción.

## Evidencia
**CA-1, antes de sellar** (solo conteos; `repartida.py alertas`, 107 s con 500 MB). La candidata da **6 485 alertas** (6 485 `id` distintos), por S/ 457 millones, en 2024-01 a 2026-11: 2 740 de 2 proveedores y 3 745 de 3. **3 250 caen en la mitad de ajuste**, donde se mide. La reconstrucción por celdas da la misma cifra. La primera versión del SQL agotaba la memoria con 700 MB: deduplicaba las órdenes con su descripción completa y armaba listas en millones de grupos. Ahora el tema se calcula en la misma pasada, y las listas se arman solo para las celdas que quedan. Lo que detecta no cambió entre esas dos versiones: se reescribió antes de contar nada.
