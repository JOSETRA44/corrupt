# SPEC-0024: comparar por el texto, y pagar tarde un bien

Estado: candidatas selladas, **sin revisar** · 2027-01-01 · Origen: las dos que no pasaron en [SPEC-0023](SPEC-0023-unico-ofertante.md) y [SPEC-0020](SPEC-0020-partida-en-el-anio.md)

## `postor-unico` v4: comparar por lo que dice la descripción
La v3 comparaba por el código UNSPSC, que a veces no describe lo comprado. La v4 compara por método, categoría y tema: las dos primeras palabras con contenido de la descripción. Lo muy especializado queda fuera solo, porque no junta 30 procesos parecidos. Lo demás no cambia: a lo sumo 15 % de un solo ofertante entre los pares. 474 alertas en 327 entidades.

- **Muestra:** 50 al azar, sin las 30 del diseño de la v3, las 50 de su muestra ni las 45 con que se afinó la lista de palabras.
- **Criterio y decisión:** los de SPEC-0023, sin cambios. Entra con 40 de 50 o más en pie y el IC95 inferior en 60 % o más, contando en contra los dudosos.

## `fraccionamiento-anual` v4: pagar tarde un bien no quita la pregunta
**Decisión de criterio**, delegada por el dueño y tomada antes de ver la muestra nueva. La regla 7 decía que el pago de un periodo ya ejecutado no es una compra nueva. Desde aquí:
- **Bienes:** el combustible de enero pagado en febrero sí cuenta. La necesidad se repetía y se pudo convocar; la fecha del pago no lo cambia. Es lo que la Contraloría cuestionó en Monsefú.
- **Servicios:** sigue igual. Un alquiler del mes pasado suele ser solo el pago.
- **Nunca cuenta**, tampoco en bienes, lo que cita un contrato, una orden o un reconocimiento de deuda previos, ni una entrega numerada.

Esto favorece a la candidata: con el criterio anterior, la v3 no pasó (28 de 50). Por eso se mide solo con alertas no vistas, y el resultado viejo no se toca. El criterio nuevo solo vale para esta regla.

La v4 cambia tres cosas más: descarta las entregas numeradas, añade FERRETERÍA y NUTRICIÓN DIETÉTICA a los temas sin objeto, y deja de tomar por meses lugares como «Dos de Mayo». Da 7 319 alertas: 83 compras nuevas y 184 de la v2 que salen.

**Protocolo.** Reemplaza a la v2 si se cumplen las dos:
1. **Lo que añade:** las 50 compras nuevas que no se vieron en la muestra de la v3, todas, sin Monsefú. 40 o más en pie, contando en contra los dudosos.
2. **Lo que quita:** 50 al azar de las 184. A lo sumo 20 en pie, el mismo 40 % que pidió [SPEC-0021](SPEC-0021-sin-objeto-unificada.md), contando como en pie los dudosos.
