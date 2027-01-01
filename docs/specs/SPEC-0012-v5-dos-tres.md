# SPEC-0012: medir la v5 de `fraccionamiento-repartido` donde no se midió, en celdas de 2 o 3 proveedores

Estado: **medida; se confirma** · 2027-01-01 · Sigue a [SPEC-0011](SPEC-0011-repartida-v5.md)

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
- [x] CA-1. Sello en main antes de revisar.
- [x] CA-2. 50 alertas revisadas a ciegas, con su IC95.
- [x] CA-3. Veredicto según la regla de arriba, y la ficha al día.

## Evidencia
**CA-1, sello antes de revisar.** El commit `afc0598` subió esta spec y `repartida.py --max-proveedores=3`; el commit `249e2e5` subió el [sello](../muestras/fraccionamiento-repartido-spec0012-v5-2a3-1.sello.json) antes de revisar. Recoge la semilla `spec0012-v5-2a3-1`, 7 855 alertas de 2 o 3 proveedores en la v5, 3 755 en la mitad de ajuste tras quitar las 225 ya vistas, y las huellas de la regla (`452ad2aa…`, la v5 de `reglas/`), del script (`8306c435…`, el de `afc0598`), de la hoja y de la llave. `repartida.py abrir` comprobó que la llave coincide con el sello. Resultado sin nombres: [`…spec0012-v5-2a3-1.resultado.json`](../muestras/fraccionamiento-repartido-spec0012-v5-2a3-1.resultado.json).

**CA-2, medida.** Revisó un agente, a ciegas, las 50 celdas con el criterio escrito de SPEC-0005.

| Tramo | n | Pregunta en pie | IC95 exacto |
|---|---|---|---|
| **Todo el tramo de 2 o 3 proveedores** | 50 | **42 (84 %)** | **71–93 %** |
| Bienes | 40 | 33 | 67–93 % |
| Servicios (9 sobre bienes o locales, 1 de mantenimiento) | 10 | 9 | 55–100 % |
| 2 proveedores | 25 | 22 | 69–97 % |
| 3 proveedores | 25 | 20 | 59–93 % |

Las filas por tramo son descriptivas: la regla de decisión mira solo la primera. Cajas: 0 dato incorrecto, 7 sin pregunta, 1 explicación inocente (prótesis para pacientes identificados), 42 pregunta en pie. La afirmación se sostiene (cajas 3 y 4) en 43 de 50 (IC95 73–94 %).

**CA-3, veredicto según la regla fijada: se confirma.** 42 de 50 ≥ 40, con el extremo inferior del IC95 en 71 % ≥ 60 %. La ficha cita esta medida para el tramo de 2 o 3 proveedores, en lugar de las tres anteriores, que se midieron antes de los filtros de la v5.

**Lo que aún se cuela** (los 7 «sin pregunta»; no se corrigen con esta muestra):
- **Bienes distintos bajo una palabra amplia**, 3: «accesorios» (de volquete, de PVC y de techos), «bolsas» (de banco de sangre, de aspiración y de nutrición enteral), y alquiler de sonido frente a alquiler de computadoras.
- **Descripciones sin objeto**, 3: «artículos» para sesiones, «materiales» para dos convenios, «material de laboratorio» con expedientes distintos.
- **Proyectos distintos con el mismo código**, 1: «00001 - mejoramiento…» de un camino y de un pool de maquinaria.

**Lo que esta medida no dice.** Revisó un agente, no una persona. Dos cajas 4 dependen de la regla 4 del criterio (cita la misma meta, sin decir qué bien), y una de servicios depende de la regla 2 con alquileres de local. Con la lectura contraria de esas tres quedaría 39 de 50: el margen es de tres casos.
