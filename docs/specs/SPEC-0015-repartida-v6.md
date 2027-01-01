# SPEC-0015: `fraccionamiento-repartido` v6, los temas de trámite que aún se cuelan

Estado: fijada, sin medir · 2027-01-01 · Sigue a [SPEC-0011](SPEC-0011-repartida-v5.md) y [SPEC-0012](SPEC-0012-v5-dos-tres.md)

## Problema
La v5 se midió sin ajustar nada: 42 de 50 en celdas de 2 o 3 proveedores (SPEC-0012) y 41 de 50 en las de 4 a 6 (SPEC-0011, por un caso). Entre sus «sin pregunta» se repite una forma: temas hechos solo de palabras de trámite o de estructura, que no dicen qué se compró. Ejemplos: «carq solicitud», «plan trabajo», «ejecucion obra», «gerencia gestion», «educativo nivel», «mejoramiento ampliacion», «laboratorio expte», «accesorios», «llamkasun peru».

## Diseño (sobre casos ya revisados; no mide)
El **conjunto de diseño** son los «sin pregunta» de todas las muestras revisadas de esta regla (SPEC-0006 a SPEC-0012). La v6 está en [`docs/candidatas/fraccionamiento-repartido-v6/`](../candidatas/fraccionamiento-repartido-v6/). Es la v5 con 19 palabras más en `sin_objeto`: CARQ, SOLICIT…, EXPTE, SINAD, SMCMN, EJECUCION, OBRA(S), PLAN(ES), TRABAJO(S), GERENCIA, SUBGERENCIA, GESTION, EDUCATIVO(S), NIVEL, MEJORAMIENTO, AMPLIACION, ACCESORIOS y LLAMKASUN.

Un tema sale solo si **todas** sus palabras están en la lista: «ropa trabajo» sigue, porque ROPA no está. PROTECCION se dejó fuera a propósito: sacaría «equipos proteccion», que en las muestras casi siempre tuvo la pregunta en pie. Nada más cambia.

**Conteo, antes de sellar** (solo cifras; `repartida.py alertas`): la v6 da **12 543 alertas**, frente a 12 836 de la v5: quita **293** (2,3 %) y no añade ninguna: las 12 543 celdas de la v6 están todas en la v5. 141 de las quitadas caen en la mitad de ajuste. Por tema, las quitadas son sobre todo «accesorios» (113) y «mejoramiento apoyo» (56); siguen «solicitado gerencia» (16), «laboratorio expte» (12) y «carq solicitud» (8).

## Por qué se mide lo que quita
La v6 es la v5 menos unas celdas. Con tan pocas quitadas, una muestra de 50 de la v6 no podría distinguir su precisión de la de la v5. En cambio, si las quitadas tienen menos preguntas en pie que la v5, la v6 es más precisa por construcción. Por eso la medida que decide es la de **lo que quita**.

## Protocolo, fijado antes de sellar
- **Universo.** Celdas de la mitad de ajuste de `corrup-vinculos`, sin ninguna celda de las muestras anteriores de esta regla (`--excluir` con las siete llaves de SPEC-0006 a SPEC-0012, anuladas incluidas).
- **Muestra.** Semilla **`spec0015-v6-1`**, con dos ramas:
  - **quitadas:** 30 celdas que la v5 emite y la v6 ya no (`--control-de=reglas`);
  - **v6:** 30 alertas de la v6.
  Van barajadas en una sola hoja ciega, que no dice la rama.
- **Cajas y criterio.** Los de SPEC-0008 a SPEC-0012: las cuatro cajas y las reglas 1 a 8 de la [confirmación de SPEC-0005](SPEC-0005-vinculos.md#confirmacion).
- **Medida.** Pregunta en pie (caja 4) por rama, con su IC95 exacto.

## Regla de decisión, fijada antes de sellar
- **La v6 reemplaza a la v5** en `reglas/` solo si, entre las 30 **quitadas**, la pregunta está en pie en **a lo sumo 12** (40 %). Con 12 de 30, el extremo superior del IC95 (59 %) queda por debajo del inferior de las dos medidas de la v5 (69 % y 71 %).
- Si no, la v5 sigue y el negativo se documenta aquí. No se retoca la lista con esta muestra.
- La rama **v6** es diagnóstica: se informa con su IC95, pero no decide. La línea «veredicto» que imprime `repartida.py abrir` aplica la regla de SPEC-0006 a esa rama y **no** es la de esta spec.
- Si la v6 reemplaza a la v5, la ficha sigue citando las medidas de la v5 (SPEC-0011 y SPEC-0012), que son de un conjunto que la contiene, y cita esta medida como la de lo que quitó.

## Criterios de aceptación
- [ ] CA-1. `repartida.py alertas` cuenta las alertas de la v6, y su reconstrucción por celdas da la misma cifra.
- [ ] CA-2. El sello se sube a main antes de revisar.
- [ ] CA-3. 60 celdas revisadas a ciegas, con su IC95 por rama.
- [ ] CA-4. Veredicto según la regla de arriba.
- [ ] CA-5. `probar_repartida.py` comprueba, sin red y en CI, que `--control-de` toma como control lo que la versión vigente emite y la candidata no.

## Evidencia
Pendiente.
