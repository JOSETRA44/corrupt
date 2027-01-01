# SPEC-0016: `fraccionamiento-repartido` v7, devolver los temas de proyecto y obra

Estado: fijada, sin medir · 2027-01-01 · Sigue a [SPEC-0015](SPEC-0015-repartida-v6.md)

## Problema
La v6 añadió 19 palabras de trámite a `sin_objeto`, y su medida le dio la razón en conjunto: de 30 celdas quitadas, 9 en pie. Pero dejó anotado un problema: MEJORAMIENTO quitó sobre todo preguntas reales (4 de 5 en pie) y EJECUCION quitó la única que se vio (1 de 1). Son órdenes que citan el código de un mismo proyecto u obra, y la regla 4 del criterio cuenta eso como la misma necesidad. Esta spec no retoca la v6 con aquella muestra: mide con una nueva lo que vuelve.

## Diseño (sobre casos ya revisados; no mide)
La v7 está en [`docs/candidatas/fraccionamiento-repartido-v7/`](../candidatas/fraccionamiento-repartido-v7/). Es la v6 **sin cuatro palabras** de `sin_objeto`: MEJORAMIENTO, AMPLIACION, EJECUCION y OBRA(S). Son las que nombran un proyecto o una obra. Las otras 15 de la v6 siguen. AMPLIACION y OBRA entran en el cambio porque van en los mismos nombres de proyecto («mejoramiento y ampliación…», «ejecución de la obra…»). Cuáles de las cuatro valen lo decide esta medida, no la intuición.

**Conteo, antes de sellar** (solo cifras): la v7 da **12 624 alertas**, frente a 12 543 de la v6. Vuelven **81** y no sale ninguna: las 12 543 de la v6 están todas en la v7. 39 de las que vuelven caen en la mitad de ajuste. Por tema: «mejoramiento apoyo» (56), «mejoramiento ampliacion» (6), «mejoramiento transferencia» (5), «obra» (3), «ejecucion obra» (3), «gerencia obras» (2) y otras 6 de una celda cada una.

## Protocolo, fijado antes de sellar
- **Universo.** Celdas de la mitad de ajuste de `corrup-vinculos`, sin ninguna de las muestras anteriores de esta regla (`--excluir` con las ocho llaves de SPEC-0006 a SPEC-0015, anuladas incluidas).
- **Muestra.** Semilla **`spec0016-v7-1`**, con dos ramas:
  - **vuelven:** hasta 30 celdas que la v7 emite y la v6 no (con `--control-de` apuntando a la v7). Si quedan menos de 30, entran todas.
  - **v6:** 10 alertas de la v6, para que la hoja no sea toda de la misma rama.
  Van barajadas en una sola hoja ciega, que no dice la rama.
- **Cajas y criterio.** Los de SPEC-0008 a SPEC-0015: las cuatro cajas y las reglas 1 a 8 de la [confirmación de SPEC-0005](SPEC-0005-vinculos.md#confirmacion).
- **Medida.** Pregunta en pie (caja 4) por rama, con su IC95 exacto.

## Regla de decisión, fijada antes de sellar
- **La v7 reemplaza a la v6** solo si, entre las **n** que vuelven, la pregunta está en pie en al menos el **80 %**, con el extremo inferior del IC95 en al menos el **60 %**. Es el mismo umbral con que nació la regla: lo que se añade debe valer como lo que ya hay.
- Si no, la v6 sigue y el negativo se documenta aquí. Tampoco se devuelve una sola palabra mirando esta muestra: eso sería otra versión, con otra medida.
- La rama **v6** es diagnóstica y no decide. La línea «veredicto» que imprime `repartida.py abrir` aplica la regla de SPEC-0006 a esa rama y **no** es la de esta spec.

## Criterios de aceptación
- [ ] CA-1. Conteo de la v7 y de lo que vuelve, con la v6 contenida en la v7.
- [ ] CA-2. El sello se sube a main antes de revisar.
- [ ] CA-3. La hoja revisada a ciegas, con su IC95 por rama.
- [ ] CA-4. Veredicto según la regla de arriba.

## Evidencia
Pendiente.
