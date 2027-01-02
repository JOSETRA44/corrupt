# SPEC-0029: comprobar las reglas contra lo que encontró la Contraloría

Estado: **ejecutada; la familia no pasa el contraste** · 2027-01-02 · Cumple [DEC-0007](../decisiones.md)

## Por qué
Hasta ahora un agente juzgaba si una alerta «se sostenía». La Contraloría publica informes de control con el hecho ya revisado: es un contraste que no depende de nosotros.

## Fuente
[Buscador de Informes de Control](https://appbp.contraloria.gob.pe/BuscadorCGR/Informes/Avanzado.html), público y sin captcha. Se consulta por POST a `BusquedaInformesCGR.ashx`. **Las respuestas traen nombres de funcionarios (`Funcionarios`, `Text`): no se guardan.** Aquí solo entran número, entidad, título, fecha y enlace.

## Lista
72 informes publicados de 2024 a 2026 contienen «fraccionamiento». En [`casos/contraloria.json`](../../casos/contraloria.json) están los que cumplen todo, según el título:
- es fraccionamiento de compras (no de deudas, vacaciones o sangre) y nombra un objeto concreto;
- los hechos son de 2024 en adelante, o el título no da fecha y se publicó desde 2025;
- la entidad tiene órdenes en la base;
- no es un caso ya usado (Monsefú).

La entidad y el patrón de cada objeto se escribieron leyendo solo los títulos, sin mirar alertas.

## Cómo se cuenta
- **Visible**: la entidad tiene en un año 2 o más órdenes de ese objeto que suman más de 8 UIT.
- **Detectado**: alguna regla de la familia alerta en esa entidad sobre ese objeto.
- **Control**: otras entidades que compraron lo mismo por un monto parecido. Si alertan igual, la regla ve tamaño, no fraccionamiento. Una entidad de control puede tener un fraccionamiento que nadie auditó, así que el control exagera el ruido.

**Criterio, fijado antes de ejecutar.** La familia sirve si detecta la mitad o más de los visibles, y al menos 1,5 veces la tasa de control. Se publica el resultado salga como salga.

## Evidencia (2027-01-02)
**Ejecución.**
- **Protocolo:** el fijado en `b006816`, sin cambios en la lista, la consulta ni el criterio. Llegó a main como `d9ffb4a`.
- **Datos:** la base de órdenes de CONOSCE de 2024-01 a 2026-11 (10,9 millones de órdenes).
- **Alertas:** las del binario real de Linux del CI `53274128746` (SHA-256 `e7a6cab0…`), con `corrup analizar`. Son `fraccionamiento` 23 104, `-repartido` 12 517, `-corte-de-mes` 2 853, `-repartido-corte-de-mes` 5 224, `-persona` 324 y `-anual` 7 421.
- **Quién cuenta qué:** `scripts/contraloria.py`, del laboratorio Python, solo manda las consultas; las resuelve el producto (`corrup sql`).
- **Resultado** por informe, con su número y el patrón del objeto, sin nombres: [`contraloria-spec0029.resultado.txt`](../muestras/contraloria-spec0029.resultado.txt).

| | Informes |
|---|---|
| En la lista | 30 |
| Visibles en los datos | 22 |
| **Detectados por la familia** | **6 (27 %, IC95 11–50 %)** |
| Tasa media de alerta en las entidades de control | 19 % |

**Veredicto según el criterio fijado: la familia no pasa.**
- Detecta 6 de 22, menos de la mitad.
- Frente al control, 27 % / 19 % = 1,44 veces, menos de 1,5.

**Lo que dice.**
- **Tres de los 6 detectados son de objetos muy comunes:** combustible, alimentos y camionetas. Ahí también alertan muchas entidades de control (315 de 416, 215 de 463 y 163 de 353). En esos rubros la familia ve sobre todo tamaño.
- **Los 16 que se escapan** son en gran parte servicios (mantenimiento, seguridad, impresiones, capacitación) y proyectos nombrados (IOARR, liquidaciones). Son justo los temas que las reglas dejan fuera a propósito, por ser servicios que no son sobre bienes o temas sin objeto, o que agrupan distinto que la Contraloría.
- **No anula la precisión medida en las muestras.** Una alerta con la pregunta en pie puede no estar en ningún informe, y un informe puede mirar años o montos que la regla no ve. Pero **no hay contraste independiente que confirme la sensibilidad de la familia**, y la que se estimó (~53 % para `fraccionamiento`, ~70 % para la familia, SPEC-0022) no se ve aquí.

**Lo que esta medida no dice.**
- Son 22 casos: el intervalo es ancho.
- La lista y el objeto de cada informe se escribieron leyendo solo el título. Un patrón mal escrito cuenta como escape.
- Entre las 22 visibles, los años de los hechos no siempre coinciden con los de los datos (2024-01 a 2026-11).
