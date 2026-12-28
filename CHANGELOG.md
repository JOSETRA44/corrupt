# Cambios

## [Sin publicar]
### Añadido
- OCR local para páginas escaneadas (Windows, hasta 300 por documento), marcadas con `ocr`. Lo ya descargado se relee sin bajarlo.
- Pruebas en GitHub Actions.
### Cambiado
- `fraccionamiento` cabe en memoria con tres años de órdenes, y las consultas no usan más de 1 GB de disco temporal.
- `monto-crece` (v2) ya no avisa de contratos que llegan justo al tope legal del 25 %.
- Los archivos masivos se borran tras cargarlos: la base conserva su URL, fecha y huella.
- Las fuentes vigentes no se vuelven a bajar; las listas de sanciones y socios caducan a los 7 días.

## [0.1.0] - 2026-12-28
### Añadido
- Carga incremental y verificada del OECE; sanciones, socios y órdenes de compra de CONOSCE.
- Ocho reglas experimentales con ficha pública y pruebas.
- Lectura de documentos por página con copia local y huella.
- CLI con el contrato ARSENAL-SPEC y servidor MCP con diez herramientas.
- Informes neutrales y borradores de solicitud de información.
