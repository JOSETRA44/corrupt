# SPEC-0009: `fraccionamiento-repartido` v3, con el mantenimiento de vehículos y maquinaria

Estado: **medida; la v3 reemplaza a la v2** · 2027-01-01 · Sigue a [SPEC-0008](SPEC-0008-repartida-servicios.md)

## Problema
La v2 deja fuera el mantenimiento porque el tema («mantenimiento correctivo») no distingue un vehículo de un edificio, un ascensor o una central telefónica. Pero el mantenimiento de vehículos y maquinaria es la misma necesidad según la regla 2 del criterio de la [confirmación de SPEC-0005](SPEC-0005-vinculos.md#confirmacion), y es una compra frecuente.

## Diseño (sobre casos ya revisados; no mide)
Son las 21 celdas de mantenimiento de SPEC-0005, de la mitad de prueba de `corrup-vinculos`. Se comprobó si **todas** las órdenes de la celda nombran un vehículo o una máquina (placa, camioneta, volquete, maquinaria, cargador, excavadora…):

| | Celdas | Pregunta en pie |
|---|---|---|
| Todas las órdenes nombran un vehículo o una máquina | 7 | 7 |
| Alguna no | 14 | 3 |

### La candidata: `fraccionamiento-repartido` v3
Se diseñó en `docs/candidatas/fraccionamiento-repartido-v3/` y, al pasar la regla de decisión, reemplazó a la v2 en [`reglas/fraccionamiento-repartido.toml`](../../reglas/fraccionamiento-repartido.toml).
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
- [x] CA-2. Sello en main antes de revisar.
- [x] CA-3. 50 alertas revisadas a ciegas, con su IC95.
- [x] CA-4. Veredicto según la regla de arriba.

## Evidencia
**CA-2, sello antes de revisar.** Los commits fueron:
- `b27bda2`: spec y candidata;
- `e389ba4`: sello de la muestra 1, anulada antes de revisar (ver Protocolo);
- `040e1a0`: corrección del instrumento, con su prueba;
- `557c280`: [sello de la muestra 2](../muestras/fraccionamiento-repartido-spec0009-mantenimiento-2.sello.json).

El sello de la muestra 2 recoge la semilla `spec0009-mantenimiento-2`, las 152 alertas elegibles de la mitad de ajuste (202 menos las 50 excluidas) y las huellas de la regla (`b1edb461…`), del script (`3022e699…`, el de `040e1a0`), de la hoja y de la llave. Resultado sin nombres: [`…mantenimiento-2.resultado.json`](../muestras/fraccionamiento-repartido-spec0009-mantenimiento-2.resultado.json).

**CA-3, medida.**

| | n | Pregunta en pie | IC95 exacto | Sin pregunta |
|---|---|---|---|---|
| Alertas de mantenimiento de la v3 | 50 | **44 (88 %)** | 76–96 % | 6 |

**CA-4, veredicto según la regla fijada: la v3 reemplaza a la v2.** (a) 389 alertas ≥ 100; (b) 44 de 50 ≥ 40, con el extremo inferior del IC95 en 76 % ≥ 60 %.

**Qué falla: la lista de palabras.** 5 de los 6 «sin pregunta» son órdenes que la lista toma por vehículos sin serlo:
- «campana extrac**tor**a»;
- «barrera vehicular»;
- «transitabilidad vehicular» (una obra vial);
- electrobombas de una «cisterna» de agua;
- maquinaria de uso educativo, que aparece en 2 celdas.

Afinar la lista (con límites de palabra, sin «vehicular» ni «cisterna» sueltos) es una v4 con su propia medida. La ficha lo declara en `limites`.

**Una corrección de la regla después de medir.** Al escribir la prueba se vio que el detalle de la v3 listaba también órdenes de mantenimiento que no suma: el mismo fallo que tenía la hoja, pero en la regla. Se corrigió antes de subirla a `reglas/`, con una tabla intermedia `sumadas` que usan tanto la suma como la lista. No cambia qué celdas alertan ni sus cifras: la v3 sigue dando 8 040 alertas, y las 7 651 de la v2 tienen los mismos `id`. Solo cambia la lista de órdenes del detalle de algunas alertas de mantenimiento. La hoja medida ya mostraba solo las órdenes sumadas, así que la medida vale.

**Alertas.** 8 040 en 2024-01 a 2026-11:
- 6 485 de bienes;
- 1 166 de servicios sobre bienes o locales;
- 389 de mantenimiento de vehículos y maquinaria.

**Lo que no dice.** Revisó un agente y sin control. El criterio cuenta como la misma necesidad el mantenimiento de vehículos distintos de la entidad.
