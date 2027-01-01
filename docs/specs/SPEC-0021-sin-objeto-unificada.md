# SPEC-0021: una sola lista `sin_objeto` para las tres reglas que la usan

Estado: **medida; la lista unida reemplaza a las tres** · 2027-01-01 · Sigue a [SPEC-0014](SPEC-0014-corte-de-mes-v2.md), [SPEC-0016](SPEC-0016-repartida-v7.md) y [SPEC-0017](SPEC-0017-repartida-corte-de-mes.md)

## Problema
Tres reglas descartan los temas que no dicen qué se compró con el parámetro `sin_objeto`: `fraccionamiento-repartido`, `fraccionamiento-corte-de-mes` y `fraccionamiento-repartido-corte-de-mes`. Las tres listas se separaron al medir cada regla por su lado:
- **`fraccionamiento-corte-de-mes` v2** no tiene 14 palabras que `fraccionamiento-repartido` añadió en SPEC-0015 y conservó en SPEC-0016: CARQ, SOLICIT…, EXPTE, SINAD, SMCMN, PLAN(ES), TRABAJO(S), GERENCIA, SUBGERENCIA, GESTION, EDUCATIVO(S), NIVEL, ACCESORIOS y LLAMKASUN.
- **`fraccionamiento-repartido` v7** y **`fraccionamiento-repartido-corte-de-mes` v1** no tienen 6 palabras que SPEC-0014 añadió a `fraccionamiento-corte-de-mes`: DEBE, FUERA, PETITORIO, CCMN, FINALIDAD y GENERICA(S).
- Ninguna tiene **SUMINISTRO(S)**, **CONSUMIBLE(S)** ni **MEDICINA(S)**. Tres de los siete «sin pregunta» de SPEC-0017 fueron temas así: «material, insumos e instrumental», «consumibles» y «suministros».

Así, la misma compra descrita con las mismas palabras puede salir en una regla y no en la otra. Esto no se puede explicar y no se eligió así.

## La candidata: la lista unida
Es la unión de las listas vigentes más esas tres palabras, **59 en total**, igual en las tres reglas:
- [`fraccionamiento-repartido-v8/`](../candidatas/fraccionamiento-repartido-v8/);
- [`fraccionamiento-corte-de-mes-v3/`](../candidatas/fraccionamiento-corte-de-mes-v3/);
- [`fraccionamiento-repartido-corte-de-mes-v2/`](../candidatas/fraccionamiento-repartido-corte-de-mes-v2/).

El SQL no cambia; solo cambian la lista y la versión de cada ficha. Como antes, un tema sale solo si **todas** sus palabras están en la lista.

**Conjunto de diseño.** Las 20 palabras que unas reglas tienen y otras no ya se midieron, cada una en la regla que las adoptó (SPEC-0014 y SPEC-0015). Las tres nuevas salen de los «sin pregunta» de SPEC-0017. Esta medida no vuelve a mirar esas muestras: todas sus celdas quedan fuera.

**Conteo, antes de sellar** (solo cifras; `sin_objeto.py contar`, con 500 MB y un hilo). La lista unida no añade ninguna alerta en ninguna regla; quita 218:

| Regla | Vigente | Con la lista unida | Quita | En la mitad de ajuste |
|---|---|---|---|---|
| `fraccionamiento-repartido` (v7 → v8) | 12 624 | 12 517 | 107 (0,8 %) | 62 |
| `fraccionamiento-corte-de-mes` (v2 → v3) | 2 923 | 2 853 | 70 (2,4 %) | 22 |
| `fraccionamiento-repartido-corte-de-mes` (v1 → v2) | 5 265 | 5 224 | 41 (0,8 %) | 8 |

Por tema, lo quitado es sobre todo:
- en `fraccionamiento-repartido`, «suministros» (18), «ccmn insumos» (11), «consumibles» (11), «ccmn medicamentos» (7), «ccmn» y «medicina» (6 cada uno);
- en `fraccionamiento-corte-de-mes`, «medicinas» (36), «gerencia gestion» (5), «farmacia solicita» y «suministros» (4 cada uno);
- en `fraccionamiento-repartido-corte-de-mes`, «ccmn insumos» y «suministros» (7 cada uno), y «consumibles» (5).

Un conteo hecho aparte, con otro script, dio las mismas cifras.

## Por qué se mide lo que quita
La lista unida solo puede quitar alertas, nunca añadirlas. Así que cada versión nueva es la vigente menos unas celdas. Si lo quitado tiene menos preguntas en pie que lo que queda, cada regla sale más precisa por construcción. Lo mismo hizo [SPEC-0015](SPEC-0015-repartida-v6.md).

## Protocolo, fijado antes de sellar
- **Universo.** Las celdas que la versión vigente emite y la unida ya no, en la **mitad de ajuste de cada regla**: `corrup-vinculos` para `fraccionamiento-repartido` y para `fraccionamiento-repartido-corte-de-mes`, y `corrup-particion` para `fraccionamiento-corte-de-mes`. En las ventanas de 30 días, los dos meses deben caer en esa mitad. Se excluyen las celdas de todas las muestras anteriores de estas tres reglas (`--excluir` con sus doce llaves, anuladas incluidas).
- **Muestra.** Semilla **`spec0021-sin-objeto-1`**. Por cada regla entran:
  - **quitadas:** 10 celdas que la vigente emite y la unida no. Si hay menos de 10 sin ver, entran todas; en `fraccionamiento-repartido-corte-de-mes` hay a lo sumo 8;
  - **vigentes:** 4 alertas que siguen, para que la hoja no sea toda de una rama.

  Van barajadas en una sola hoja ciega, que no dice ni la regla ni la rama.
- **Cajas y criterio.** Las cuatro cajas y las reglas 1 a 8 de la [confirmación de SPEC-0005](SPEC-0005-vinculos.md#confirmacion), más la regla 9 de [SPEC-0013](SPEC-0013-corte-de-mes.md) para las ventanas que cruzan el cambio de mes.
- **Medida.** Pregunta en pie (caja 4) por rama, con su IC95 exacto (Clopper-Pearson). El desglose por regla se informa, pero no decide.

## Regla de decisión, fijada antes de sellar
- **La lista unida reemplaza a las tres listas** solo si, entre las **n quitadas** (28 como mucho), la pregunta está en pie en **a lo sumo el 40 %**. Con n = 28, son 11 de 28. Es el umbral de SPEC-0015: con 12 de 30, el extremo superior del IC95 (59 %) quedaba por debajo del inferior de las medidas vigentes de las tres reglas (69 % a 73 %).
- Si no se cumple, las tres listas vigentes siguen y el negativo se documenta aquí. Tampoco se retoca una sola palabra mirando esta muestra: eso sería otra versión, con otra medida.
- La decisión es una sola para las tres reglas, porque lo que se mide es una lista. Con 10 quitadas por regla, el desglose por regla no alcanza para decidir por separado.
- La rama **vigentes** es diagnóstica y no decide.
- Si la lista unida entra, cada ficha sigue citando las medidas de su versión anterior y cita esta como la medida de lo que quitó.

## Criterios de aceptación
- [x] CA-1. `sin_objeto.py contar` da, por regla, lo que quita la lista unida, y confirma que no añade nada.
- [x] CA-2. El sello se sube a main antes de revisar.
- [x] CA-3. La hoja se revisa a ciegas, con el IC95 de cada rama.
- [x] CA-4. Veredicto según la regla de arriba.
- [x] CA-5. `scripts/pruebas/probar_sin_objeto.py` corre sin red y en CI. Comprueba por regla lo que se quita y lo que no, que la hoja no dice la regla ni la rama, que se excluyen las muestras anteriores y que se aplica la regla de decisión.

## Evidencia
**CA-2, sello antes de revisar.** El commit `5f2e685` subió esta spec, las tres candidatas, el instrumento y su prueba, y su CI pasó en verde. El commit `8e33707` subió el [sello](../muestras/sin-objeto-spec0021-sin-objeto-1.sello.json) antes de revisar. Recoge:
- la semilla `spec0021-sin-objeto-1` y las 622 celdas excluidas de las doce muestras anteriores;
- lo que quedaba sin ver en la mitad de ajuste: 61, 20 y 5 quitadas, en el orden de la tabla. Entraron 10, 10 y 5: **n = 25**, así que la regla fijada pide **a lo sumo 10 en pie**. Con 10 de 25, el extremo superior del IC95 es 61 %;
- 4 vigentes de cada regla (12), diagnósticas: **37 casos** en una hoja;
- las huellas de cada vigente y de cada candidata, del script (`1462d43a…`, el de `5f2e685`), de la hoja y de la llave.

`sin_objeto.py abrir` comprobó que la llave coincide con el sello. Resultado sin nombres: [`…spec0021-sin-objeto-1.resultado.json`](../muestras/sin-objeto-spec0021-sin-objeto-1.resultado.json).

**CA-3, medida.** Revisó un agente, a ciegas, los 37 casos barajados, con el criterio de SPEC-0005 y la regla 9 de SPEC-0013. Solo leyó la hoja y el criterio: ni esta spec, ni la llave, ni las candidatas.

| Rama | n | Pregunta en pie | IC95 exacto |
|---|---|---|---|
| **Quitadas por la lista unida** (decide) | 25 | **2 (8 %)** | **1–26 %** |
| Vigentes (diagnóstica) | 12 | 10 (83 %) | 52–98 % |

Fisher, una cola, vigentes sobre quitadas: p = 1,1 × 10⁻⁵. Ningún caso cayó en «dato incorrecto» ni en «explicación inocente».

Por regla (diagnóstico; no decide):

| Regla | Quitadas en pie | Vigentes en pie |
|---|---|---|
| `fraccionamiento-repartido` | 1 de 10 | 4 de 4 |
| `fraccionamiento-corte-de-mes` | 0 de 10 | 3 de 4 |
| `fraccionamiento-repartido-corte-de-mes` | 1 de 5 | 3 de 4 |

**CA-4, veredicto según la regla fijada: la lista unida reemplaza a las tres.** 2 de 25 ≤ 10.

**Qué quita bien y qué no.**
- 23 de las 25 quitadas no dicen qué se compró: «medicinas» (7), medicamentos sin decir cuáles o con solo el código de su cuadro o de su pedido (7), «consumibles» (4), «suministros» (3), «material de laboratorio» y «finalidad genérica».
- Las 2 en pie son de dos temas que juntan palabras de la lista con una descripción que sí nombra el bien: «ccmn equipos», que eran equipos de cómputo, y «suministros», que era tóner para impresoras. Es el mismo límite de siempre: el tema sale si todas sus palabras están en la lista, aunque la descripción completa diga más. No se retoca la lista con esta muestra.
- En las vigentes, los 2 «sin pregunta» son un pago de periodos ya ejecutados (regla 7) y órdenes de proyectos distintos. Los filtros de siempre no los atrapan; no es un efecto de esta lista.

**Implementación.** Las tres fichas pasaron a `reglas/` con la lista unida: `fraccionamiento-repartido` v8, `fraccionamiento-corte-de-mes` v3 y `fraccionamiento-repartido-corte-de-mes` v2. El SQL no cambia. Cada ficha sigue citando la precisión de su versión anterior, que contiene a la nueva, y suma esta medida como la de lo que quitó. En `crates/infra/tests/reglas.rs`, cada regla suma un caso: un tema que solo la lista unida deja fuera ya no alerta. Son «suministros» en las dos repartidas y «accesorios» en la de un proveedor. Antes de subirlos se comprobó con el SQL de `reglas/`, en DuckDB, que la versión anterior sí alertaba con esos casos y la nueva no. `probar_repartida.py` reconstruye la v5 desde la v8. El binario de Linux del CI de la adopción (`33bfe1d`) da, alerta por alerta, las mismas 12 517, 2 853 y 5 224 que `medir.py` ([validación](../validacion.md#conteo-con-el-binario-real-de-las-versiones-de-spec-0021-2027-01-01)).

**Casos conocidos.** `scripts/casos.py`, con el mismo binario y las versiones anteriores (v7, v2 y v1) añadidas a las nuevas, da el mismo resultado de SPEC-0018. De los 5 casos ciegos visibles en los datos, se detecta 1. Ninguna de las tres reglas, ni antes ni después, ve otro caso del banco: la lista unida no hace perder ninguno.

**Lo que esta medida no dice.** Revisó un agente, no una persona. Los temas quitados delatan la rama («medicinas», «consumibles»), como pasó en SPEC-0015.
