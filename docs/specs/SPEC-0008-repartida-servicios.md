# SPEC-0008: `fraccionamiento-repartido` v2, con servicios sobre bienes o locales de la entidad

Estado: **medida; la v2 reemplaza a la v1** · 2027-01-01 · Sigue a [SPEC-0006](SPEC-0006-compra-repartida.md)

## Problema
`fraccionamiento-repartido` v1 solo mira bienes, y los servicios son el 78 % de las órdenes menores (6,8 de 8,7 millones). SPEC-0006 los dejó fuera porque, en el conjunto de diseño, solo 41 de 68 celdas de servicios sostenían la pregunta. La causa era estructural: el mismo tema junta obras, estudios o mantenimientos de sitios y clases distintos.

## Diseño (sobre casos ya revisados; no mide)
El conjunto de diseño son las 66 celdas de servicios revisadas en SPEC-0005, todas de la mitad de prueba de `corrup-vinculos`. Separadas por la primera palabra del tema:

| Tipo de servicio (primera palabra del tema) | Celdas | Pregunta en pie |
|---|---|---|
| Sobre bienes o locales de la entidad: ALQUILER, TRANSPORTE, LIMPIEZA, SEGURO, ALMUERZO, TRANSMISIÓN | 15 | 15 |
| MANTENIMIENTO | 21 | 10 |
| CONSULTORÍA, CONCESIÓN, ACONDICIONAMIENTO y otros | 30 | 16 |

La lista coincide con la regla 2 del criterio de la [confirmación de SPEC-0005](SPEC-0005-vinculos.md#confirmacion): alquiler, transporte, seguros, refrigerios y publicidad. Se deja fuera «mantenimiento», aunque esa regla incluye el de vehículos: el tema («mantenimiento correctivo») no distingue un vehículo de un edificio.

### La candidata: `fraccionamiento-repartido` v2
Se diseñó en `docs/candidatas/fraccionamiento-repartido-v2/` y, al pasar la regla de decisión, reemplazó a la v1 en [`reglas/fraccionamiento-repartido.toml`](../../reglas/fraccionamiento-repartido.toml).
- Los **bienes** siguen igual que en la v1. Lo comprueba una cuenta: la v2 da las mismas 6 485 alertas de bienes, con los mismos `id`.
- Se añaden **servicios** cuyo tema empieza por ALQUILER, TRANSPORTE, TRASLADO, FLETE(S), LIMPIEZA, SEGURO(S), ALMUERZO(S), REFRIGERIO(S), ALIMENTACIÓN, COFFEE, TRANSMISIÓN, DIFUSIÓN o PUBLICIDAD (`servicios_sobre_bienes`).
- Como en `fraccionamiento`, fuera los servicios de personas naturales (RUC 10): suelen ser pagos mensuales de locación.
- La celda incluye el objeto. El detalle añade «(servicios)» solo en las de servicios, así que los `id` de bienes no cambian.

## Protocolo, fijado antes de sellar
- **Universo de medida.** Solo lo nuevo: las **alertas de servicios** de la v2 cuya celda cae en la **mitad de ajuste** de `corrup-vinculos`, nunca mirada en servicios. En SPEC-0006 se revisaron 75 celdas de esa mitad, todas de bienes.
- **Muestra.** Semilla **`spec0008-servicios-1`**, 50 alertas, ordenadas por `md5(semilla || '|' || clave)`. Sin control.
- **Hoja ciega**, igual que en SPEC-0006: proveedor como letra, sin nombres. El sello se sube a main antes de revisar.
- **Cajas y criterio:** los de la confirmación de SPEC-0005, tal como están escritos.

## Regla de decisión, fijada antes de sellar
La v2 reemplaza a la v1 solo si se cumplen las dos:
- (a) al menos 100 alertas de servicios en los 35 meses;
- (b) pregunta en pie en al menos 40 de las 50 alertas de servicios, con el extremo inferior del IC95 en al menos el 60 %.

Si pasa: `reglas/fraccionamiento-repartido` sube a la versión 2, con pruebas para los servicios. Si no pasa: queda la v1, y el negativo se documenta aquí. `repartida.py abrir` aplica esta regla.

## Criterios de aceptación
- [x] CA-1. `repartida.py alertas` cuenta la v2: 7 651 alertas, 6 485 de bienes (iguales a la v1) y 1 166 de servicios, 592 de ellas en la mitad de ajuste. La reconstrucción por celdas da la misma cifra.
- [x] CA-2. El sello se sube a main antes de la revisión.
- [x] CA-3. 50 alertas de servicios revisadas a ciegas, con su IC95.
- [x] CA-4. Veredicto según la regla de arriba.

## Fuera de alcance
- El mantenimiento de vehículos y maquinaria: necesita algo más que el tema para no juntar edificios.
- Servicios de personas naturales y celdas de 4 o más proveedores.

## Evidencia
**Antes de sellar** (solo conteos). Servicios nuevos por primera palabra del tema: ALQUILER 881, TRANSPORTE 96, SEGURO(S) 59, LIMPIEZA 47, TRASLADO 31, PUBLICIDAD 15, ALIMENTACION 12, DIFUSION 9, FLETE 6, COFFEE/COFFE 6, ALMUERZO 2, REFRIGERIOS 1, TRANSMISION 1 (total 1 166). Tres de cada cuatro son alquileres. Las 6 485 alertas de bienes coinciden, `id` por `id`, con las de la v1.

**CA-2, sello antes de revisar.** El commit `977f670` subió a main esta spec y la candidata. El commit `127dd67` subió el [sello](../muestras/fraccionamiento-repartido-spec0008-servicios-1.sello.json) antes de la revisión. El sello recoge la semilla `spec0008-servicios-1`, las 592 alertas de servicios de la mitad de ajuste, y las huellas de la regla (`6a7c4fae…`), del script (`193ee57c…`, el de `977f670`), de la hoja y de la llave. El campo `spec` del sello dice «SPEC-0006» porque el script lo tiene fijo; la semilla y las huellas identifican esta muestra. Resultado sin nombres: [`…spec0008-servicios-1.resultado.json`](../muestras/fraccionamiento-repartido-spec0008-servicios-1.resultado.json).

**CA-3, medida.** Revisó un agente, a ciegas respecto de nombres, las 50 alertas de servicios con el criterio escrito.

| | n | Pregunta en pie | IC95 exacto | Sin pregunta |
|---|---|---|---|---|
| Alertas de servicios de la v2 | 50 | **47 (94 %)** | 84–99 % | 3 |

Los 3 «sin pregunta» fueron:
- alquiler de equipos de clase distinta (rayos X, cómputo, ecógrafo);
- equipos topográficos junto a equipos de obra, que sin ellos no llegan a 3 órdenes;
- una descripción que solo trae el nombre de la clase del catálogo («alquiler de maquinaria y equipo»).

**CA-4, veredicto según la regla fijada: la v2 reemplaza a la v1.** (a) 1 166 alertas de servicios ≥ 100; (b) 47 de 50 ≥ 40, con el extremo inferior del IC95 en 84 % ≥ 60 %. El margen es de siete casos. Tres casos son decisiones del criterio: seguros complementarios de trabajo de riesgo con muchas órdenes pequeñas, que podrían ser primas periódicas. Aunque los tres pasaran a «sin pregunta», quedaría 44 de 50.

**Lo que no dice.**
- No hubo control, así que quien revisaba sabía que todas las celdas eran alertas de la regla.
- Tres de cada cuatro alertas nuevas son alquileres de maquinaria o vehículos: la medida habla sobre todo de ellos.
- Revisó un agente; la repetición humana está preparada en [SPEC-0007](SPEC-0007-repeticion-humana.md) para la v1 de bienes, no para estos servicios.

**Alertas.** La regla pasa de 6 485 a **7 651 alertas** (2024-01 a 2026-11): las mismas 6 485 de bienes, con los mismos `id`, y 1 166 de servicios.

**Implementación.** La regla sube a la versión 2. El SQL es el de la candidata; la ficha suma la medida de servicios. Pruebas en `crates/infra/tests/reglas.rs`:
- `fraccionamiento_repartido_en_servicios`: el alquiler repartido alerta, y el detalle dice «(servicios)»; no alertan un mantenimiento ni servicios de personas naturales;
- en `fraccionamiento_repartido`, el caso de servicios pasa a ser un mantenimiento, que sigue fuera.
