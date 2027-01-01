# Deuda técnica

Lo pendiente a sabiendas. Al pagar una deuda, bórrala de aquí y anótala en `CHANGELOG.md`.

| Id | Deuda | Qué cuesta no pagarla |
|---|---|---|
| DT-002 | `proceso.ofertas` y `procesos_ofertados` conservan un nombre que promete lo que no es | Quien lea el esquema repetirá OBS-0001. Se corrige con SPEC-0001 |
| DT-005 | Fuera de Windows, el OCR depende de que Tesseract esté instalado con español; en macOS no se ha probado. Desde 2027-01-01 funciona en Linux, con prueba en CI | Sin Tesseract, o con Tesseract solo en inglés, los escaneados quedan sin leer (se dice `parcial`, nunca se inventa texto) |
| DT-006 | Los RAR se guardan sin leer. Los DOCX se leen desde 2026-12-31 (sus imágenes PNG o JPEG pasan por OCR desde 2027-01-01, y desde el lector 6 también sus encabezados, pies y notas), y los `.doc` de Word 97-2003 desde 2027-01-01. Los `.doc` cifrados o de Word 6 y 95 se declaran ilegibles. Para RAR hay lectores en Rust puro (`rar-reader`, un port del de libarchive, y `rar-rs`), pero son jóvenes y poco usados para leer archivos hostiles. Los RAR de prueba de libarchive servirían de muestra | Una parte de las unas 63 000 bases en RAR o DOCX sigue fuera de alcance. Cuántas son RAR no se pudo contar aquí, porque este equipo no tiene la base del OECE |
| DT-019 | `monto-crece` aplica el tope de 15 % a toda obra, pero desde el 22-04-2025 la Ley 32069 (art. 64.2) lo fija para obras de solo construcción. Las obras con contratos estandarizados internacionales llegan hasta 50 % (64.7) | Una obra contratada con otro sistema de entrega puede alertar sin que el adicional exceda su límite. Los datos del OECE no dicen el sistema de entrega: habría que leerlo en las bases |
