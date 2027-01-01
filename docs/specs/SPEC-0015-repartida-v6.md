# SPEC-0015: `fraccionamiento-repartido` v6, los temas de trámite que aún se cuelan

Estado: **medida; la v6 reemplaza a la v5** · 2027-01-01 · Sigue a [SPEC-0011](SPEC-0011-repartida-v5.md) y [SPEC-0012](SPEC-0012-v5-dos-tres.md)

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
- [x] CA-1. `repartida.py alertas` cuenta las alertas de la v6, y su reconstrucción por celdas da la misma cifra.
- [x] CA-2. El sello se sube a main antes de revisar.
- [x] CA-3. 60 celdas revisadas a ciegas, con su IC95 por rama.
- [x] CA-4. Veredicto según la regla de arriba.
- [x] CA-5. `probar_repartida.py` comprueba, sin red y en CI, que `--control-de` toma como control lo que la versión vigente emite y la candidata no.

## Evidencia
**CA-1.** 12 543 alertas, y la reconstrucción por celdas da la misma cifra (`repartida.py alertas`). Todas las celdas de la v6 están en la v5.

**CA-2, sello antes de revisar.** El commit `55d8e91` subió esta spec, la v6, `--control-de` y su prueba. El commit `a4af05d` subió el [sello](../muestras/fraccionamiento-repartido-spec0015-v6-1.sello.json) antes de revisar. Recoge la semilla `spec0015-v6-1` y las 375 celdas excluidas. Las poblaciones en la mitad de ajuste eran 5 973 de la v6 y 126 quitadas. Lleva también las huellas de la v6 (`2aedfd30…`), de la v5 usada como control (`e216eded…`), del script (`600f534f…`, el de `55d8e91`), de la hoja y de la llave. Resultado sin nombres: [`…spec0015-v6-1.resultado.json`](../muestras/fraccionamiento-repartido-spec0015-v6-1.resultado.json).

**CA-3, medida.** Revisó un agente, a ciegas, las 60 celdas barajadas, con el criterio de SPEC-0005.

| Rama | n | Pregunta en pie | IC95 exacto |
|---|---|---|---|
| **Quitadas por la v6** (decide) | 30 | **9 (30 %)** | **15–49 %** |
| v6 (diagnóstica) | 30 | 24 (80 %) | 61–92 % |

Fisher, una cola, v6 sobre quitadas: p = 0,0001. En la rama v6 hubo además 1 explicación inocente: osteosíntesis para pacientes identificados.

**CA-4, veredicto según la regla fijada: la v6 reemplaza a la v5.** 9 de 30 ≤ 12.

**Qué quita bien y qué no** (las 30 quitadas, por la primera palabra del tema):
- «accesorios»: 4 de 15 en pie. Casi siempre junta accesorios de cosas distintas.
- «carq», «solicitado», «solicito», «laboratorio», «local», «sinad», «gerencia»: 0 de 9 en pie.
- «mejoramiento apoyo»: **4 de 5 en pie**. Son órdenes que citan el código de un mismo proyecto, y la regla 4 del criterio las cuenta como la misma necesidad.
- «ejecucion obra»: 1 de 1 en pie, por la misma razón.

Así que MEJORAMIENTO, EJECUCION y OBRA quitan sobre todo preguntas reales. La regla fijada se cumple con ellas dentro, y no se retocan con esta muestra. Sacarlas de la lista sería una v7 con su propia medida.

**Implementación.** La ficha y el SQL de la v6 pasaron a `reglas/` (el SQL no cambia; la ficha sube a `version = 6` y amplía `sin_objeto`). La ficha sigue citando las medidas de la v5 y añade esta. En `crates/infra/tests/reglas.rs`, `fraccionamiento_repartido` suma un caso: un tema solo de trámite («plan de trabajo») no alerta.

**Lo que esta medida no dice.** Revisó un agente, no una persona. La hoja no decía la rama, pero muchos temas quitados («carq solicitud», «accesorios») la delatan, como pasó con el control de SPEC-0006.
