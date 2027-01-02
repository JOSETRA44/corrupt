# SPEC-0025: medir `socios-comunes`, y por qué no hay regla de tandas

Estado: muestra sellada, **sin revisar** · 2027-01-01 · Origen: [SPEC-0001](SPEC-0001-ofertas-reales.md) y el caso Té Verde de [SPEC-0018](SPEC-0018-casos-conocidos.md)

## `socios-comunes` v3: la medida que faltaba
Es la regla de más peso (5) y la única de relaciones, y su precisión no se ha medido. 1 203 alertas, pero de solo 395 parejas de empresas: una pareja llega a 16 procesos. Se mide **por pareja**, con una alerta al azar de cada una, para que las que más repiten no decidan el resultado.

**Antes de sellar** se miró solo el agregado. El identificador de persona es fiable: de los 553 vínculos persona-pareja que sostienen alertas, 5 unen nombres con una palabra común o ninguna.

**Muestra:** 50 parejas al azar, semilla `spec0025-socios-1`.

**La pregunta está en pie** si se cumplen las dos:
1. **El dato es cierto en las fuentes:** las dos empresas ofertaron al mismo ítem de la misma convocatoria; la persona figura en ambas, con nombres que comparten dos palabras o más, y desde antes de la convocatoria. Si no, caja 1.
2. **El registro no muestra que el vínculo sea débil.** Es débil (caja 3) si la persona compartida figura en diez empresas o más, o si en alguna de las dos es solo una accionista entre más de veinte personas.

Que las dos sean del mismo grupo o tengan casi el mismo nombre **no** es una explicación: es justo lo que se pregunta.

**Dudoso**, y cuenta en contra: el único vínculo es una persona que solo es accionista en las dos, y alguna tiene más de cinco personas registradas.

**Decisión:** la regla se queda con 40 de 50 o más en pie y el IC95 inferior en 60 % o más, con los dudosos en contra. Si no, vuelve a candidatas.

En pie no significa que se pusieran de acuerdo. Significa que la pregunta es legítima y se puede verificar.

## Tandas de personas: se exploró y no se hará
Té Verde sugería una regla: muchas personas contratadas a la vez para el mismo trabajo. Se probaron dos formas, mirando grupos al azar.

| Forma | Grupos | Qué hay dentro |
|---|---|---|
| Cinco personas o más, mismo día y monto, sobre el tope juntas | 65 005 en 1 179 entidades | De 40 al azar, casi todo es personal: vigilantes, médicos, asistentes |
| Tres o más en el mes, mismo texto, solo encargos con un producto (estudios, fichas, instalaciones) | 2 414 en 459 entidades | De 30 al azar, la mayoría son inventariadores, encuestadores, mano de obra o estudios de proyectos distintos |

Contratar personal por órdenes de servicio es una práctica de casi todo el Estado. Puede ser un problema laboral o de presupuesto, pero no dice que se evitara un concurso, y una regla así señalaría a miles de trabajadores. Té Verde queda como **caso conocido que no se busca detectar**. Lo que lo hizo observable fue el informe de control, no la forma de las órdenes.
