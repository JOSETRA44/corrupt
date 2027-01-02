# SPEC-0035: una empresa que siempre pierde frente a la misma

Estado: **protocolo fijado; falta contar y sellar** · 2027-01-02 · De la familia de «ofertas perdedoras» del rumbo abierto, con los datos que hay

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
- [ ] CA-1. Conteo de la candidata, antes de sellar.
- [ ] CA-2. El sello se sube a main antes de revisar.
- [ ] CA-3. La muestra se revisa a ciegas, con su IC95.
- [ ] CA-4. Veredicto, y si nace, regla en el producto confirmada con el binario real.

## Evidencia
Se completa al cerrar.
