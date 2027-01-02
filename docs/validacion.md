# Validación de reglas

Criterios y avance: [SPEC-0002](specs/SPEC-0002-validar-reglas.md). Muestras nuevas: `python -I -X utf8 scripts/validar.py regla <id> 30`.

Una regla pasa a `validada` cuando se mide su precisión sobre una muestra al azar revisada a mano. Ninguna lo está todavía: hacen falta al menos 30 casos por regla.
Cada fila dice qué afirmó la regla y qué dicen los documentos oficiales. No califica la conducta de nadie.

| Fecha | Regla | Caso | ¿El dato era cierto? | Evidencia |
|---|---|---|---|---|
| 2026-12-28 | postor-unico | `ocds-dgv273-seacev3-2026-2426-60` (ENAPU) | Sí | El acta de la LP-ABR-6-2026 evalúa «la única oferta calificada» (Cuadro de evaluación técnica, pág. 3); el OECE registra 1 oferta. |
| 2026-12-28 | socios-comunes | el mismo | No se sostiene | El proceso reúne dos convocatorias (LP-3-2026, desierta, y LP-ABR-6-2026). La regla ya no alerta cuando se mezclan. |

Este caso se eligió por su puntaje, no al azar: sirve para corregir la regla, no para estimar su precisión.

## Muestras al azar, 2026-12-28
Ocho alertas por regla, ordenadas por `md5('muestra1' || id)` entre las de 2024 a 2026 y contrastadas con los documentos del SEACE.
Se mide si **el dato** es cierto, no si hubo una irregularidad. Con ocho casos el margen es amplio: 8 de 8 solo permite afirmar una precisión de al menos 63 % (intervalo exacto del 95 %).

| Regla | Dato confirmado | Qué se aprendió |
|---|---|---|
| postor-unico (v2, reemplazada) | 8 de 8 | Las actas muestran un solo postor. Mide lo que señala, no lo que se le escapa, que es mucho: [OBS-0001](observaciones/OBS-0001-ofertas-del-oece-infladas.md). Hay explicaciones habituales: mantenimiento de una marca concreta, telefonía móvil, seguros y segundas convocatorias tras quedar desierta la primera. |
| monto-crece (v1) | 6 de 8 completos, 2 en parte | En los 2 parciales se halló el adicional, pero no todas las contrataciones complementarias que completan la suma. 5 de 8 llegaban justo al 25 % permitido: por eso la v2 solo avisa si se supera. Falta repetir la muestra con la v2. |

**Desde DT-012 (2026-12-31), el `id` de alerta incluye el detalle.** Por eso `validar.py regla` ya no reproduce el orden `md5('muestra1' || id)` de estas dos muestras. Los OCID de abajo siguen siendo el registro válido de lo que se revisó; lo que se pierde es poder regenerarlas con ese comando. Las muestras de SPEC-0002 no dependen del `id`: las fases 1 a 3 usan su propia clave y sus mitades (entidad × proveedor × mes), y la fase 4 usa OCID y detalle. Siguen valiendo.

Casos de postor-unico: `2025-80751-1`, `2024-10502-93`, `2025-1303-2`, `1157638`, `1228787`, `1207355`, `2024-10247-616`, `1212716`.
Casos de monto-crece: `1140268`, `1160861`, `1176784`, `2024-2000-325`, `1142024`, `2024-10199-71`; en parte, `1125175` y `2024-21-31`.
Todos llevan el prefijo `ocds-dgv273-seacev3-`.

## Muestra sellada, 2026-12-31: `fraccionamiento`
Semilla `spec0002-fraccionamiento-1`, 40 alertas al azar por versión de la **mitad de prueba** (la de ajuste no se usó para medir), sellada antes de revisar ([sello](muestras/fraccionamiento-spec0002-fraccionamiento-1.sello.json), [resultado](muestras/fraccionamiento-spec0002-fraccionamiento-1.resultado.json)). Protocolo y cajas en [SPEC-0002, fase 1](specs/SPEC-0002-validar-reglas.md#fase-1). Se repite con `python -I -X utf8 scripts/medir.py sellar fraccionamiento <semilla> 40 <carpeta v1> reglas`.

| Versión | Alertas | La afirmación se sostiene | Intervalo exacto del 95 % |
|---|---|---|---|
| v1 | 25 369 | 33 de 40 | 67–93 % |
| v2 | 23 104 | 38 de 40 | 83–99 % |

La v2 mantiene alerta en las 33 preguntas en pie de la muestra de la v1. Revisó un agente leyendo solo las descripciones de CONOSCE; falta que una persona repita al menos 20 casos.

## Lo que no ve, 2026-12-31: `fraccionamiento`
Semilla `spec0002-fraccionamiento-ca3-1`: 40 celdas al azar de las 23 344 de la mitad de prueba que ninguna versión alerta, y 10 señuelos con alerta, en una misma hoja ciega ([sello](muestras/fraccionamiento-spec0002-fraccionamiento-ca3-1.sello.json), [resultado](muestras/fraccionamiento-spec0002-fraccionamiento-ca3-1.resultado.json)). En 14 de 40 había una pregunta en pie (IC95 21–52 %): unos 8 170 escapes y una sensibilidad estimada del 53 % (43–65 %). Protocolo en [SPEC-0002, fase 2](specs/SPEC-0002-validar-reglas.md#fase-2).

## Candidata v3, 2026-12-31: `fraccionamiento`
Dos muestras selladas de la mitad de prueba ([sello y resultado de alertas nuevas](muestras/fraccionamiento-spec0002-fraccionamiento-v3-alertas-1.resultado.json), [de celdas](muestras/fraccionamiento-spec0002-fraccionamiento-v3-celdas-1.resultado.json)):
- Las alertas nuevas se sostienen en 30 de 30 (IC95 88–100 %).
- En 20 de 40 celdas sin alerta había una pregunta en pie (IC95 34–66 %).

No pasó la regla de decisión, y la v2 sigue vigente ([fase 3](specs/SPEC-0002-validar-reglas.md#fase-3)).

## Estrategia nueva, 2026-12-31: compras repartidas entre empresas vinculadas
Semilla `spec0005-vinculos-1`: 30 celdas nuevas de la rama vinculada y 30 de una línea base sin vínculo, de una mitad de prueba propia, en una hoja ciega ([sello](muestras/vinculos-spec0005-vinculos-1.sello.json), [resultado](muestras/vinculos-spec0005-vinculos-1.resultado.json)). La pregunta se sostiene en 28 de 30 vinculadas (IC95 78–99 %) y en 20 de 30 de la base (47–83 %); Fisher p = 0,011. Pasa la regla fijada como candidata experimental, pero la ventaja sobre la base no resiste comparar solo celdas de 2 proveedores (p = 0,30) ni la lectura estricta de «misma necesidad» (p = 0,13). No es una regla todavía ([SPEC-0005](specs/SPEC-0005-vinculos.md)).

**Confirmación, 2027-01-01.** Semilla `spec0005-vinculos-confirmacion-1`: 50 celdas por rama, todas de 2 proveedores, sin las 60 anteriores, con el criterio de «misma necesidad» escrito antes de sellar ([sello](muestras/vinculos-spec0005-vinculos-confirmacion-1.sello.json), [resultado](muestras/vinculos-spec0005-vinculos-confirmacion-1.resultado.json)). Vinculada 30 de 50 (IC95 45–74 %), base 33 de 50 (51–79 %), Fisher p = 0,80. **No se confirma**: no nace `fraccionamiento-vinculado`.

## Muestra sellada, 2027-01-01: `fraccionamiento-repartido`
Semilla `spec0006-repartida-1`: 50 alertas al azar de la mitad de ajuste de `corrup-vinculos`, nunca mirada, y 25 controles, en una hoja ciega ([sello](muestras/fraccionamiento-repartido-spec0006-repartida-1.sello.json), [resultado](muestras/fraccionamiento-repartido-spec0006-repartida-1.resultado.json)). Pregunta en pie en **42 de 50 (IC95 71–93 %)**; en los controles, 4 de 25 (4–36 %). Pasa la regla fijada por dos casos y nace como experimental. Revisó un agente; falta la repetición humana ([SPEC-0006](specs/SPEC-0006-compra-repartida.md)).

## Muestra sellada, 2027-01-01: `fraccionamiento-repartido` v2, servicios
Semilla `spec0008-servicios-1`: 50 alertas de servicios al azar de la mitad de ajuste de `corrup-vinculos` ([sello](muestras/fraccionamiento-repartido-spec0008-servicios-1.sello.json), [resultado](muestras/fraccionamiento-repartido-spec0008-servicios-1.resultado.json)). Pregunta en pie en **47 de 50 (IC95 84–99 %)**. La v2 reemplaza a la v1; la medida de bienes de SPEC-0006 sigue valiendo porque los bienes no cambiaron ([SPEC-0008](specs/SPEC-0008-repartida-servicios.md)).

## Muestra sellada, 2027-01-01: `fraccionamiento-repartido` v3, mantenimiento
Semilla `spec0009-mantenimiento-2`: 50 alertas de mantenimiento de vehículos y maquinaria, al azar de la mitad de ajuste ([sello](muestras/fraccionamiento-repartido-spec0009-mantenimiento-2.sello.json), [resultado](muestras/fraccionamiento-repartido-spec0009-mantenimiento-2.resultado.json)). Pregunta en pie en **44 de 50 (IC95 76–96 %)**. La muestra 1 se anuló antes de revisar por un fallo del instrumento ([SPEC-0009](specs/SPEC-0009-repartida-mantenimiento.md)).

## Muestra sellada, 2027-01-01: `fraccionamiento-repartido` de 4 a 6 proveedores (negativo)
Semilla `spec0010-proveedores-1`: 50 alertas nuevas de la candidata v4 ([sello](muestras/fraccionamiento-repartido-spec0010-proveedores-1.sello.json), [resultado](muestras/fraccionamiento-repartido-spec0010-proveedores-1.resultado.json)). Pregunta en pie en **36 de 50 (IC95 57–84 %)**: no pasa, y la regla sigue en 2 o 3 proveedores ([SPEC-0010](specs/SPEC-0010-repartida-mas-proveedores.md)).

## Muestra sellada, 2027-01-01: `fraccionamiento-repartido` v5, de 4 a 6 proveedores
Semilla `spec0011-v5-1`: 50 alertas de 4 a 6 proveedores de la v5, sin las 50 celdas de SPEC-0010 ([sello](muestras/fraccionamiento-repartido-spec0011-v5-1.sello.json), [resultado](muestras/fraccionamiento-repartido-spec0011-v5-1.resultado.json)). Pregunta en pie en **41 de 50 (IC95 69–91 %)**. Pasa la regla fijada por un caso ([SPEC-0011](specs/SPEC-0011-repartida-v5.md)).

## Muestra sellada, 2027-01-01: `fraccionamiento-repartido` v5, de 2 o 3 proveedores
Semilla `spec0012-v5-2a3-1`: 50 alertas de 2 o 3 proveedores de la v5, sin las 225 celdas ya vistas de ese tramo ([sello](muestras/fraccionamiento-repartido-spec0012-v5-2a3-1.sello.json), [resultado](muestras/fraccionamiento-repartido-spec0012-v5-2a3-1.resultado.json)). Pregunta en pie en **42 de 50 (IC95 71–93 %)**: 33 de 40 en bienes y 9 de 10 en servicios. Se confirma la regla fijada ([SPEC-0012](specs/SPEC-0012-v5-dos-tres.md)).

## Muestra sellada, 2027-01-01: `fraccionamiento-corte-de-mes` (negativo)
Semilla `spec0013-corte-1`: 50 ventanas de 30 días que cruzan el cambio de mes, de la mitad de ajuste de SPEC-0002 en sus dos meses ([sello](muestras/fraccionamiento-corte-de-mes-spec0013-corte-1.sello.json), [resultado](muestras/fraccionamiento-corte-de-mes-spec0013-corte-1.resultado.json)). Pregunta en pie en **26 de 50 (IC95 37–66 %)**: no pasa, y la candidata no se añade ([SPEC-0013](specs/SPEC-0013-corte-de-mes.md)).

## Muestra sellada, 2027-01-01: `fraccionamiento-repartido-corte-de-mes`
Semilla `spec0017-rcorte-1`: 50 ventanas de 30 días, de 2 a 6 proveedores, que cruzan el cambio de mes, con sus dos meses en la mitad de ajuste de `corrup-vinculos` ([sello](muestras/fraccionamiento-repartido-corte-de-mes-spec0017-rcorte-1.sello.json), [resultado](muestras/fraccionamiento-repartido-corte-de-mes-spec0017-rcorte-1.resultado.json)). Pregunta en pie en **43 de 50 (IC95 73–94 %)**. Pasa la regla fijada y nace como experimental ([SPEC-0017](specs/SPEC-0017-repartida-corte-de-mes.md)).

## Muestra sellada, 2027-01-01: `fraccionamiento-repartido` v7, lo que devuelve
Semilla `spec0016-v7-1`: las 27 celdas que vuelven con la v7 y no se habían visto, barajadas con 10 de la v6 ([sello](muestras/fraccionamiento-repartido-spec0016-v7-1.sello.json), [resultado](muestras/fraccionamiento-repartido-spec0016-v7-1.resultado.json)). Entre las que vuelven, pregunta en pie en **22 de 27 (IC95 62–94 %)**, por un caso sobre el umbral. La v7 reemplaza a la v6 ([SPEC-0016](specs/SPEC-0016-repartida-v7.md)).

## Muestra sellada, 2027-01-01: `fraccionamiento-repartido` v6, lo que quita
Semilla `spec0015-v6-1`: 30 celdas que la v5 emite y la v6 no, barajadas con 30 de la v6 ([sello](muestras/fraccionamiento-repartido-spec0015-v6-1.sello.json), [resultado](muestras/fraccionamiento-repartido-spec0015-v6-1.resultado.json)). Entre las quitadas, pregunta en pie en **9 de 30 (IC95 15–49 %)**; en la v6, 24 de 30 (IC95 61–92 %). La v6 reemplaza a la v5 ([SPEC-0015](specs/SPEC-0015-repartida-v6.md)).

## Muestra sellada, 2027-01-01: `fraccionamiento-corte-de-mes` v2
Semilla `spec0014-corte-v2-1`: 50 alertas de la v2, de la mitad de ajuste de SPEC-0002 en sus dos meses, sin las 50 celdas de SPEC-0013 ([sello](muestras/fraccionamiento-corte-de-mes-spec0014-corte-v2-1.sello.json), [resultado](muestras/fraccionamiento-corte-de-mes-spec0014-corte-v2-1.resultado.json)). Pregunta en pie en **43 de 50 (IC95 73–94 %)**. Pasa la regla fijada y nace como experimental ([SPEC-0014](specs/SPEC-0014-corte-de-mes-v2.md)).

## Muestra sellada, 2027-01-01: la lista `sin_objeto` unida, lo que quita en tres reglas
Semilla `spec0021-sin-objeto-1`: 25 celdas que la lista unida quita (10 de `fraccionamiento-repartido`, 10 de `fraccionamiento-corte-de-mes` y 5 de `fraccionamiento-repartido-corte-de-mes`, todas las que quedaban sin ver en la mitad de ajuste), barajadas con 12 que siguen. Se excluyeron las 622 celdas de las doce muestras anteriores ([sello](muestras/sin-objeto-spec0021-sin-objeto-1.sello.json), [resultado](muestras/sin-objeto-spec0021-sin-objeto-1.resultado.json)). Entre las quitadas, pregunta en pie en **2 de 25 (IC95 1–26 %)**, con un máximo fijado de 10. En las que siguen, en 10 de 12 (IC95 52–98 %). La lista unida reemplaza a las tres: v8, v3 y v2 ([SPEC-0021](specs/SPEC-0021-sin-objeto-unificada.md)).

## Lo que ve la familia de lo que `fraccionamiento` no ve, 2027-01-01
Sobre las 40 celdas de control ya revisadas de la fase 2 de SPEC-0002, sin revisar nada de nuevo ([resultado](muestras/familia-spec0022.resultado.json)). De las 14 con la pregunta en pie, alguna alerta de las otras cuatro reglas incluye al menos una orden de **5 (IC95 13–65 %)**: 4 las cubre `fraccionamiento-repartido` y 1 `fraccionamiento-corte-de-mes`. Con eso, la familia ve **~70 % (59–83 %)** de las celdas con pregunta, frente al ~53 % de `fraccionamiento` sola. Pero en 3 de las 5 la alerta incluye una sola orden de la celda. Con al menos 2 órdenes serían 2 de 14 y ~59 % ([SPEC-0022](specs/SPEC-0022-lo-que-ve-la-familia.md)).

## Muestra sellada, 2027-01-02: `buena-pro-sobre-referencial` (negativo, por volumen)
Obras adjudicadas sobre el 110 % del valor referencial, que el TUO de la Ley 30225 (art. 28.2) manda rechazar. Los datos son de CONOSCE `ADJUDICACIONES`, convocadas hasta el 21-04-2025 ([sello](muestras/buena-pro-sobre-referencial-spec0031-referencial-1.sello.json), [resultado](muestras/buena-pro-sobre-referencial-spec0031-referencial-1.resultado.json)). De 14 421 ítems de obra, solo 2 cruzan el tope. Los 2, revisados a ciegas, tienen la pregunta en pie (IC95 16–100 %), pero 2 < 100 alertas: no nace ([SPEC-0031](specs/SPEC-0031-buena-pro-sobre-el-valor-referencial.md)).

## Muestra sellada, 2027-01-02: `ganadores-se-turnan` v1 (negativo)
Dos empresas que ofertan juntas en 5 o más concursos de una entidad, se turnan la buena pro y casi nunca gana otra. Datos de CONOSCE `POSTOR` y `ADJUDICACIONES`, 2024 a 2026 ([sello](muestras/ganadores-se-turnan-spec0033-turnos-1.sello.json), [resultado](muestras/ganadores-se-turnan-spec0033-turnos-1.resultado.json)). Son 252 alertas. Pregunta en pie en **33 de 50 (IC95 51–79 %)**: no nace. Se cuelan la especialización y la competencia amplia ([SPEC-0033](specs/SPEC-0033-ganadores-que-se-turnan.md)).

## Muestra sellada, 2027-01-02: `ganadores-se-turnan` v2 (nace)
La v1, con dos condiciones fijadas más: la misma clase de ítem y una mediana de 4 postores o menos. Son 137 alertas, y la muestra deja fuera las 50 de la v1 ([sello](muestras/ganadores-se-turnan-spec0034-turnos-v2-1.sello.json), [resultado](muestras/ganadores-se-turnan-spec0034-turnos-v2-1.resultado.json)). Pregunta en pie en **49 de 50 (IC95 89–100 %)**. El binario real de Linux da las mismas 137 alertas que `medir.py`, una por una ([SPEC-0034](specs/SPEC-0034-ganadores-se-turnan-v2.md)).

## Muestra sellada, 2027-01-02: `oferta-de-resguardo` (nace)
Una empresa oferta en 6 o más concursos de una entidad y nunca gana. En el 80 % o más ganó la misma empresa, con pocos postores. Son 132 alertas ([sello](muestras/oferta-de-resguardo-spec0035-resguardo-1.sello.json), [resultado](muestras/oferta-de-resguardo-spec0035-resguardo-1.resultado.json)). Pregunta en pie en **49 de 50 (IC95 89–100 %)** ([SPEC-0035](specs/SPEC-0035-oferta-de-resguardo.md)).

## Muestra sellada, 2027-01-02: `consorcio-y-oferta-propia` (nace)
En un ítem gana un consorcio y una de sus integrantes presentó además su propia oferta. Son 298 alertas ([sello](muestras/consorcio-y-oferta-propia-spec0036-consorcio-1.sello.json), [resultado](muestras/consorcio-y-oferta-propia-spec0036-consorcio-1.resultado.json)), y **50 de 50** en pie (IC95 93–100 %). La revisión solo comprueba que el dato se sostiene; que sean dos ofertas reales descansa en el contraste de SPEC-0001 ([SPEC-0036](specs/SPEC-0036-consorcio-y-oferta-propia.md)).

## Contraste con la Contraloría, 2027-01-02 (negativo)
De 30 informes de control con «fraccionamiento» en el título (2024–2026), 22 se ven en los datos, y la familia de fraccionamiento alerta en 6 (27 %, IC95 11–50 %). En las entidades de control alerta en el 19 %. No pasa el criterio fijado, que pedía la mitad y 1,5 veces el control ([SPEC-0029](specs/SPEC-0029-contraste-con-la-contraloria.md), [resultado](muestras/contraloria-spec0029.resultado.txt)).

## Casos conocidos, 2027-01-01
Hasta aquí se medía si lo señalado se sostiene. [SPEC-0018](specs/SPEC-0018-casos-conocidos.md) mide lo contrario: qué ven las reglas de lo que la Contraloría o la prensa ya documentaron. De 11 casos ciegos, 5 eran visibles en los datos, y las diez reglas de entonces detectaban **1 de 5**. Son muy pocos para estimar una sensibilidad. Se repite con `scripts/casos.py`.

## Muestras selladas, 2027-01-01: tres candidatas de SPEC-0018
- `fraccionamiento-persona` v1: **44 de 50 (IC95 76–94 %)**. Entra como experimental. Cuatro de las 44 eran discutibles; sin ellas serían 40 de 50, justo en el umbral ([sello](muestras/fraccionamiento-persona-spec0017-1.sello.json), [resultado](muestras/fraccionamiento-persona-spec0017-1.resultado.json)).
- `directa-inusual` v1 y v2: **36 de 50** las dos veces (IC95 58–83 %). No entra.
- `sin-proceso-habitual`: **13 de 25** (IC95 33–70 %). No entra.

## Muestras selladas, 2027-01-01: `fraccionamiento-anual`
- v1, semilla `spec0020-anual-1`: **40 de 50 (IC95 66–90 %)**, tres discutibles. Se retiró.
- v2, semilla `spec0020-anual-2`, en entidades no vistas: **45 de 50 (IC95 78–97 %)**; 43 con los dudosos en contra. Entra como experimental ([SPEC-0020](specs/SPEC-0020-partida-en-el-anio.md)).

## Muestras selladas, 2027-01-01: un solo ofertante y la anual v3
Entre paréntesis, con los casos dudosos en contra, que es lo que decide.
- `unico-repetido` v1: **45 de 50 (41)**, IC95 78–97 %. Entra como experimental ([SPEC-0023](specs/SPEC-0023-unico-ofertante.md)).
- `postor-unico` v3: **42 de 50 (37)**, IC95 71–93 %. No entra.
- `fraccionamiento-anual` v3: **28 de 50 (20)**, IC95 41–70 %. No entra; sigue la v2 ([SPEC-0020](specs/SPEC-0020-partida-en-el-anio.md)).

## Muestras selladas, 2027-01-01: comparar por el texto y pagar tarde
Entre paréntesis, con los casos dudosos en contra, que es lo que decide ([SPEC-0024](specs/SPEC-0024-comparar-por-texto-y-pagar-tarde.md)).
- `postor-unico` v4: **49 de 50 (42)**, IC95 89–100 %. Entra y reemplaza a la v2.
- `fraccionamiento-anual` v4: **45 de 50 (38)**, IC95 78–97 %. No entra; sigue la v2.

## Muestra sellada, 2027-01-01: `socios-comunes` v3
Por pareja de empresas, no por alerta: **49 de 50 (47)**, IC95 89–100 %. Se queda ([SPEC-0025](specs/SPEC-0025-socios-comunes-y-tandas.md)).

## Conteo con el binario real de las versiones de SPEC-0021, 2027-01-01
Con el binario de Linux del CI de la adopción (ejecución `53197017499`, commit `33bfe1d`, SHA-256 `092f3dc4…`), sobre las mismas 10 893 300 órdenes. `corrup analizar` tardó 455 s con `CORRUP_MEMORIA=500MB`, un hilo y `CORRUP_TEMPORAL=8GB`. `scripts/comparar_binario.py` comparó alerta por alerta las tres reglas que cambiaron:

| Regla | Versión | Binario | `medir.py` | Iguales (id, detalle, fecha) | Diferencia máxima en montos |
|---|---|---|---|---|---|
| `fraccionamiento-repartido` | 8 | 12 517 | 12 517 | sí | 2,9 × 10⁻¹¹ |
| `fraccionamiento-corte-de-mes` | 3 | 2 853 | 2 853 | sí | 2,9 × 10⁻¹¹ |
| `fraccionamiento-repartido-corte-de-mes` | 2 | 5 224 | 5 224 | sí | 2,9 × 10⁻¹¹ |

Ninguna alerta está solo en uno de los dos. En la misma ejecución, `fraccionamiento` dio 23 104 y `fraccionamiento-persona`, 324, como en el conteo de abajo; esas dos no cambiaron.

## Conteo con el binario real de las cinco reglas de fraccionamiento, 2027-01-01
Es de las versiones anteriores a SPEC-0021: `fraccionamiento-repartido` v7, `fraccionamiento-corte-de-mes` v2 y `fraccionamiento-repartido-corte-de-mes` v1. Las nuevas se contaron arriba.

Se repitió la comparación con el binario de Linux del CI (ejecución `53165228892`, commit `b5e076c`, SHA-256 `3649ba16…`), sobre las mismas 10 893 300 órdenes de CONOSCE (2024-01 a 2026-11). `corrup analizar` tardó 447 s con `CORRUP_MEMORIA=500MB`, un hilo y `CORRUP_TEMPORAL=8GB`. Con el tope temporal fijo de 1 GB, el mismo binario fallaba al guardar: de ahí `CORRUP_TEMPORAL` (commit `b5e076c`).

| Regla | Versión | Binario | `medir.py` | Iguales (id, detalle, fecha) | Diferencia máxima en montos |
|---|---|---|---|---|---|
| `fraccionamiento` | 2 | 23 104 | 23 104 | sí | 4,7 × 10⁻¹⁰ |
| `fraccionamiento-repartido` | 7 | 12 624 | 12 624 | sí | 2,9 × 10⁻¹¹ |
| `fraccionamiento-corte-de-mes` | 2 | 2 923 | 2 923 | sí | 2,9 × 10⁻¹¹ |
| `fraccionamiento-persona` | 1 | 324 | 324 | sí | 0 |
| `fraccionamiento-repartido-corte-de-mes` | 1 | 5 265 | 5 265 | sí | 2,9 × 10⁻¹¹ |

Ninguna alerta está solo en uno de los dos. Las siete reglas que leen el OECE dijeron «no disponible».

## Conteo con el binario real, 2027-01-01
El binario de Linux del CI (ejecución `53125405106`, commit `e31fa9f`, SHA-256 `7d2e6afc…`) ejecutó `corrup analizar` sobre las mismas 10 893 300 órdenes de CONOSCE (2024-01 a 2026-11) con las que `medir.py` contó todo lo de esta página. Tardó 208 s con `CORRUP_MEMORIA=350MB` y un hilo. `scripts/comparar_binario.py` comparó las alertas una por una:
- `fraccionamiento` v2: **23 104 en los dos**, con los mismos `id`, detalles y fechas.
- `fraccionamiento-repartido` v5: **12 836 en los dos**, con los mismos `id`, detalles y fechas.
- Valor y monto coinciden hasta 1,4 × 10⁻⁸ soles. En 6 alertas de `fraccionamiento`, la suma en coma flotante cae justo en medio céntimo, y su redondeo a céntimos difiere entre los dos. El detalle no cambia, porque suma en decimal (DT-011).

Las siete reglas que leen el OECE dijeron «no disponible», como deben. La comparación no cubre la lectura de los Excel de CONOSCE (`conosce.rs` frente a `medir.py cargar`): las dos bases parten del mismo Parquet.

## Lista para una persona: repetición de 20 casos por regla
Semilla `spec0007-repeticion-1`: 20 casos ya revisados por el agente de `fraccionamiento` v2 y 20 de `fraccionamiento-repartido` v1, en una hoja que no muestra lo que decidió ([sello](muestras/repeticion-spec0007-repeticion-1.sello.json), instrucciones en [SPEC-0007](specs/SPEC-0007-repeticion-humana.md)). Una segunda hoja (`spec0007-repeticion-c-1`, [sello](muestras/repeticion-spec0007-repeticion-c-1.sello.json)) trae 20 casos de SPEC-0011, la medida que pasó por un caso. Una tercera (`spec0007-repeticion-d-1`, [sello](muestras/repeticion-spec0007-repeticion-d-1.sello.json)) trae 20 de SPEC-0014, la regla `fraccionamiento-corte-de-mes`, y una cuarta (`spec0007-repeticion-e-1`, [sello](muestras/repeticion-spec0007-repeticion-e-1.sello.json)), 20 de SPEC-0017, `fraccionamiento-repartido-corte-de-mes`. La medida del agente se da por repetida si la persona coincide en 17 de 20. Hasta entonces, todas las cifras de esta página son de agente.

## Pendiente: `monto-crece` v2
Fijada el 2026-12-31 con la semilla `spec0002-monto-crece-v2-1`: 30 casos de la mitad de prueba, excluidos los 8 de la v1. Se ejecuta con `scripts/validar.py sellar` donde el OECE responda ([SPEC-0002, fase 4](specs/SPEC-0002-validar-reglas.md#fase-4)). Aquí no se pudo: el OECE responde 403.
