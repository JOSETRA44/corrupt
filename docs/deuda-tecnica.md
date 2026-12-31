# Deuda técnica

Lo pendiente a sabiendas. Al pagar una deuda, bórrala de aquí y anótala en `CHANGELOG.md`.

| Id | Deuda | Qué cuesta no pagarla |
|---|---|---|
| DT-001 | El límite de ritmo vive en cada proceso, no en el equipo | Varios `corrup` a la vez provocan bloqueos. Ya pasó |
| DT-002 | `proceso.ofertas` y `procesos_ofertados` conservan un nombre que promete lo que no es | Quien lea el esquema repetirá OBS-0001. Se corrige con SPEC-0001 |
| DT-003 | `faltantes` exige el OECE a toda regla, también a `fraccionamiento`, que solo usa órdenes | Con solo órdenes cargadas, la regla no corre sin motivo |
| DT-004 | El SQL del agente no tiene prueba automática contra escrituras | Una regresión de seguridad solo se vería a mano (INV-20) |
| DT-005 | OCR solo en Windows | En otros sistemas los escaneados quedan sin leer |
| DT-006 | RAR y DOCX se guardan sin leer | Unas 63 000 bases fuera de alcance |
| DT-007 | Las reglas suponen los umbrales de la Ley 32069 también antes de abril de 2025 | Alertas mal medidas en contratos de 2024 y principios de 2025 |
| DT-008 | Nada avisa si una fuente cambia de formato o dirección hasta que falla un `sync` | Se puede perder la foto de sanciones de esos días |
| DT-009 | Sanciones y socios reemplazan la foto anterior | No se puede saber qué estaba vigente en el pasado |
| DT-011 | **Vence en enero de 2027.** `fraccionamiento` solo conoce la UIT de 2024 a 2026; para otros años el tope queda vacío | La regla deja de avisar sin decirlo. Hay que añadir `uit_2027` cuando se publique y hacer que un año sin UIT sea un error |
| DT-012 | El `id` de alerta (md5 de regla, OCID, entidad, sujeto y fecha) se repite cuando una regla saca dos alertas del mismo par con la misma fecha: en marzo de 2025, 873 alertas de `fraccionamiento` y 849 `id` | `validar.py` sortea por `id` y sesga la muestra; quien pida una alerta por `id` recibe otra. `medir.py` usa su propia clave. Arreglarlo cambia los `id` de todas las reglas |
| DT-010 | Las versiones del OECE no se conservan, aunque la Constitución (I.3) pide guardar la anterior | No se ve qué cambió una entidad después de publicar |
