# SPEC-0014: la compra partida por el cambio de mes, v2 con los filtros de `fraccionamiento-repartido`

Estado: **medida; nace como experimental** · 2027-01-01 · Sigue a [SPEC-0013](SPEC-0013-corte-de-mes.md), que dio un negativo

## Problema
SPEC-0013 midió la compra de un proveedor partida por el cambio de mes, que `fraccionamiento` no ve: 5 249 alertas, pero la pregunta se sostuvo en 26 de 50 (IC95 37–66 %). Fallaron sobre todo dos cosas que `fraccionamiento-repartido` ya filtra: temas de salud sin objeto y pagos de lo ya servido. La v1 no tenía esos filtros a propósito, para no ajustar nada antes de medir.

## Diseño (sobre casos ya revisados; no mide)
El **conjunto de diseño** son las 50 celdas revisadas en SPEC-0013. Sirven para diseñar, **no para medir**. La v2 está en [`docs/candidatas/fraccionamiento-corte-de-mes-v2/`](../candidatas/fraccionamiento-corte-de-mes-v2/). Es la v1 con estos cambios:
- **Solo bienes y servicios sobre bienes o locales de la entidad** (la lista `servicios_sobre_bienes` de `fraccionamiento-repartido`: alquiler, transporte, limpieza, seguros, refrigerios, difusión). En el conjunto de diseño, los servicios dieron 6 de 15. Los tres de alquiler estaban en pie.
- **Temas sin objeto fuera**, con la lista `sin_objeto` de `fraccionamiento-repartido` v5. Se añaden seis palabras que aparecieron en el conjunto de diseño: DEBE, FUERA, PETITORIO, CCMN, FINALIDAD y GENÉRICA.
- **Pagos de lo ya servido fuera** (`ya_servido` de la v5), más las órdenes que citan un periodo ya pasado («del 01/11/2024 al 15/11/2024»).
- **Emergencias declaradas en la orden fuera** (`emergencia` de la v5).
- Lo que ya ve `fraccionamiento` se sigue calculando con todas las órdenes, como en la v1.

Sobre el conjunto de diseño, la v2 conserva 22 de las 50 celdas, y 21 de ellas eran pregunta en pie. De las 26 que estaban en pie, pierde 5: tres de servicios que no están en la lista, una con una orden de emergencia y una cuyas órdenes decían «correspondiente al mes». Estas cifras son de diseño y **no** miden la precisión: la lista se ajustó viendo esas celdas.

**Conteo, antes de sellar** (solo cifras; `corte_mes.py alertas docs/candidatas/fraccionamiento-corte-de-mes-v2`): **2 923 alertas** (2 923 `id` distintos): 2 501 de bienes y 422 de servicios. **749** en la mitad de ajuste, con los dos meses dentro.

## Protocolo, fijado antes de sellar
- **Universo de medida.** Las alertas de la v2 con los dos meses en la mitad de ajuste de SPEC-0002, **sin las 50 celdas de SPEC-0013** (`--excluir` con su llave).
- **Muestra.** Semilla **`spec0014-corte-v2-1`**, 50 alertas, ordenadas por `md5(semilla || '|' || clave)`. Sin control.
- **Hoja ciega, cajas y criterio.** Los de SPEC-0013, tal como están escritos: reglas 1 a 9.
- **Medida.** Pregunta en pie (caja 4) sobre n, con su IC95 exacto (Clopper-Pearson).

## Regla de decisión, fijada antes de sellar
La de SPEC-0006 y SPEC-0013. La v2 **nace como regla experimental** solo si se cumplen las dos:
- (a) al menos 100 alertas en los 35 meses;
- (b) pregunta en pie en al menos 40 de 50 (80 %), con el extremo inferior del IC95 en al menos el 60 %.

Si nace: pasa a `reglas/fraccionamiento-corte-de-mes.toml` y `.sql` sin cambios de lógica, con sus pruebas en `crates/infra/tests/reglas.rs`. Las pruebas cubren un caso que alerta, los que no (lo que ve la v2, diciembre-enero, más de 30 días, temas distintos o sin objeto) y su caso en `con_empates`. La ficha cita esta medida. Si no nace: el negativo se documenta aquí, la candidata queda en `docs/candidatas/` y no se prueba una v3 con esta muestra. `scripts/corte_mes.py abrir` aplica esta regla tal cual.

## Criterios de aceptación
- [x] CA-1. `corte_mes.py alertas` cuenta las alertas de la v2, y su reconstrucción por celdas da la misma cifra.
- [x] CA-2. El sello se sube a main en un commit anterior al del resultado.
- [x] CA-3. 50 alertas revisadas a ciegas, con su IC95.
- [x] CA-4. Veredicto según la regla de arriba, sin cambiarla.
- [x] CA-5. `probar_corte_mes.py` comprueba, sin red y en CI, que la v2 deja fuera el tema sin objeto que la v1 sí ve.

## Evidencia
**CA-1.** 2 923 alertas, y la reconstrucción por celdas de `corte_mes.py` da la misma cifra. Ver «Conteo, antes de sellar».

**CA-2, sello antes de revisar.** El commit `2916fbf` subió esta spec, la v2 y su prueba. El commit `16f509c` subió el [sello](../muestras/fraccionamiento-corte-de-mes-spec0014-corte-v2-1.sello.json) antes de revisar. Recoge la semilla `spec0014-corte-v2-1`, 2 923 alertas, 727 en la población (749 de la mitad de ajuste menos las 22 de SPEC-0013 que siguen en la v2), 50 excluidas, y las huellas de la regla (`4d074155…`), del script (`2de01fde…`, sin cambios desde `8001980`), de la hoja y de la llave. `corte_mes.py abrir` comprobó que la llave coincide con el sello. Resultado sin nombres: [`…spec0014-corte-v2-1.resultado.json`](../muestras/fraccionamiento-corte-de-mes-spec0014-corte-v2-1.resultado.json).

**CA-3, medida.** Revisó un agente, a ciegas, las 50 celdas con el criterio de SPEC-0013.

| | n | Pregunta en pie | IC95 exacto |
|---|---|---|---|
| **Todas** | 50 | **43 (86 %)** | **73–94 %** |

Cajas: 0 dato incorrecto, 7 sin pregunta, 0 explicación inocente, 43 pregunta en pie. De los 7 «sin pregunta»:
- 4 son descripciones sin objeto que esquivan la lista: «medicinas», «solicito medicamentos», «reactivos de inmunología» y «servicio de nutrición» registrado como bien.
- 1 paga combustible de periodos ya consumidos con otra fórmula («correspondiente al periodo de 02-01 al 30-01»).
- 1 son bienes distintos bajo una fórmula de trámite («requerimiento emitido por la gerencia…»).
- 1 son dos proyectos con códigos distintos.

Antes de abrir la llave, en un caso se releyó la descripción completa: la hoja la muestra hasta 240 caracteres, y la primera lectura estaba cortada. Ese caso pasó de caja 4 a 2.

**CA-4, veredicto según la regla fijada: nace como experimental.** (a) 2 923 alertas ≥ 100; (b) 43 de 50 ≥ 40, con el extremo inferior del IC95 en 73 % ≥ 60 %.

**Implementación.** La v2 pasó a [`reglas/fraccionamiento-corte-de-mes.toml`](../../reglas/fraccionamiento-corte-de-mes.toml) y `.sql`. Lo que detecta no cambió. Se hicieron dos arreglos de determinismo (DT-013): la suma que elige la ventana va en decimal, y los nombres de entidad y proveedor se toman con `min()` en vez de `any_value()`. Con los datos de CONOSCE da las mismas 2 923 alertas, con los mismos `id`, que la candidata medida. La ficha cita la medida en `limites`. Pruebas en `crates/infra/tests/reglas.rs`:
- `fraccionamiento_corte_de_mes`: alertan el cemento y el alquiler de camioneta partidos entre marzo y abril. No alertan un tema sin objeto, un mantenimiento, un pago de lo ya servido, lo que ve `fraccionamiento`, diciembre-enero, más de 30 días ni temas distintos.
- Su caso en `con_empates`: montos sensibles al orden y un proveedor con dos nombres.
- `todas_las_reglas_corren_sobre_datos_vacios`, que ahora cuenta 10 reglas.
`comparar_binario.py` la incluye, y `probar_binario.py` comprueba en CI que el binario y `medir.py` dan la misma alerta.

**Lo que esta medida no dice.** Revisó un agente, no una persona. Pasa por tres casos: con 39 de 50 no habría nacido. Muchas cajas 4 son compras que se repiten cada mes (combustible, alimentos): la regla 9 del criterio las cuenta como la misma necesidad anual, y una persona podría leerlas distinto. No mide si hubo fraccionamiento.
