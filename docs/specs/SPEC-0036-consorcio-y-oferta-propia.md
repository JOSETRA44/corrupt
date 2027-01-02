# SPEC-0036: una empresa que oferta sola en el ítem que gana su propio consorcio

Estado: **medida; nace como experimental** (50 de 50) · 2027-01-02 · De la familia de las ofertas que no compiten (SPEC-0033 a SPEC-0035)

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
- [x] CA-1. Conteo de la candidata, antes de sellar.
- [x] CA-2. El sello se sube a main antes de revisar.
- [x] CA-3. La muestra se revisa a ciegas, con su IC95.
- [x] CA-4. Veredicto, y si nace, regla en el producto confirmada con el binario real.

## Evidencia
**Protocolo antes de contar.** El commit `9d554f6` subió esta spec, la candidata y el instrumento (`scripts/consorcio_doble.py`). El `6917209` subió el [sello](../muestras/consorcio-y-oferta-propia-spec0036-consorcio-1.sello.json) antes de revisar. Resultado sin nombres: [`…spec0036-consorcio-1.resultado.json`](../muestras/consorcio-y-oferta-propia-spec0036-consorcio-1.resultado.json).

**CA-1, conteo.** **298 alertas**, en 292 convocatorias de 226 entidades.

**CA-3, revisión ciega.** Revisó un agente las 50: **50 en pie (IC95 93–100 %)**. En todas, el consorcio C y su integrante M figuran los dos como postores del ítem, y ganó C. No hubo un solo caso del artefacto temido, en que solo figurara M.

**CA-4, veredicto según la regla fijada: nace como experimental.** (a) 298 ≥ 100; (b) 50 de 50, con el extremo inferior del IC95 en 93 % ≥ 60 %.

**Implementación y binario real.**
- La regla pasó a `reglas/` sin cambios de lógica.
- En `crates/infra/tests/reglas.rs`, la prueba `consorcio_y_oferta_propia` alerta a la integrante que ofertó sola en el ítem que ganó su consorcio. No alerta a la otra integrante, ni cuando gana una empresa sola. También hay datos con empates para DT-012.
- CI verde a la primera (`d02571c`, ejecución `53271145455`).
- El binario de Linux de ese CI (SHA-256 `e7a6cab0…`) usó la base con la buena pro, las ofertas y los 79 142 integrantes de consorcios de CONOSCE. Da **298 alertas**, las mismas que `medir.py`, una por una. En la misma ejecución, `ganadores-se-turnan` da 137 y `oferta-de-resguardo`, 132.

**Lo que esta medida no dice. Es lo más importante de esta spec.**
- **La revisión solo comprueba la coherencia del dato.** Con el criterio fijado, si C y M figuran los dos como postores, el caso es caja 4. El propio revisor lo advirtió.
- **Que sean dos ofertas de verdad descansa en SPEC-0001.** Allí el listado de postores de CONOSCE coincidió con los reportes de presentación de propuestas del SEACE en 21 de 21 procesos (IC95 del «no contradice» ≥ 84 %). En esos reportes, la oferta de un consorcio va con el código del consorcio, no con el RUC de una integrante.
- **No se verificó aquí caso por caso.** El acta de cada proceso lo dirá.
- **El reglamento podría prohibirlo de forma expresa,** pero su texto no se pudo leer desde este equipo, así que no se cita.
  - El 2027-01-02 se buscó el Reglamento de la Ley 30225 (DS 344-2018-EF) y el de la Ley 32069 (DS 009-2025-EF) en cinco fuentes oficiales, y ninguna lo dio. `cdn.www.gob.pe` está bloqueado por política, y `www.gob.pe` agotó el tiempo. El Peruano (`busquedas.elperuano.pe`) solo mostró su portada. El SPIJ cortó la conexión, y el MEF respondió vacío.
  - No se rodeó ningún bloqueo. **No disponible** hasta que alguien con acceso lea el artículo sobre participación en consorcio y compruebe si dice lo que la ficha afirmaría.
