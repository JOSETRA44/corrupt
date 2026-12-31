# Seguridad

- Reporta fallos en privado con un aviso de seguridad en el repositorio.
- El programa solo se conecta a los sitios del OECE y a las direcciones de documentos que se le piden. No envía datos tuyos.
- Los datos quedan en tu equipo. Los documentos de identidad se guardan con un seudónimo MD5: evita mostrarlos, pero **no es anonimización**, porque un DNI puede deducirse probando números. No publiques la base de datos.
- El SQL del agente se ejecuta en solo lectura, sin acceso a archivos ni red, y solo se admite un SELECT: DuckDB ejecutaría todas las sentencias de una llamada (INV-20).
