# SPEC-0029: comprobar las reglas contra lo que encontró la Contraloría

Estado: **lista y criterio fijados, sin ejecutar** · 2027-01-02 · Cumple [DEC-0007](../decisiones.md)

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
