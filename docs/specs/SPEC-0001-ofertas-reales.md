# SPEC-0001: contar las ofertas reales

Estado: borrador · 2026-12-30 · Origen: [OBS-0001](../observaciones/OBS-0001-ofertas-del-oece-infladas.md)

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

## Fuera de alcance
- Descargar los 176 185 reportes. Es demasiado para un sitio que ya nos rechazó: hay que elegir.
- Precios y puntajes. Están en los cuadros de evaluación y merecen su propia spec.

## Pistas
- El reporte viene en un ZIP, con texto limpio y formato fijo: no necesita OCR ni un modelo de lenguaje.
- El texto sale pegado y en desorden; la hora puede tocar al RUC. Hay varios ítems por reporte.
- Puede haber un reporte por convocatoria. Hay que quedarse con la que se adjudicó.
- El archivo `postor` de CONOSCE está **sin explorar**. Míralo primero: si trae las ofertas reales, casi no hará falta descargar.
- Orden razonable: primero las alertas de `socios-comunes`, luego los montos altos.

## Preguntas abiertas
- ¿Cuánto aguanta el SEACE por hora? Se averigua despacio, no a golpes.
