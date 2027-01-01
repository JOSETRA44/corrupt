# SPEC-0009: `fraccionamiento-repartido` v3, con el mantenimiento de vehículos y maquinaria

Estado: en medición · 2027-01-01 · Sigue a [SPEC-0008](SPEC-0008-repartida-servicios.md)

## Problema
La v2 deja fuera el mantenimiento porque el tema («mantenimiento correctivo») no distingue un vehículo de un edificio, un ascensor o una central telefónica. Pero el mantenimiento de vehículos y maquinaria es la misma necesidad según la regla 2 del criterio de la [confirmación de SPEC-0005](SPEC-0005-vinculos.md#confirmacion), y es una compra frecuente.

## Diseño (sobre casos ya revisados; no mide)
Son las 21 celdas de mantenimiento de SPEC-0005, de la mitad de prueba de `corrup-vinculos`. Se comprobó si **todas** las órdenes de la celda nombran un vehículo o una máquina (placa, camioneta, volquete, maquinaria, cargador, excavadora…):

| | Celdas | Pregunta en pie |
|---|---|---|
| Todas las órdenes nombran un vehículo o una máquina | 7 | 7 |
| Alguna no | 14 | 3 |

### La candidata: `fraccionamiento-repartido` v3
Archivos en [`docs/candidatas/fraccionamiento-repartido-v3/`](../candidatas/fraccionamiento-repartido-v3/fraccionamiento-repartido.toml).
- Todo lo de la v2 sigue igual. Lo comprueba una cuenta: las 7 651 alertas de la v2 salen con los mismos `id`.
- Se añaden servicios cuyo tema empieza por MANTENIMIENTO, **contando solo las órdenes cuya descripción nombra un vehículo o una máquina** (`vehiculos`). El filtro va orden por orden: una orden de mantenimiento de un edificio no entra en la suma.

## Protocolo, fijado antes de sellar
- **Universo de medida.** Solo lo nuevo: las alertas de servicios con tema MANTENIMIENTO de la v3, en la **mitad de ajuste** de `corrup-vinculos`. Ninguna celda de mantenimiento de esa mitad se ha mirado.
- **Muestra.** Semilla **`spec0009-mantenimiento-2`**, 50 alertas, sin las 50 celdas de la muestra anulada. Sin control.
- **Muestra anulada antes de revisar: `spec0009-mantenimiento-1`.** Su [sello](../muestras/fraccionamiento-repartido-spec0009-mantenimiento-1.sello.json) se subió en `e389ba4`. Al empezar a leer la hoja, antes de anotar ninguna caja, se vio que mostraba órdenes que la regla no suma: de otros proveedores del mismo tema y de mantenimientos que no son de vehículos. La v3 filtra orden por orden, y `repartida.py` reconstruía la celda por tema sin aplicar ese filtro ni limitarse a los proveedores de la celda. En SPEC-0006 y SPEC-0008 no pasaba, porque allí cada celda reúne todas las órdenes de su clave. Se corrigió el instrumento. La prueba nueva («la hoja solo muestra las órdenes que la regla suma») falla con el script anterior y pasa con el corregido. No se revisó ni se abrió esa muestra. Se leyeron 15 celdas de la hoja defectuosa sin juzgarlas; para no volver a verlas, la muestra nueva excluye sus 50 celdas.
- **Hoja ciega, cajas y criterio:** los de SPEC-0008.

## Regla de decisión, fijada antes de sellar
La v3 reemplaza a la v2 solo si se cumplen las dos:
- (a) al menos 100 alertas nuevas de mantenimiento en los 35 meses;
- (b) pregunta en pie en al menos 40 de 50, con el extremo inferior del IC95 en al menos el 60 %.

Si no pasan, queda la v2 y el negativo se documenta aquí.

## Criterios de aceptación
- [x] CA-1. `repartida.py alertas` cuenta la v3: 8 040 alertas, de ellas 389 de mantenimiento nuevas y 202 en la mitad de ajuste. Ninguna alerta de la v2 cambia.
- [ ] CA-2. Sello en main antes de revisar.
- [ ] CA-3. 50 alertas revisadas a ciegas, con su IC95.
- [ ] CA-4. Veredicto según la regla de arriba.

## Evidencia
Pendiente.
