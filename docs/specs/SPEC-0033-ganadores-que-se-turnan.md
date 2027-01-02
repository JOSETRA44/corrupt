# SPEC-0033: dos empresas que ofertan juntas y se turnan la buena pro

Estado: **medida; la v1 no nace** (33 de 50) · 2027-01-02 · Idea del rumbo abierto («ganadores que se turnan»)

## Problema
La rotación de ofertas es una de las formas de colusión que describe la OCDE. Empresas que se conocen ofertan en los mismos concursos y se turnan para ganar; la que pierde oferta para perder. En el Perú, el reparto concertado de licitaciones está prohibido (DL 1034, art. 11.2.d). Ninguna regla de `corrup` lo mira.

**Por qué ahora y por qué aquí.** CONOSCE publica quién ofertó en cada ítem (`POSTOR`) y quién ganó (`ADJUDICACIONES`), de 2024 a 2026, y los dos ya están cargados en este equipo. No hace falta el OECE, que aquí responde 403.

**Candidatas del rumbo abierto que no se pueden medir aquí**, con el dato que falta:
- ofertas perdedoras casi idénticas: `POSTOR` no trae el precio, y su fecha no trae hora;
- requisitos de una sola marca: hace falta el texto de las bases del SEACE, que CONOSCE no publica;
- bienes y servicios sobre el valor referencial (art. 28.1): la ley lo permite si hay mayor presupuesto, y ningún archivo dice si consta. El revisor no podría separar los casos.

## La candidata: `ganadores-se-turnan` v1
Está en [`docs/candidatas/ganadores-se-turnan/`](../candidatas/ganadores-se-turnan/). Cada **concurso** es una convocatoria e ítem con buena pro (contratado, consentido o adjudicado), por licitación, concurso, adjudicación simplificada, subasta inversa o comparación de precios. Una **pareja** de empresas en una entidad alerta si se cumplen las tres condiciones:
- ofertaron **juntas** en al menos **5** concursos de esa entidad;
- cada una ganó al menos **2** de ellos: se turnan;
- una de las dos ganó al menos el **90 %** de esos concursos: casi nunca gana otra cuando están las dos.

Va una alerta por entidad y pareja. Los umbrales se fijan aquí, antes de contar, y no se ajustan con los datos.

## Protocolo, fijado antes de contar
- **Datos.** CONOSCE `ADJUDICACIONES` y `POSTOR` de 2024 a 2026, los mismos de SPEC-0031, con sus huellas en el sello.
- **Muestra.** Semilla **`spec0033-turnos-1`**. Son 50 alertas ordenadas por `md5(semilla || '|' || clave)`; si hay menos de 50, entran todas. Ninguna muestra anterior tocó esta regla.
- **Hoja ciega.** Por caso, la entidad y los concursos en que ofertaron las dos empresas, que aparecen como A y B. De cada concurso:
  - fecha de la buena pro, tipo y descripción del ítem;
  - cuántos ofertaron;
  - quién ganó: A, B u «otra»;
  - lo adjudicado y el valor referencial.

  Sin nombres de empresas. El sello se sube a main antes de revisar.
- **Cajas y criterio.**
  1. **Dato incorrecto.** A y B son en realidad la misma empresa, o los datos del concurso se contradicen.
  2. **Sin pregunta.** No compiten por lo mismo. Por ejemplo, cada una gana siempre un tipo de bien distinto, o los concursos son de cosas que no tienen que ver entre sí.
  3. **Explicación inocente.** La hoja misma da la razón. Por ejemplo, en cada concurso ofertaron muchas otras empresas y ganó la que tenía el precio más bajo, según el propio registro.
  4. **Pregunta en pie.** Ofertan juntas por cosas de la misma clase, se alternan las victorias y casi nunca gana otra, sin explicación en la hoja. Cabe preguntar si compiten de verdad.
- **Medida.** Pregunta en pie (caja 4) sobre n, con su IC95 exacto (Clopper-Pearson).

## Regla de decisión, fijada antes de contar
La de SPEC-0006. La candidata **nace como experimental** solo si se cumplen las dos:
- (a) al menos **100 alertas**;
- (b) pregunta en pie en al menos el **80 %** de la muestra, con el extremo inferior del IC95 en al menos el **60 %**.

Si no nace, el negativo se documenta aquí. Si nace:
- pasa a `reglas/`, con la tabla `buena_pro` cargada por `corrup sync` desde CONOSCE;
- lleva sus pruebas en `crates/infra/tests/reglas.rs`;
- se confirma con el binario real de Linux, alerta por alerta.

## Criterios de aceptación
- [x] CA-1. Conteo de la candidata, antes de sellar.
- [x] CA-2. El sello se sube a main antes de revisar.
- [x] CA-3. La muestra se revisa a ciegas, con su IC95.
- [x] CA-4. Veredicto según la regla de arriba, y, si nace, la regla en el producto confirmada con el binario real.

## Evidencia
**Protocolo antes de contar.** El commit `aa2517d` subió esta spec, la candidata y el instrumento (`scripts/turnos.py`). El `b7b76ee` subió el [sello](../muestras/ganadores-se-turnan-spec0033-turnos-1.sello.json) antes de revisar, con la semilla, las huellas de la regla, del script y de los archivos de CONOSCE. Resultado sin nombres: [`…spec0033-turnos-1.resultado.json`](../muestras/ganadores-se-turnan-spec0033-turnos-1.resultado.json).

**CA-1, conteo.** **252 alertas** (252 claves distintas) en 177 entidades.

**CA-3, revisión ciega.** Revisó un agente las 50. Solo vio la hoja y el criterio.

| | n | Pregunta en pie | IC95 exacto |
|---|---|---|---|
| **Todas** | 50 | **33 (66 %)** | **51–79 %** |

Cajas: 0 dato incorrecto, 8 sin pregunta, 9 explicación inocente, 33 en pie.
- **Los 8 «sin pregunta» son especialización:** cada empresa gana siempre un producto distinto, como gasolina y diésel, o un principio activo cada una. También hay ítems sin relación entre sí.
- **Las 9 «explicación inocente» son concursos con mucha competencia**, con una mediana de cinco postores o más.

**CA-4, veredicto según la regla fijada: no nace.** (a) 252 ≥ 100 se cumple; (b) no: 33 de 50 < 40, y el extremo inferior del IC95, 51 %, queda bajo el 60 %.

**Límite de esta revisión.** El criterio escrito ponía en la caja 3 los concursos en que «ganó el precio más bajo, según el propio registro». La hoja no trae precios, así que el revisor usó un corte propio: cinco postores o más. Si esos 9 hubieran ido a la caja 4, serían 42 de 50 (IC95 71–93 %) y la regla habría nacido. **El veredicto no cambia:** reinterpretar después de ver el resultado sería ajustar. La lección va a la v2, que debe fijar ese corte en la regla, no en la revisión.

**Lo que dicen los 33 en pie.** Casi todos son dos o tres postores que se alternan el mismo bien: combustible (la mitad), cemento, agregados, víveres y uniformes. Varias veces lo adjudicado iguala el valor referencial. Son preguntas para quien pueda ver los precios ofertados; no son conclusiones.

## Siguiente: v2, con otra muestra
Los dos fallos de la v1 se convierten en condiciones fijadas, diseñadas sobre esta muestra. Por eso la v2 se mide con otra, **sin estas 50 alertas**:
- **Misma clase de bien.** Las dos deben ganar al menos una vez concursos cuyo ítem empieza con la misma palabra: se turnan sobre lo mismo.
- **Poca competencia.** La mediana de postores en sus concursos juntas debe ser de 4 o menos.
