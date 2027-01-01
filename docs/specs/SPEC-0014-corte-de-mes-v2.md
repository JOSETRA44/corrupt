# SPEC-0014: la compra partida por el cambio de mes, v2 con los filtros de `fraccionamiento-repartido`

Estado: fijada, sin medir · 2027-01-01 · Sigue a [SPEC-0013](SPEC-0013-corte-de-mes.md), que dio un negativo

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
- [ ] CA-1. `corte_mes.py alertas` cuenta las alertas de la v2, y su reconstrucción por celdas da la misma cifra.
- [ ] CA-2. El sello se sube a main en un commit anterior al del resultado.
- [ ] CA-3. 50 alertas revisadas a ciegas, con su IC95.
- [ ] CA-4. Veredicto según la regla de arriba, sin cambiarla.
- [ ] CA-5. `probar_corte_mes.py` comprueba, sin red y en CI, que la v2 deja fuera el tema sin objeto que la v1 sí ve.

## Evidencia
Pendiente.
