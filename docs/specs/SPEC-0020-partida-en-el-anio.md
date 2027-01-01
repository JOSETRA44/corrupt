# SPEC-0020: la misma compra partida a lo largo del año

Estado: muestra sellada, **sin revisar** · 2027-01-01 · Origen: [SPEC-0018](SPEC-0018-casos-conocidos.md), casos de Monsefú y Arequipa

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

## Siguiente paso
La muestra está [sellada](../muestras/fraccionamiento-anual-spec0020-anual-1.sello.json) y nadie la ha mirado. No cambies la candidata: rompería el sello. Para verla (salen nombres, no la publiques):

`python -I -X utf8 scripts/muestra_regla.py ver docs/muestras/fraccionamiento-anual-spec0020-anual-1.sello.json`

Revisa las 50 con el criterio de arriba, anota aquí el resultado y aplica la regla de decisión.
