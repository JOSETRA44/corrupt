# SPEC-0031: buena pro por encima del valor referencial en obras

Estado: **medida; no nace (volumen)** · 2027-01-02 · Idea del rumbo abierto («buena pro por encima de la cuantía»)

## Problema
El TUO de la Ley 30225, art. 28.2, manda que en la **ejecución y la consultoría de obras** la entidad rechace las ofertas que excedan el valor referencial **en más del 10 %**. Las que lo excedan en menos del 10 % se rechazan si no se consigue más presupuesto. Así que una buena pro de obra por encima del 110 % del valor referencial es una oferta que la ley manda rechazar. Cabe preguntar por qué se aceptó. Puede haber respuesta: un dato mal registrado o un valor referencial actualizado. Lo dirá el acta.

**Por qué ahora.** Se creía que esto necesitaba el OECE, pero el archivo `ADJUDICACIONES` de CONOSCE trae, por ítem, el valor referencial (`MONTO_REFERENCIAL_ITEM_SOLES`) y lo adjudicado (`MONTO_ADJUDICADO_ITEM_SOLES`), los dos en soles. Este equipo no llega al OECE (403), pero sí a CONOSCE.

**Por qué solo el TUO.** Desde el 22-04-2025 rige la Ley 32069, que deja este límite a su reglamento. Aquí no está el texto del reglamento, así que la regla cubre solo lo **convocado hasta el 21-04-2025**, como el corte de DT-020. Extenderla a la ley nueva es otra versión, con la norma citada.

## La candidata: `buena-pro-sobre-referencial` v1
Está en [`docs/candidatas/buena-pro-sobre-referencial/`](../candidatas/buena-pro-sobre-referencial/) y lee la tabla `buena_pro` (CONOSCE `ADJUDICACIONES`, por ítem). Una alerta por convocatoria e ítem cuando se cumplen todas estas condiciones:
- **Objeto:** `Obra` o `Consultoría de Obra`.
- **Procedimiento:** de los que llevan ofertas con valor referencial. Son la Licitación Pública y el Concurso Público, en sus formas, y la Adjudicación Simplificada. Quedan fuera la contratación directa, los convenios, el régimen especial y la contratación internacional.
- **Fecha:** convocatoria hasta el 21-04-2025.
- **Estado del ítem:** contratado, consentido o adjudicado.
- **Montos:** un valor referencial mayor que 0, y lo adjudicado mayor que **1,10 × el valor referencial + 1 sol**. El sol tapa redondeos.

Nada de esto se ajustó con datos: cada pieza sale del art. 28.2 y de las columnas del archivo.

## Protocolo, fijado antes de contar
- **Fuentes.** CONOSCE `ADJUDICACIONES` 2024 y 2025 (los años con convocatorias bajo el TUO que hay en los datos), `POSTOR` y `CONTRATOS` de esos años. Se bajan una vez y se guarda su huella.
- **Muestra.** Semilla **`spec0031-referencial-1`**. Son 50 alertas ordenadas por `md5(semilla || '|' || clave)`; si hay menos de 50, entran todas. Ninguna muestra anterior tocó esta regla.
- **Hoja ciega.** Por caso:
  - entidad, convocatoria, tipo, fecha de convocatoria y descripción del ítem;
  - valor referencial, monto adjudicado y cuánto lo excede;
  - cuántos postores ofertaron;
  - el ganador como letra;
  - el monto del contrato registrado en CONOSCE, si lo hay.

  El sello se sube a main antes de revisar.
- **Cajas y criterio:**
  1. **Dato incorrecto.** Los datos no se sostienen entre sí. Por ejemplo, el contrato registrado no pasa del 110 % del valor referencial, o el valor referencial es de otra escala (uno por unidad frente a un total).
  2. **Sin pregunta.** El caso no está en el art. 28.2: no es obra ni consultoría de obra, o se convocó bajo la Ley 32069.
  3. **Explicación inocente.** La propia hoja trae una razón: la descripción dice que el valor referencial se actualizó o reajustó, o hay un segundo ítem que lo compensa.
  4. **Pregunta en pie.** Los datos se sostienen (el contrato, si lo hay, confirma el monto) y la hoja no trae explicación.
- **Medida.** Pregunta en pie (caja 4) sobre n, con su IC95 exacto (Clopper-Pearson).

## Regla de decisión, fijada antes de contar
La de SPEC-0006. La candidata **nace como experimental** solo si se cumplen las dos:
- (a) al menos **100 alertas**;
- (b) pregunta en pie en al menos el **80 %** de la muestra, con el extremo inferior del IC95 en al menos el **60 %**.

Si no nace, el negativo se documenta aquí y la candidata queda en `docs/candidatas/`. Si nace:
- pasa a `reglas/`, con la tabla `buena_pro` cargada por `corrup sync` desde CONOSCE;
- lleva sus pruebas en `crates/infra/tests/reglas.rs`;
- se confirma con el binario real de Linux, alerta por alerta.

## Criterios de aceptación
- [x] CA-1. Conteo de la candidata, antes de sellar.
- [x] CA-2. El sello se sube a main antes de revisar.
- [x] CA-3. La muestra se revisa a ciegas, con su IC95.
- [x] CA-4. Veredicto según la regla de arriba.

## Evidencia
**Protocolo antes de contar.** El commit `c1948f6` subió esta spec y la candidata. El `3dec853` subió el instrumento (`scripts/referencial.py`) y el `eaf4e0f`, el [sello](../muestras/buena-pro-sobre-referencial-spec0031-referencial-1.sello.json), antes de revisar. El sello guarda las huellas de los nueve archivos de CONOSCE (`ADJUDICACIONES`, `CONTRATOS` y `POSTOR` de 2024 a 2026). Resultado: [`…spec0031-referencial-1.resultado.json`](../muestras/buena-pro-sobre-referencial-spec0031-referencial-1.resultado.json).

**CA-1, conteo.** La candidata da **2 alertas**, de una sola entidad.
- El universo son **14 421 ítems** de obra o consultoría de obra, de procedimientos con valor referencial convocados del 2024-01-08 al 2025-04-21. Todos traen valor referencial y monto adjudicado, así que el instrumento no pierde filas.
- Lo adjudicado se reparte así: mediana 0,95 del valor referencial, percentil 99 en 1,00 y percentil 99,9 en 1,0999997. El máximo es 1,17.
- **Las entidades adjudican hasta el tope y casi nunca lo cruzan.** 60 ítems pasan del valor referencial, 35 del 105 % y solo 2 del 110 %.

**CA-3, revisión ciega.** Revisó un agente las 2 (todas) con el criterio de arriba: **2 de 2 en pie (IC95 16–100 %)**. Son las convocatorias 1084469 y 1084610, obras convocadas en 2024 y adjudicadas un 17 % y un 16 % sobre el valor referencial. La primera tuvo 5 postores; la segunda, uno. No hay contrato registrado que lo contradiga. Son preguntas para el acta de buena pro, no conclusiones.

**CA-4, veredicto según la regla fijada: no nace.** (a) 2 alertas < 100. La regla fijada pedía volumen, y aquí la ley se cumple casi siempre. La candidata queda en `docs/candidatas/`.

**Lo que esto dice.**
- Con los datos de CONOSCE, el tope del 10 % del art. 28.2 se respeta en 14 419 de 14 421 ítems de obra.
- En **bienes y servicios**, 4 757 ítems pasan del 110 %. Pero allí la ley no fija ese tope: una oferta por encima del valor referencial se acepta si se consigue el presupuesto (art. 28.1). Sería otra pregunta, con otra norma y otra medida: ¿consta la certificación presupuestal? Queda en el rumbo abierto.

**Lo que esta medida no dice.** Revisó un agente, no una persona. Lo convocado bajo la Ley 32069 no se miró: su reglamento no está citado aquí.
