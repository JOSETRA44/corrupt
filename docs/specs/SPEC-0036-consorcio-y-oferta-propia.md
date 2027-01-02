# SPEC-0036: una empresa que oferta sola en el ítem que gana su propio consorcio

Estado: **protocolo fijado; falta contar y sellar** · 2027-01-02 · De la familia de las ofertas que no compiten (SPEC-0033 a SPEC-0035)

## Problema
Si una empresa presenta su propia oferta en un ítem y a la vez es integrante del consorcio que lo gana, hubo dos ofertas de la misma empresa. Esas dos ofertas no compitieron entre sí. CONOSCE permite verlo sin el OECE:
- `POSTOR` dice quién ofertó;
- `ADJUDICACIONES` dice quién ganó;
- `CONSORCIO` trae a los integrantes de los consorcios ganadores.

**Norma.** Es probable que el reglamento lo prohíba de forma expresa, pero aquí no se pudo leer su texto: la fuente oficial no cargó. Así que la ficha cita solo el principio de competencia, que sí está verificado, y lo declara en sus límites.

## La candidata: `consorcio-y-oferta-propia` v1
Está en [`docs/candidatas/consorcio-y-oferta-propia/`](../candidatas/consorcio-y-oferta-propia/). Una alerta por convocatoria, ítem e integrante cuando se cumplen las dos condiciones:
- el ítem tiene buena pro (contratado, consentido o adjudicado) para un consorcio;
- una integrante de ese consorcio figura en `POSTOR` como postora **del mismo ítem**.

Sin umbrales que ajustar.

**El riesgo principal, declarado antes de contar:** `POSTOR` podría registrar la oferta del consorcio con el RUC de su integrante principal. Entonces sería una sola oferta y la alerta, un artefacto. La hoja dice si el propio consorcio figura como postor del ítem, para que el revisor lo vea.

## Protocolo, fijado antes de contar
- **Datos.** CONOSCE `ADJUDICACIONES`, `POSTOR` y `CONSORCIO` de 2024 a 2026.
- **Muestra.** Semilla **`spec0036-consorcio-1`**. Son 50 alertas ordenadas por `md5(semilla || '|' || clave)`; si hay menos, entran todas.
- **Hoja ciega.** Por caso:
  - entidad, convocatoria, ítem, tipo, objeto y descripción;
  - adjudicado y valor referencial;
  - los integrantes del consorcio ganador (C), con la integrante señalada como M y las demás sin nombre;
  - los postores del ítem como letras;
  - si el propio consorcio C figura como postor.
- **Cajas y criterio.**
  1. **Dato incorrecto.** C no figura como postor y M sí. Lo más probable es que la oferta del consorcio se registrara con el RUC de M: una sola oferta.
  2. **Sin pregunta.** No hay dos ofertas de la misma empresa en competencia, por lo que la propia hoja muestra.
  3. **Explicación inocente.** La hoja muestra una razón legítima.
  4. **Pregunta en pie.** C y M figuran **los dos** como postores del mismo ítem, y ganó C. Cabe preguntar por qué la empresa presentó dos ofertas.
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
