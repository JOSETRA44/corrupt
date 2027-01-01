# SPEC-0012: medir la v5 de `fraccionamiento-repartido` donde no se midió, en celdas de 2 o 3 proveedores

Estado: en medición · 2027-01-01 · Sigue a [SPEC-0011](SPEC-0011-repartida-v5.md)

## Problema
La v5 tiene 12 836 alertas. De ellas, 7 855 son de 2 o 3 proveedores: 6 328 de bienes, 1 166 de servicios sobre bienes o locales y 361 de mantenimiento de vehículos. Las precisiones que cita la ficha para ese tramo se midieron con versiones anteriores, **antes** de los filtros de la v5:
- 42 de 50 en bienes (SPEC-0006);
- 47 de 50 en servicios (SPEC-0008);
- 44 de 50 en mantenimiento (SPEC-0009).

La v5 solo quitó cosas de ese tramo, así que no debería haber empeorado, pero nadie lo ha medido. Esta spec lo mide tal cual, sin cambiar nada de la regla.

## Protocolo, fijado antes de sellar
- **Regla:** la v5 vigente en `reglas/` (huella en el sello). No se ajusta nada.
- **Universo:** las alertas de la v5 con 2 o 3 proveedores en la mitad de ajuste de `corrup-vinculos`, **sin las 225 celdas ya vistas** de ese tramo (las 75 de SPEC-0006, las 50 de SPEC-0008 y las 100 de SPEC-0009, anuladas incluidas).
- **Muestra:** semilla **`spec0012-v5-2a3-1`**, 50 alertas al azar, de bienes, servicios y mantenimiento en la proporción en que salgan. Sin control.
- **Hoja ciega, cajas y criterio:** los de SPEC-0008 a SPEC-0011.

## Regla de decisión, fijada antes de sellar
- **Se confirma** si la pregunta sigue en pie en al menos 40 de 50, con el extremo inferior del IC95 en al menos el 60 %. La ficha pasa a citar esta medida para el tramo de 2 o 3 proveedores, en lugar de las tres anteriores.
- **Si no se confirma,** la ficha cita igualmente esta medida, dice que el tramo queda bajo el umbral de SPEC-0006, y la corrección es una v6 con su propia medida. No se retoca la regla con esta muestra.

## Criterios de aceptación
- [ ] CA-1. Sello en main antes de revisar.
- [ ] CA-2. 50 alertas revisadas a ciegas, con su IC95.
- [ ] CA-3. Veredicto según la regla de arriba, y la ficha al día.

## Evidencia
Pendiente.
