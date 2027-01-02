# SPEC-0035: una empresa que siempre pierde frente a la misma

Estado: **medida; nace como experimental** (49 de 50) · 2027-01-02 · De la familia de «ofertas perdedoras» del rumbo abierto, con los datos que hay

## Problema
La OCDE describe la **oferta de resguardo**: una empresa presenta ofertas para perder, y así da una apariencia de competencia a la que debe ganar. Sin precios no se ve si la perdedora ofreció para perder (ver [SPEC-0033](SPEC-0033-ganadores-que-se-turnan.md)). Pero sí se ve un patrón: una empresa oferta una y otra vez en la misma entidad, casi siempre junto al mismo ganador, y **nunca** gana ahí. CONOSCE `POSTOR` y `ADJUDICACIONES` lo muestran sin el OECE.

## La candidata: `oferta-de-resguardo` v1
Está en [`docs/candidatas/oferta-de-resguardo/`](../candidatas/oferta-de-resguardo/). Los concursos son los de SPEC-0033 (convocatoria e ítem con buena pro, por licitación, concurso, adjudicación simplificada, subasta inversa o comparación de precios). Una pareja **oferente–ganador** en una entidad alerta si se cumplen las tres condiciones:
- el oferente presentó oferta en al menos **6** concursos de la entidad y **no ganó ninguno**;
- en al menos el **80 %** de ellos ganó **la misma** empresa;
- la mediana de postores en esos concursos es de **4 o menos**. Es la lección de SPEC-0033: con mucha competencia, perder no es raro.

Los umbrales se fijan aquí, antes de contar.

## Protocolo, fijado antes de contar
- **Datos.** Los de SPEC-0033 y SPEC-0034: CONOSCE `ADJUDICACIONES` y `POSTOR`, de 2024 a 2026.
- **Muestra.** Semilla **`spec0035-resguardo-1`**. Son 50 alertas ordenadas por `md5(semilla || '|' || clave)`; si hay menos, entran todas. La clave es entidad y pareja. Ninguna muestra anterior tocó esta regla.
- **Hoja ciega.** La de SPEC-0033: los concursos en que ofertaron las dos empresas, que aparecen como A y B, y quién ganó cada uno. No dice cuál es el oferente.
- **Cajas y criterio.**
  1. **Dato incorrecto.** A y B son la misma empresa, o los datos se contradicen.
  2. **Sin pregunta.** La que pierde no compite por lo mismo: oferta por cosas distintas de las que gana la otra.
  3. **Explicación inocente.** La hoja muestra una razón legítima. El número de postores no cuenta, porque la regla ya exige pocos.
  4. **Pregunta en pie.** Una de las dos oferta una y otra vez por lo mismo que gana la otra, y nunca gana. Cabe preguntar si compite de verdad.
- **Medida.** Pregunta en pie (caja 4) sobre n, con su IC95 exacto.

## Regla de decisión, fijada antes de contar
La de SPEC-0006: **nace como experimental** solo si hay (a) al menos **100 alertas** y (b) pregunta en pie en al menos el **80 %** de la muestra, con el extremo inferior del IC95 en al menos el **60 %**. Si nace, entra en `reglas/` con sus pruebas y se confirma con el binario real, alerta por alerta. Si no nace, el negativo se documenta aquí.

## Criterios de aceptación
- [x] CA-1. Conteo de la candidata, antes de sellar.
- [x] CA-2. El sello se sube a main antes de revisar.
- [x] CA-3. La muestra se revisa a ciegas, con su IC95.
- [x] CA-4. Veredicto, y si nace, regla en el producto confirmada con el binario real.

## Evidencia
**Protocolo antes de contar.** El commit `77e3d0a` subió esta spec y la candidata. El `292bd6d` subió el [sello](../muestras/oferta-de-resguardo-spec0035-resguardo-1.sello.json) antes de revisar. Resultado sin nombres: [`…spec0035-resguardo-1.resultado.json`](../muestras/oferta-de-resguardo-spec0035-resguardo-1.resultado.json).

**CA-1, conteo.** **132 alertas** en 103 entidades.

**CA-3, revisión ciega.** Revisó un agente las 50. Solo vio la hoja y el criterio, y la hoja no decía cuál de las dos señala la regla.

| | n | Pregunta en pie | IC95 exacto |
|---|---|---|---|
| **Todas** | 50 | **49 (98 %)** | **89–100 %** |

Cajas: 1 dato incorrecto, 0 sin pregunta, 0 explicación inocente, 49 en pie.
- **El «dato incorrecto»** fue un caso con la tabla vacía. En sus 8 concursos, la ganadora no figura en el listado de postores de CONOSCE, y la hoja solo mostraba los concursos en que figuraban las dos. Es un hueco de la fuente, no de la regla: pasa en 2 de las 132 alertas, y queda en los límites de la ficha.
- **Los 49 en pie** son casi todos subastas de combustible. También hay limpieza y vigilancia en ítems idénticos, alquiler de maquinaria, cemento, material médico y víveres.

**CA-4, veredicto según la regla fijada: nace como experimental.** (a) 132 ≥ 100; (b) 49 de 50, con el extremo inferior del IC95 en 89 % ≥ 60 %.

**Implementación.** La regla pasó a `reglas/` sin cambios de lógica. En `crates/infra/tests/reglas.rs`, la prueba `oferta_de_resguardo` alerta a la que pierde seis veces frente a la misma. No alerta con cinco concursos, ni si pierde frente a ganadoras distintas, ni con seis postores, ni si ganó una vez. También hay datos con empates para DT-012. CI verde a la primera (`94c231f`, ejecución `53267530835`).

**CA-4, confirmación con el binario real.** El binario de Linux de ese CI (SHA-256 `e67fb059…`) usó la base con la buena pro y las ofertas de CONOSCE. `corrup analizar` da **132 alertas**, las mismas que `medir.py`, una por una: mismo `id`, sujeto, detalle y fecha. En la misma ejecución, `ganadores-se-turnan` sigue en 137.

**Lo que esta medida no dice.** Revisó un agente, no una persona. Perder siempre frente a la misma puede ser competencia honesta de quien tiene precios más altos: la regla pregunta, no concluye.
