# SPEC-0008: `fraccionamiento-repartido` v2, con servicios sobre bienes o locales de la entidad

Estado: en medición · 2027-01-01 · Sigue a [SPEC-0006](SPEC-0006-compra-repartida.md)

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
Archivos en [`docs/candidatas/fraccionamiento-repartido-v2/`](../candidatas/fraccionamiento-repartido-v2/fraccionamiento-repartido.toml).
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
- [ ] CA-2. El sello se sube a main antes de la revisión.
- [ ] CA-3. 50 alertas de servicios revisadas a ciegas, con su IC95.
- [ ] CA-4. Veredicto según la regla de arriba.

## Fuera de alcance
- El mantenimiento de vehículos y maquinaria: necesita algo más que el tema para no juntar edificios.
- Servicios de personas naturales y celdas de 4 o más proveedores.

## Evidencia
**Antes de sellar** (solo conteos). Servicios nuevos por primera palabra del tema: ALQUILER 881, TRANSPORTE 96, SEGURO(S) 59, LIMPIEZA 47, TRASLADO 31, PUBLICIDAD 15, ALIMENTACION 12, DIFUSION 9, FLETE 6, COFFEE/COFFE 6, ALMUERZO 2, REFRIGERIOS 1, TRANSMISION 1 (total 1 166). Tres de cada cuatro son alquileres. Las 6 485 alertas de bienes coinciden, `id` por `id`, con las de la v1.
