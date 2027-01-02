# SPEC-0034: `ganadores-se-turnan` v2, sobre lo mismo y con poca competencia

Estado: **medida; nace como experimental** (49 de 50) · 2027-01-02 · Sigue a [SPEC-0033](SPEC-0033-ganadores-que-se-turnan.md)

## Problema
La v1 dio 252 alertas y 33 de 50 en pie (IC95 51–79 %). Las que fallaron fueron de dos clases:
- **especialización** (8): cada empresa gana siempre un producto distinto;
- **competencia amplia** (9): el revisor contó como explicación una mediana de cinco postores o más. El criterio no lo decía; la v2 lo fija en la regla.

## Diseño (sobre la muestra de SPEC-0033; no mide)
La v2 está en [`docs/candidatas/ganadores-se-turnan-v2/`](../candidatas/ganadores-se-turnan-v2/). Es la v1 con dos condiciones más:
- **Misma clase de ítem.** Las dos empresas ganan, al menos una vez cada una, un concurso de la misma clase. La clase es la primera palabra de la descripción del ítem, sin «adquisición de», «suministro de», «servicio de» y afines.
- **Poca competencia.** La mediana de postores en sus concursos juntas es de **4 o menos**.

Lo demás no cambia: 5 concursos juntas o más, 2 victorias o más de cada una, y una de las dos gana el 90 % o más.

## Protocolo, fijado antes de contar
- **Universo.** Las alertas de la v2, **sin las 50 de la muestra de SPEC-0033** (`--excluir` con su llave).
- **Muestra.** Semilla **`spec0034-turnos-v2-1`**. Son 50 alertas ordenadas por `md5(semilla || '|' || clave)`; si hay menos, entran todas.
- **Hoja, cajas y criterio.** Los de SPEC-0033, con un cambio: **el número de postores ya no es explicación inocente**, porque la regla ya exige poca competencia. La caja 3 queda para una razón que la hoja muestre de verdad.
- **Medida.** Pregunta en pie (caja 4) sobre n, con su IC95 exacto.

## Regla de decisión, fijada antes de contar
La de SPEC-0006: **nace como experimental** solo si hay (a) al menos 100 alertas y (b) pregunta en pie en al menos el 80 % de la muestra, con el extremo inferior del IC95 en al menos el 60 %. Si nace:
- entra en `reglas/`, con la tabla `buena_pro` cargada por `corrup sync` desde CONOSCE;
- lleva sus pruebas en `crates/infra/tests/reglas.rs`;
- se confirma con el binario real de Linux, alerta por alerta.

Si no nace, el negativo se documenta aquí y no se retoca la regla con esta muestra.

## Criterios de aceptación
- [x] CA-1. Conteo de la v2, antes de sellar.
- [x] CA-2. El sello se sube a main antes de revisar.
- [x] CA-3. La muestra se revisa a ciegas, con su IC95.
- [x] CA-4. Veredicto, y si nace, regla en el producto confirmada con el binario real.

## Evidencia
**Protocolo antes de contar.** El commit `d759b54` subió esta spec, la v2 y `--excluir`. El `ba6b7d2` subió el [sello](../muestras/ganadores-se-turnan-spec0034-turnos-v2-1.sello.json) antes de revisar. Resultado sin nombres: [`…spec0034-turnos-v2-1.resultado.json`](../muestras/ganadores-se-turnan-spec0034-turnos-v2-1.resultado.json).

**CA-1, conteo.** **137 alertas** en 106 entidades. Quitando las 50 de la muestra de SPEC-0033, quedaban 112 sin ver; entraron 50.

**CA-3, revisión ciega.** Revisó un agente las 50. Solo vio la hoja, esta sección y las cajas de SPEC-0033.

| | n | Pregunta en pie | IC95 exacto |
|---|---|---|---|
| **Todas** | 50 | **49 (98 %)** | **89–100 %** |

Cajas: 0 dato incorrecto, 1 sin pregunta (frutas frente a verduras: especialización), 0 explicación inocente, 49 en pie.
- **Qué se ve:** casi la mitad es combustible. El resto son víveres, cemento y concreto, ladrillos, material médico, uniformes, seguros, hemodiálisis y tractores.
- **Cómo se reparten:** alternando o por año, o partiendo el mismo bien en lotes del mismo día.

**CA-4, veredicto según la regla fijada: nace como experimental.** (a) 137 ≥ 100; (b) 49 de 50 ≥ 40, con el extremo inferior del IC95 en 89 % ≥ 60 %.

**Implementación.**
- **Fuente:** `corrup sync` carga la buena pro por ítem de CONOSCE (`ADJUDICACIONES`) en la tabla `buena_pro`, fuente `buenapro`. La regla pasó a `reglas/` sin cambios de lógica.
- **Pruebas:** `ganadores_se_turnan`, en `crates/infra/tests/reglas.rs`, alerta a dos empresas que se turnan el diésel. No alerta cuando se especializan, ni con seis postores, ni si otra gana a menudo, ni con cuatro concursos juntas. También hay datos con empates para DT-012.
- **CI:** el primer CI (`fc9b21c`) falló dos veces: faltaban esos datos con empates y el CI de Linux aún esperaba 14 reglas. Los arregló `a880ea6`, con CI en verde (ejecución `53265740584`).

**Confirmación con el binario real.** El binario de Linux de ese CI (SHA-256 `aa53470e…`) usó una base con las 183 899 filas de buena pro y las 591 149 ofertas de CONOSCE.
- `corrup analizar` dio **137 alertas**, las mismas que `medir.py`, una por una: mismo `id`, sujeto, detalle y fecha. Ninguna está solo en uno de los dos.
- Tardó 19 s.

**Lo que esta medida no dice.**
- **Es muy alta y la revisó un agente.** La v2 quitó al revisor la salida del número de postores, y es un buen caso para que una persona repita la revisión.
- **No ve los precios.** Pregunta si compiten, no prueba que se repartan: dos proveedores reales de una zona pueden alternarse compitiendo.
