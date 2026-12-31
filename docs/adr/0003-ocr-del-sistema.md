# ADR 0003: OCR con el motor de Windows

**Estado:** aceptado · 2026-12-28

## Contexto
Muchos contratos son imágenes escaneadas. El plan pedía un OCR en español que no enviara documentos a la red y ocupara poco.

## Decisión
Se usa `Windows.Media.Ocr`, incluido en el sistema. Un contrato escaneado de 70 páginas se leyó completo en 7,7 s. Cada página leída así se marca con `ocr` y hay un tope de 300 por documento.

## Alternativas descartadas
- **OCR en la nube:** enviaría documentos con datos personales a terceros.
- **Modelos o motores propios:** más descarga y mantenimiento. No se compararon sobre actas reales, así que siguen siendo una opción si la calidad no alcanza.

## Consecuencias
- Nada que instalar en un Windows con español, y nada sale del equipo.
- No funciona en Linux ni macOS (DT-005). Allí el documento se declara `escaneado`, no vacío.
- Se equivoca en tablas y sellos: las cifras leídas así se comprueban en la copia.
