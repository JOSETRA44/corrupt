# SPEC-0023: un solo ofertante, comparado con sus pares

Estado: **hecha; nace `unico-repetido`, `postor-unico` v3 no pasa** · 2027-01-01 · Origen: [SPEC-0001](SPEC-0001-ofertas-reales.md)

## Problema
Con las ofertas reales, en 37 302 de 125 736 procesos competitivos adjudicados ofertó una sola empresa. Avisar de todos no ayuda a nadie: en salud animal es lo normal y en materiales de construcción casi no ocurre (2,4 %).

## Dos reglas
- **`postor-unico` v3.** En todos los ítems adjudicados ofertó una sola empresa, y eso pasó en menos del 15 % de al menos 30 procesos de otras entidades con el mismo método, categoría y rubro (familia UNSPSC). 1 128 alertas en 616 entidades.
- **`unico-repetido`, nueva.** La misma empresa ganó como única ofertante 3 procesos o más del mismo rubro en la misma entidad, con al menos 90 días entre el primero y el último, y son al menos la mitad de los que la entidad adjudicó en ese rubro. 230 alertas en 188 entidades.

**Cómo se diseñaron.** Con 30 procesos y 25 grupos al azar de un primer borrador. De ahí salieron el 15 % (era 20 %), los 90 días (varios tramos de un camino convocados a la vez son una sola decisión) y la mitad de los procesos (3 de 101 no es una costumbre).

## Protocolo, fijado antes de sellar
- **Muestras:** 50 alertas al azar de cada regla. La de `postor-unico` excluye los 30 procesos del diseño; la de `unico-repetido`, las 21 entidades del diseño.
- **Qué se juzga,** solo con las descripciones públicas: ¿queda en pie la pregunta?
  - `postor-unico`: sí, si lo comprado es propio de ese rubro, de modo que la comparación vale, y la descripción no explica por sí sola que haya un único oferente (marca, repuesto, exclusividad, equipo muy especializado).
  - `unico-repetido`: sí, si los procesos compran lo mismo o algo del mismo mercado y la descripción no explica por sí sola el único oferente.
- **Regla de decisión:** nace si hay 40 de 50 o más en pie y el IC95 inferior es de 60 % o más, **contando en contra los dudosos**. Si no, no entra.
- **No mide** si hubo direccionamiento, ni lo que las reglas dejan de ver.
- Si `postor-unico` v3 no pasa, la v2 se queda como está.

## Resultado
Los sellos se subieron en `2c48f25`, antes de revisar. Revisó un agente.

| Regla | En pie | Con los dudosos en contra | Decisión |
|---|---|---|---|
| `unico-repetido` v1 | 45 de 50 (IC95 78–97 %) | 41 de 50 (69–91 %) | **Nace**, experimental |
| `postor-unico` v3 | 42 de 50 (71–93 %) | 37 de 50 (60–85 %) | **No entra**: pedía 40 |

Cajas por caso: [`unico-repetido`](../muestras/unico-repetido-spec0023-repetido-1.resultado.json) y [`postor-unico`](../muestras/postor-unico-spec0023-unico-1.resultado.json). La lógica de `unico-repetido` pasó a `reglas/` sin cambios.

**`unico-repetido`.** Los 5 sin pregunta son compras que solo atiende quien tiene el producto: un surfactante pulmonar, parches de buprenorfina, reactivos con equipo en cesión de uso, el mantenimiento de un sistema académico propio y el pintado de aviones Hércules. Los 4 dudosos: cloro para agua (dos casos), médicos de varias especialidades y una leche especial. Abundan los programas de vaso de leche.

**`postor-unico` v3.** De los 8 sin pregunta, en 4 el código UNSPSC no describe lo comprado (el mantenimiento de un centro de cómputo figura como construcción), así que se compara con lo que no es. Los otros 4 son compras muy especializadas, como calibrar radares. Una v4 tendría que comparar por el texto del objeto y no solo por el código, con otra muestra sellada. La v2 sigue, con el número del OECE y su límite conocido.

**Lo que esta medida no dice.** Revisó el mismo agente que diseñó las reglas, solo con descripciones y viendo los nombres de las entidades. No sabe si un producto tiene un solo vendedor autorizado. No mide direccionamiento. Falta que una persona repita 20 casos.
