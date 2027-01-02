# SPEC-0020: la misma compra partida a lo largo del año

Estado: **hecha; la v2 nace como experimental; la v3 no pasa** · 2027-01-01 · Origen: [SPEC-0018](SPEC-0018-casos-conocidos.md), casos de Monsefú y Arequipa

## Problema
Todas las reglas de fraccionamiento miran un mes o 30 días. Dos casos documentados partieron la compra en 40 días y en nueve meses, y ninguna regla los vio. La ley habla de la necesidad anual.

## La candidata: `fraccionamiento-anual` v1
Está en [`docs/candidatas/fraccionamiento-anual/`](../candidatas/fraccionamiento-anual/).
- **La celda** es entidad × proveedor × objeto × tema × año, con 3 órdenes o más que juntas superan el tope.
- **No repite lo que ya se ve:** si un mes o un tramo de 30 días supera el tope por sí solo, la alerta es de otra regla.
- **Mismos tema, tope, descartes y filtros** que `fraccionamiento-corte-de-mes` v2, y además incluye a personas con negocio.
- **Solo cuentan las órdenes de al menos el 10 % del tope.** Una compra grande con varias muy pequeñas no es una compra partida.

**Cómo se diseñó.** Con 30 alertas al azar de un primer borrador y los dos casos. De ahí salieron el 10 % y añadir «compromiso mensual» a los temas sin objeto. Monsefú alerta. Arequipa **no**: es una asesoría de una persona, y en los datos no se distingue de un pago de locación. Acertar o fallar los dos casos no mide nada.

**Conteo antes de sellar:** 7 904 alertas distintas, por S/ 543 millones.

## Protocolo, fijado antes de sellar
- **Universo:** todas las alertas, menos las de las 29 entidades del diseño y las dos de los casos (el sello guarda la condición con huellas).
- **Muestra:** semilla `spec0020-anual-1`, 50 alertas, con `scripts/muestra_regla.py`. El sello se sube antes de revisar.
- **Criterio:** las cuatro cajas y las reglas 1 a 9 de [SPEC-0005](SPEC-0005-vinculos.md) y [SPEC-0013](SPEC-0013-corte-de-mes.md), con un solo proveedor. La 8 se aplica así: las órdenes de la misma necesidad que sean compras nuevas deben ser 3 o más y superar juntas el tope.
- **Medida:** pregunta en pie (caja 4) sobre 50, con su IC95 exacto.

## Regla de decisión, fijada antes de sellar
Nace como regla experimental solo si hay al menos 100 alertas y la pregunta queda en pie en 40 de 50 o más, con el extremo inferior del IC95 en al menos el 60 %. Si no, el negativo se documenta aquí y la candidata se queda en `docs/candidatas/`.

## Resultado de la v1
El [sello](../muestras/fraccionamiento-anual-spec0020-anual-1.sello.json) se subió en `d4429d8`, antes de revisar. Revisó un agente: pregunta en pie en **40 de 50 (IC95 66–90 %)**. [Cajas por caso](../muestras/fraccionamiento-anual-spec0020-anual-1.resultado.json).

Cumple la regla por el mínimo, y tres de los 40 son discutibles (placas de osteosíntesis de distinto tipo, víveres por entregas y víveres pagados por meses). **No nace**: una regla que depende de tres juicios del revisor no es sólida. Es más estricto que lo fijado, nunca menos.

Los 10 sin pregunta tienen causas claras:
- 7 tienen como tema una oficina, una frase de trámite o un nombre de clase: «gerencia gestión», «departamento farmacia», «informe técnico», «objetivos», «hospitalario», «delegada», «artículos de ferretería».
- 3 pagan meses ya servidos: el alquiler de enero a marzo, pagado el 25 de marzo.

## La candidata v2
Está en [`docs/candidatas/fraccionamiento-anual-v2/`](../candidatas/fraccionamiento-anual-v2/). Cambia dos cosas:
- **Temas sin objeto:** la lista unida de [SPEC-0021](SPEC-0021-sin-objeto-unificada.md), más oficinas y frases de trámite.
- **Lo ya servido:** no cuenta una orden que nombra un mes anterior al de su emisión.

**Conteo antes de sellar:** 7 420 alertas distintas, por S/ 511 millones.

**Protocolo de la v2, fijado antes de sellar.** El mismo criterio, la misma medida y la misma regla de decisión. Semilla `spec0020-anual-2`, 50 alertas, sin ninguna entidad del diseño ni de la primera muestra (77 entidades). Se añade una condición: también debe pasar si **todos los casos dudosos** se cuentan en contra. El [sello](../muestras/fraccionamiento-anual-v2-spec0020-anual-2.sello.json) se sube antes de revisar.

## Resultado de la v2: nace
El sello se subió en `75f4e45`, antes de revisar. Pregunta en pie en **45 de 50 (IC95 78–97 %)**. Con los dos casos dudosos en contra (refrigerios para actos distintos y catéteres de balón de distinto tipo), 43 de 50. Cumple las dos condiciones. [Cajas por caso](../muestras/fraccionamiento-anual-v2-spec0020-anual-2.resultado.json).

Los 5 sin pregunta: 4 son nombres de clase («ferretería» tres veces y «materiales eléctricos») y 1 es el nombre de un proyecto, sin decir qué se compró. «Ferretería» se contó en contra para juzgar igual que en la v1.

La lógica pasó a `reglas/` sin cambios. El peso es 3 y no 4: repetir una compra durante el año tiene más explicaciones normales que partirla en un mes.

**Lo que esta medida no dice.** Revisó las dos muestras el mismo agente que diseñó la regla, y ve los nombres de las entidades. Falta que una persona repita 20 casos (SPEC-0007). No mide si hubo fraccionamiento.

**Lo que costó el filtro de mes.** Quita 212 alertas (7 632 sin él, 7 420 con él) y una es Monsefú, un caso que la Contraloría señaló y que dio origen a esta spec. Se vio después de medir, al repetir el banco de casos. No se corrige aquí: cambiar la regla exige otra muestra sellada. Hipótesis para una v3: aplicar el filtro solo a servicios, porque un alquiler del mes pasado es un pago, pero un bien como el combustible se compra igual aunque la orden nombre el periodo.

## v3: el filtro de mes, solo en servicios
Da 7 504 alertas: 126 que la v2 no daba (84 de ellas, compras que la v2 no veía) y 42 de la v2 que salen porque ahora suman más órdenes. Vuelve a ver Monsefú.

**Protocolo, fijado antes de sellar.** Se miden solo las alertas que la v2 no daba, que es lo que cambia, sin la entidad de Monsefú: 50 al azar, con el mismo criterio que la v2. La v3 reemplaza a la v2 si hay 40 de 50 o más en pie y el IC95 inferior es de 60 % o más, contando en contra los dudosos.

## Resultado de la v3: no pasa
El sello se subió en `2c48f25`, antes de revisar. Pregunta en pie en **28 de 50 (IC95 41–70 %)**, y en 20 con los 8 dudosos en contra. Pedía 40. [Cajas por caso](../muestras/fraccionamiento-anual-v3-spec0020-anual-3.resultado.json). Sigue la v2.

- **Por qué falla.** La regla 7 del criterio, escrita antes que esta spec, cuenta en contra el pago de un periodo ya ejecutado. Eso es justo lo que la v3 deja entrar: carne, víveres y combustible de meses ya consumidos.
- **La tensión que queda.** Con ese criterio, Monsefú tampoco tendría pregunta, y la Contraloría sí la hizo. Puede que la regla 7 sea demasiado estricta con los bienes: pagar tarde no quita que la compra se haya partido. Cambiar el criterio después de ver la muestra sería hacer trampa. Hace falta una spec que lo decida antes, con una muestra nueva y, mejor, con una persona.
- **Un error real de la v2, hallado al revisar.** El filtro toma por meses nombres de lugares: «Dos de Mayo», «Alto Mayo», «urbanización 27 de Junio». En 3 de los 50 casos descartó por eso órdenes válidas. Corregirlo es un cambio pequeño, pero también necesita su medida.
