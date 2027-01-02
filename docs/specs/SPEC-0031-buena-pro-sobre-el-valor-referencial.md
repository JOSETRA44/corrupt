# SPEC-0031: buena pro por encima del valor referencial en obras

Estado: **protocolo fijado; falta contar y sellar** · 2027-01-02 · Idea del rumbo abierto («buena pro por encima de la cuantía»)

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
- [ ] CA-1. Conteo de la candidata, antes de sellar.
- [ ] CA-2. El sello se sube a main antes de revisar.
- [ ] CA-3. La muestra se revisa a ciegas, con su IC95.
- [ ] CA-4. Veredicto según la regla de arriba.

## Evidencia
Se completa al cerrar.
