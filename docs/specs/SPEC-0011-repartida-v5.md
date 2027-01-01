# SPEC-0011: `fraccionamiento-repartido` v5: temas sin objeto más estrictos y de 2 a 6 proveedores

Estado: **medida; la v5 reemplaza a la v3, por un caso de margen** · 2027-01-01 · Sigue a [SPEC-0010](SPEC-0010-repartida-mas-proveedores.md), que fue negativa

## Problema
SPEC-0010 mostró que las celdas de 4 a 6 proveedores sostienen la pregunta en solo 36 de 50. 11 de los 14 fallos eran temas sin objeto que la lista `sin_objeto` no reconocía («reactivos», «productos químicos», «medicamentos, drogas e insumos», «incentivos», «dispositivos» con «solicitado» detrás). SPEC-0009 dejó otro fallo a la vista: la lista de vehículos confundía «extrac**tor**a», «barrera vehicular», «cisterna» de agua y «maquinaria de uso educativo».

## Diseño (sobre casos ya revisados; no mide)
Con las muestras de SPEC-0006, SPEC-0009 y SPEC-0010 como conjunto de diseño:
- `sin_objeto` añade REACTIVO(S), QUIMICO(S), DROGA(S), INCENTIVO(S), SOLICITADO(S), ANUAL, AGRICOLA(S) y los códigos pegados a «USUARIO» («casusuario», «clusuario»).
- `vehiculos` pasa a usar límites de palabra y quita lo que confundía. Ya no basta «vehicular» suelto: hace falta «flota» o «unidad vehicular». «Cisterna» sola deja de contar (el camión cisterna sigue entrando por «camión»). «Maquinaria» pasa a «maquinaria pesada», y «tractor» exige empezar la palabra.
- `max_proveedores` sube de 3 a 6.

### La candidata v5
Se diseñó en `docs/candidatas/fraccionamiento-repartido-v5/` y, al pasar la regla de decisión, reemplazó a la v3 en [`reglas/fraccionamiento-repartido.toml`](../../reglas/fraccionamiento-repartido.toml).

| | Alertas |
|---|---|
| v3 | 8 040 |
| v5 | **12 836** |
| De la v3 que salen por los temas más estrictos | 157 |
| De la v3 que salen por la lista de vehículos | 40 |
| Nuevas de 4 a 6 proveedores (en la mitad de ajuste) | 4 981 (2 486) |

Las 197 que salen de 2 o 3 proveedores son un subconjunto de lo ya medido, y en el diseño casi todas eran «sin pregunta». Las medidas de SPEC-0006, SPEC-0008 y SPEC-0009 se siguen citando para ese tramo, como aproximación, y se dice así.

## Protocolo, fijado antes de sellar
- **Universo de medida.** Las alertas de la v5 con 4 a 6 proveedores en la mitad de ajuste, **sin las 50 celdas ya vistas en SPEC-0010**.
- **Muestra.** Semilla **`spec0011-v5-1`**, 50 alertas. Sin control.
- **Hoja ciega, cajas y criterio:** los de SPEC-0010.

## Regla de decisión, fijada antes de sellar
La v5 reemplaza a la v3 solo si se cumplen las dos:
- (a) al menos 100 alertas de 4 a 6 proveedores;
- (b) pregunta en pie en al menos 40 de 50, con el extremo inferior del IC95 en al menos el 60 %.

Si no pasan, queda la v3 y el negativo se documenta aquí.

## Criterios de aceptación
- [x] CA-1. Conteo de la v5, como en la tabla.
- [x] CA-2. Sello en main antes de revisar.
- [x] CA-3. 50 alertas revisadas a ciegas, con su IC95.
- [x] CA-4. Veredicto según la regla de arriba.

## Evidencia
**CA-2, sello antes de revisar.** El commit `66b119a` subió spec y candidata, y el `771dc61` el [sello](../muestras/fraccionamiento-repartido-spec0011-v5-1.sello.json): semilla `spec0011-v5-1`, 2 444 alertas elegibles (sin las 50 de SPEC-0010), regla `bc098327…`, script `337e737f…`. Resultado sin nombres: [`…v5-1.resultado.json`](../muestras/fraccionamiento-repartido-spec0011-v5-1.resultado.json).

**CA-3, medida.**

| | n | Pregunta en pie | IC95 exacto | Sin pregunta |
|---|---|---|---|---|
| Alertas de 4 a 6 proveedores de la v5 | 50 | **41 (82 %)** | 69–91 % | 9 |
| Lo mismo con la v4 (SPEC-0010), como referencia | 50 | 36 (72 %) | 57–84 % | 14 |

**CA-4, veredicto según la regla fijada: la v5 reemplaza a la v3.** (a) 4 981 ≥ 100; (b) 41 de 50 ≥ 40, con el extremo inferior del IC95 en 69 % ≥ 60 %.

**El margen es de un caso.** Con 39 de 50 no habría pasado. Hubo dos decisiones del criterio que pudieron ir hacia cualquier lado:
- medicamentos citando el mismo oficio, contados como la misma necesidad por el requerimiento citado;
- bienes distintos del mismo POI, contados como el mismo proyecto.

Si las dos se leyeran al revés, quedaría 39 de 50 y no pasaría. Los intervalos de la v4 y la v5 se solapan: la mejora sobre la v4 no está demostrada con estas dos muestras. Lo que sí pasó es la regla fijada.

**Lo que sigue fallando.** Son temas sin objeto que ni la lista nueva reconoce, porque el tema toma palabras de trámite o de lugar:
- «bienes para la ejecución de la obra», «bienes en cumplimiento del plan de trabajo», «bienes diversos»;
- «seguridad y protección»;
- «material médico» con códigos;
- pedidos que solo citan trámites («CARQ», «pedido de compra del servicio de obstetricia»);
- bienes distintos de una misma subgerencia.

**Alertas.** 12 836 en 2024-01 a 2026-11. Salen 197 de la v3: 157 por temas sin objeto y 40 de mantenimiento por la lista de vehículos. Se suman 4 981 de 4 a 6 proveedores. Las precisiones de 2 o 3 proveedores (SPEC-0006, SPEC-0008, SPEC-0009) se midieron con la lista anterior. Para el subconjunto que queda son una aproximación; lo que salió era, en el diseño, casi siempre «sin pregunta».

**Implementación.** La regla sube a la versión 5, y la ficha suma la medida.
- En `fraccionamiento_repartido`, el caso de «demasiados proveedores» pasa de 4 a 7, y «reactivos» no alerta.
- En `fraccionamiento_repartido_en_servicios`, la campana extractora no cuenta como vehículo.

**Lo que no dice.** Revisó un agente y sin control. Con un margen de un caso, la repetición humana ([SPEC-0007](SPEC-0007-repeticion-humana.md)) es lo que más valor tendría para este tramo.
