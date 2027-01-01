# SPEC-0010: `fraccionamiento-repartido` v4, de 4 a 6 proveedores

Estado: en medición · 2027-01-01 · Sigue a [SPEC-0009](SPEC-0009-repartida-mantenimiento.md)

## Problema
La regla solo mira celdas de 2 o 3 proveedores porque en el conjunto de diseño de SPEC-0006 no hubo más. Con 4 a 6 proveedores hay otras 5 135 celdas que cumplen todo lo demás: la regla crecería un 64 %. Nadie ha mirado ninguna. Con más proveedores es más probable que el tema junte cosas distintas, así que la precisión puede caer. Solo una medida lo dice.

## La candidata: `fraccionamiento-repartido` v4
Archivos en [`docs/candidatas/fraccionamiento-repartido-v4/`](../candidatas/fraccionamiento-repartido-v4/fraccionamiento-repartido.toml). El único cambio es `max_proveedores`, que pasa de 3 a 6. No se diseñó nada más ni se miró ninguna celda nueva. Las 8 040 alertas de la v3 salen con los mismos `id`.

## Protocolo, fijado antes de sellar
- **Universo de medida.** Las alertas nuevas (4 a 6 proveedores) de la v4 en la mitad de ajuste de `corrup-vinculos`: 2 564. Ninguna se ha mirado; todas las muestras anteriores eran de 2 o 3 proveedores.
- **Muestra.** Semilla **`spec0010-proveedores-1`**, 50 alertas, de bienes y servicios en la proporción en que salgan. Sin control.
- **Hoja ciega, cajas y criterio:** los de SPEC-0008 y SPEC-0009. Para la regla 8, las órdenes de la misma necesidad deben venir de al menos dos proveedores de la celda.

## Regla de decisión, fijada antes de sellar
La v4 reemplaza a la v3 solo si se cumplen las dos:
- (a) al menos 100 alertas nuevas;
- (b) pregunta en pie en al menos 40 de 50, con el extremo inferior del IC95 en al menos el 60 %.

Si no pasan, queda la v3 (hasta 3 proveedores) y el negativo se documenta aquí.

## Criterios de aceptación
- [x] CA-1. `repartida.py alertas` cuenta la v4: 13 175 alertas. Son las 8 040 de la v3 sin cambios y 5 135 nuevas, de ellas 4 209 de bienes y 2 564 en la mitad de ajuste.
- [ ] CA-2. Sello en main antes de revisar.
- [ ] CA-3. 50 alertas revisadas a ciegas, con su IC95.
- [ ] CA-4. Veredicto según la regla de arriba.

## Evidencia
Pendiente.
