# SPEC-0001: contar las ofertas reales

Estado: **en curso: las dos reglas ya usan ofertas reales; solo falta el CA-6** · 2026-12-30, revisada el 2027-01-01 · Origen: [OBS-0001](../observaciones/OBS-0001-ofertas-del-oece-infladas.md)

## Problema
El número de postores del OECE no es el de ofertas. `postor-unico` pierde casos y `socios-comunes` no puede afirmar que dos empresas compitieron.

## Resultado esperado
Para los procesos que interesan, `corrup` sabe quién ofertó, cuándo y a qué ítem, con el documento y la página que lo prueban.

## Criterios de aceptación
- [ ] CA-1. Dado un «Reporte de presentación de propuesta», se obtiene la lista de ofertas (RUC o código, nombre, ítem, fecha y hora) con su URL, huella y página.
- [ ] CA-2. En 30 reportes al azar revisados a mano, la lista coincide por completo en al menos 29. Los demás se declaran ilegibles, no se adivinan.
- [ ] CA-3. Sin reporte leído, el número de ofertas es «no disponible», nunca el del OECE.
- [ ] CA-4. `postor-unico` y `socios-comunes` distinguen «confirmado con el reporte» de «según el OECE».
- [ ] CA-5. Descargar una tanda respeta un ritmo común a todos los procesos del equipo, se detiene ante un rechazo y continúa después sin repetir (paga DT-001).
- [ ] CA-6. Las columnas engañosas cambian de nombre (paga DT-002).

## Cambio de camino (2027-01-01)
CONOSCE publica el «Listado de ofertantes» por año. Hace innecesario descargar reportes del SEACE: el CA-1, el CA-2 y el CA-5 se cumplían leyendo documentos uno por uno, y ahora basta un archivo por año.

**Contraste, regla de medición 1.** Los 22 reportes del SEACE ya guardados, frente a CONOSCE:

| Resultado | Procesos |
|---|---|
| La misma lista de RUC | 15 |
| El mismo número de ofertas; una es de un consorcio, que CONOSCE identifica con su código | 5 |
| CONOSCE solo trae el ítem reconvocado, y coincide con ese ítem del reporte | 1 |
| CONOSCE no tiene filas | 1 |

Ninguno lo contradice. Con datos hay 21, no los 30 que pedía el CA-2: el IC95 de «no contradice» baja hasta el 84 %. No se descargan más: el SEACE ya nos rechazó.

**Lo que revela,** en 125 736 procesos competitivos adjudicados con ofertantes: en 37 302 hubo uno solo; el OECE decía «un postor» en 1 565.

- [x] Fuente conectada, tabla `oferta`, con URL, fecha y huella. Un archivo malo no borra el bueno.
- [x] `socios-comunes` v3 exige que las dos hayan ofertado al mismo ítem (CA-4). Sin ofertantes cargados dice «no disponible» (CA-3).
- [x] `postor-unico` con ofertas reales: la v4 pasó su muestra ([SPEC-0024](SPEC-0024-comparar-por-texto-y-pagar-tarde.md)); la v3 no ([SPEC-0023](SPEC-0023-unico-ofertante.md)). De la misma fuente nació `unico-repetido`.
- [x] Muestra sellada de `socios-comunes` v3: 49 de 50 parejas ([SPEC-0025](SPEC-0025-socios-comunes-y-tandas.md)).
- [ ] CA-6: nombre de las columnas engañosas.

## Fuera de alcance
- Descargar los 176 185 reportes. Es demasiado para un sitio que ya nos rechazó: hay que elegir.
- Precios y puntajes. Están en los cuadros de evaluación y merecen su propia spec.

## Pistas
- El reporte viene en un ZIP, con texto limpio y formato fijo: no necesita OCR ni un modelo de lenguaje.
- El texto sale pegado y en desorden; la hora puede tocar al RUC. Hay varios ítems por reporte.
- Puede haber un reporte por convocatoria. Hay que quedarse con la que se adjudicó.
- El archivo `postor` de CONOSCE está **sin explorar**. Míralo primero: si trae las ofertas reales, casi no hará falta descargar.
  - 2026-12-31: el diccionario de CONOSCE (`reportes/Diccionario.xlsx`, SHA-256 `7f3063f0…c8a8`) describe un conjunto **«Listado de ofertantes»** con `CODIGO_CONVOCATORIA`, `N_ITEM`, `RUC_CODIGO_POSTOR`, `POSTOR` y `FECHA_PRESENTACION_PROPUESTA`. Si dice lo que promete, cubre CA-1 sin bajar documentos. **No da la ruta del archivo**: no está en `postores/AAAA/POSTORES<MES><AAAA>_0.xlsx` ni en `postores/postores.csv` (404), y no se siguió adivinando. Siguiente paso: que la dueña copie el enlace desde el portal en su navegador.
  - Antes de usarlo hay que contrastarlo con reportes del SEACE (regla de medición 1): que el diccionario diga «presentación de propuesta» no prueba que solo liste ofertas.
- Desde un equipo al que el OECE rechace (403) no se puede elegir qué reportes bajar; se comprobó el 2026-12-31.
- Orden razonable: primero las alertas de `socios-comunes`, luego los montos altos.

## Preguntas abiertas
- ¿Cuánto aguanta el SEACE por hora? Se averigua despacio, no a golpes.
