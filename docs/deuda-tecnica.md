# Deuda técnica

Lo pendiente a sabiendas. Al pagar una deuda, bórrala de aquí y anótala en `CHANGELOG.md`.

| Id | Deuda | Qué cuesta no pagarla |
|---|---|---|
| DT-001 | El límite de ritmo vive en cada proceso, no en el equipo | Varios `corrup` a la vez provocan bloqueos. Ya pasó |
| DT-002 | `proceso.ofertas` y `procesos_ofertados` conservan un nombre que promete lo que no es | Quien lea el esquema repetirá OBS-0001. Se corrige con SPEC-0001 |
| DT-004 | El SQL del agente no tiene prueba automática contra escrituras | Una regresión de seguridad solo se vería a mano (INV-20) |
| DT-005 | OCR solo en Windows | En otros sistemas los escaneados quedan sin leer |
| DT-006 | RAR y DOCX se guardan sin leer | Unas 63 000 bases fuera de alcance |
| DT-007 | Las reglas suponen los umbrales de la Ley 32069 también antes de abril de 2025 | Alertas mal medidas en contratos de 2024 y principios de 2025 |
| DT-008 | Nada avisa si una fuente cambia de formato o dirección hasta que falla un `sync` | Se puede perder la foto de sanciones de esos días |
| DT-009 | Sanciones y socios reemplazan la foto anterior | No se puede saber qué estaba vigente en el pasado |
| DT-010 | Las versiones del OECE no se conservan, aunque la Constitución (I.3) pide guardar la anterior | No se ve qué cambió una entidad después de publicar |
| DT-014 | `proveedor-sancionado` arma el detalle con el inicio más reciente, el fin más lejano y la resolución de otra fila: `max()` ignora el fin vacío de una sanción definitiva | Un proveedor con una sanción definitiva y otra temporal aparece «hasta 2026-12-31», no «definitiva». La alerta es la misma; el texto, no. Corregirlo cambia el texto, así que pide subir la versión |
