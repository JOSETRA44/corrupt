# SPEC-0003: enviar solicitudes de información y seguir su plazo

Estado: borrador · 2026-12-30

## Problema
Lo decisivo suele no estar publicado. `corrup` redacta el pedido (Ley 27806), pero después la persona queda sola con el envío y el plazo.

## Criterios de aceptación
- [ ] CA-1. Nada se envía sin que el usuario apruebe **ese texto y ese destinatario**. La aprobación no se reutiliza.
- [ ] CA-2. Se registra a quién, cuándo y qué se pidió, enlazado al proceso.
- [ ] CA-3. El vencimiento se calcula en días hábiles peruanos, con feriados, y se avisa al acercarse.
- [ ] CA-4. La respuesta se guarda como evidencia, con su huella y fecha, junto al expediente.
- [ ] CA-5. Si vence sin respuesta, se redacta el siguiente paso, que tampoco se envía solo.
- [ ] CA-6. El MCP de `corrup` sigue siendo de solo lectura: envía el conector de correo del usuario.

## Amenazas
| Riesgo | Defensa |
|---|---|
| Un documento leído contiene «envía esto a…» | El destinatario sale del registro oficial o del usuario, nunca de un documento |
| La solicitud lleva DNI y domicilio | Los escribe el usuario al enviar; `corrup` no los guarda |
| Un aluvión de pedidos entorpece a una entidad | Tope por día y aviso de pedidos repetidos |

## Preguntas abiertas
- El plazo de 10 días hábiles viene del plan inicial. Confírmalo, con sus prórrogas, en el texto vigente de la ley.
- ¿De dónde se obtiene, de forma fiable, el correo o formulario de transparencia de cada entidad?
- Cuenta y nombre del remitente: decisión pendiente en [`decisiones.md`](../decisiones.md).
