# SPEC-0010: `fraccionamiento-repartido` v4, de 4 a 6 proveedores

Estado: **cerrada con resultado negativo** (la v4 no pasó; la v5 de [SPEC-0011](SPEC-0011-repartida-v5.md), con temas más estrictos, sí) · 2027-01-01 · Sigue a [SPEC-0009](SPEC-0009-repartida-mantenimiento.md)

## Problema
La regla solo mira celdas de 2 o 3 proveedores porque en el conjunto de diseño de SPEC-0006 no hubo más. Con 4 a 6 proveedores hay otras 5 135 celdas que cumplen todo lo demás: la regla crecería un 64 %. Nadie ha mirado ninguna. Con más proveedores es más probable que el tema junte cosas distintas, así que la precisión puede caer. Solo una medida lo dice.

## La candidata: `fraccionamiento-repartido` v4
Archivos en [`docs/candidatas/fraccionamiento-repartido-v4/`](../candidatas/fraccionamiento-repartido-v4/fraccionamiento-repartido.toml). El único cambio es `max_proveedores`, que pasa de 3 a 6. No se diseñó nada más ni se miró ninguna celda nueva. Las 8 040 alertas de la v3 salen con los mismos `id`.

## Protocolo, fijado antes de sellar
- **Universo de medida.** Las alertas nuevas (4 a 6 proveedores) de la v4 en la mitad de ajuste de `corrup-vinculos`: 2 564. Ninguna se ha mirado; todas las muestras anteriores eran de 2 o 3 proveedores.
- **Muestra.** Semilla **`spec0010-proveedores-1`**, 50 alertas, de bienes y servicios en la proporción en que salgan. Sin control.
- **Hoja ciega, cajas y criterio:** los de SPEC-0008 y SPEC-0009. Para la regla 8, las órdenes de la misma necesidad deben venir de al menos dos proveedores de la celda.

## Regla de decisión, fijada antes de sellar
La v4 reemplaza a la v3 solo si se cumplen las dos:
- (a) al menos 100 alertas nuevas;
- (b) pregunta en pie en al menos 40 de 50, con el extremo inferior del IC95 en al menos el 60 %.

Si no pasan, queda la v3 (hasta 3 proveedores) y el negativo se documenta aquí.

## Criterios de aceptación
- [x] CA-1. `repartida.py alertas` cuenta la v4: 13 175 alertas. Son las 8 040 de la v3 sin cambios y 5 135 nuevas, de ellas 4 209 de bienes y 2 564 en la mitad de ajuste.
- [x] CA-2. Sello en main antes de revisar.
- [x] CA-3. 50 alertas revisadas a ciegas, con su IC95.
- [x] CA-4. Veredicto según la regla de arriba.

## Evidencia
**CA-2, sello antes de revisar.** El commit `958007a` subió spec y candidata, y el `0cf309a` el [sello](../muestras/fraccionamiento-repartido-spec0010-proveedores-1.sello.json): semilla `spec0010-proveedores-1`, 2 564 alertas elegibles, regla `fee0ecbd…`, script `337e737f…` (el de `958007a`). Resultado sin nombres: [`…proveedores-1.resultado.json`](../muestras/fraccionamiento-repartido-spec0010-proveedores-1.resultado.json).

**CA-3, medida.**

| | n | Pregunta en pie | IC95 exacto | Sin pregunta |
|---|---|---|---|---|
| Alertas nuevas de 4 a 6 proveedores | 50 | **36 (72 %)** | 57–84 % | 14 |

**CA-4, veredicto según la regla fijada: no pasa.** (a) se cumple (5 135 ≥ 100); (b) falla: 36 de 50 < 40, y el extremo inferior del IC95 queda en 57 %, bajo el 60 %. **La v4 no reemplaza a la v3**: la regla sigue en 2 o 3 proveedores. La candidata queda en `docs/candidatas/fraccionamiento-repartido-v4/` como registro.

**Por qué falla.** 11 de los 14 «sin pregunta» son temas sin objeto que la lista `sin_objeto` no reconoce:
- «productos químicos», «reactivos», «reactivos e insumos de laboratorio»;
- «dispositivos médicos» con otra palabra detrás, «material médico» de urología;
- «medicamentos, drogas e insumos», «insumos» solicitados por farmacia;
- «incentivos», «equipos diversos», «materiales varios»;
- una descripción que solo nombra centros de salud.

Los otros 3 son bienes o medicamentos distintos bajo un mismo tema. Con más proveedores, estos temas genéricos pesan más: juntan compras de varios proveedores que no son la misma necesidad. En cambio, aguantan bien los bienes concretos (combustible, ferretería, tóner, guantes, concreto), los alquileres y los proyectos citados.

**Qué queda abierto, sin adoptar.** Con una lista `sin_objeto` más estricta (sobre todo para salud y laboratorio), el tramo de 4 a 6 proveedores podría pasar. Sería otra candidata, con su propia muestra y semilla nueva. Esta muestra solo sirve para diseñarla.
