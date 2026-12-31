# Deuda técnica

Lo pendiente a sabiendas. Al pagar una deuda, bórrala de aquí y anótala en `CHANGELOG.md`.

| Id | Deuda | Qué cuesta no pagarla |
|---|---|---|
| DT-002 | `proceso.ofertas` y `procesos_ofertados` conservan un nombre que promete lo que no es | Quien lea el esquema repetirá OBS-0001. Se corrige con SPEC-0001 |
| DT-005 | OCR solo en Windows | En otros sistemas los escaneados quedan sin leer |
| DT-006 | RAR y DOCX se guardan sin leer | Unas 63 000 bases fuera de alcance |
| DT-007 | Las reglas suponen los umbrales de la Ley 32069 también antes de abril de 2025 | Alertas mal medidas en contratos de 2024 y principios de 2025 |
| DT-008 | Nada avisa si una fuente cambia de formato o dirección hasta que falla un `sync` | Se puede perder la foto de sanciones de esos días |
| DT-009 | Sanciones y socios reemplazan la foto anterior | No se puede saber qué estaba vigente en el pasado |
| DT-010 | Las versiones del OECE no se conservan, aunque la Constitución (I.3) pide guardar la anterior | No se ve qué cambió una entidad después de publicar |
| DT-018 | Un rechazo (403 o página de verificación humana) no pausa el sitio: devuelve el error de esa URL, pero el proceso, y los demás, siguen con las siguientes. Solo las fallas seguidas abren el cortacircuito | Ante un bloqueo, `corrup documento` repetido o `sync` siguen pidiendo al sitio que ya rechazó. Hoy lo frena `scripts/validar.py`, que se detiene al primer rechazo |
