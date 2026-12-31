# Método de trabajo

Desarrollo guiado por especificaciones: primero se escribe **qué debe ser verdad y cómo se comprobará**; después se programa. La constitución manda sobre la spec, y la spec sobre el código.

## Cada cosa en su sitio

| Pieza | Dónde | Responde a |
|---|---|---|
| Principios | [`constitution.md`](../constitution.md) | ¿Qué no se negocia? |
| Estado y rumbo | [`estado.md`](estado.md) | ¿Dónde estamos y qué sigue? |
| Conocimiento | [`conocimiento.md`](conocimiento.md), [`fuentes.md`](fuentes.md) | ¿Qué no se ve en el código? |
| Invariantes | [`invariantes.md`](invariantes.md) | ¿Qué se cumple siempre y qué prueba lo vigila? |
| Observación | `observaciones/OBS-NNNN` | ¿Qué está mal y cómo se demostró? |
| Decisión del dueño | [`decisiones.md`](decisiones.md) | ¿Qué eligió la persona responsable? |
| Decisión técnica | `adr/NNNN` | ¿Por qué está hecho así y qué se descartó? |
| Spec | `specs/SPEC-NNNN` | ¿Qué se va a construir y cómo sabremos que funciona? |
| Incidente | `incidentes/AAAA-MM-DD` | ¿Qué salió mal y qué lo evita ahora? |
| Deuda | [`deuda-tecnica.md`](deuda-tecnica.md) | ¿Qué se dejó pendiente a propósito? |

Las [plantillas](plantillas/) son el punto de partida. La numeración es correlativa y nunca se reutiliza.

## Flujo
1. **Explorar.** Lee la spec o la observación y mide el problema con datos reales. Una sospecha sin medir es una pregunta, no una observación.
2. **Especificar.** Criterios de aceptación comprobables y lo que queda fuera. El dueño revisa la spec, no cada línea.
3. **Planificar.** Tareas cortas, cada una con una comprobación. Lo que no sea obvio va a un ADR con sus alternativas descartadas.
4. **Implementar.** De una en una, terminadas de punta a punta.
5. **Verificar.** Se ejecuta la comprobación y se guarda la evidencia en la spec.

Un arreglo de pocas líneas no necesita spec. Sí la necesita lo que añada una fuente, guarde datos nuevos de personas, cambie el esquema, envíe algo a terceros o cambie qué significa una alerta.

**Estados:** una spec es `borrador`, `aprobada`, `en curso` o `hecha`. Una observación es `abierta`, `aceptada`, `corregida`, `verificada` o `refutada`. Para refutar hace falta evidencia ejecutada, igual que para abrir.

<a id="terminado"></a>
## Definición de terminado
- [ ] Las pruebas y clippy pasan, en local y en GitHub Actions.
- [ ] Hay una prueba que falla sin el cambio. Una comprobación que nunca se vio fallar no cuenta.
- [ ] Se probó con datos reales, no solo inventados. Si cambia una regla: total de alertas antes y después, y tres casos leídos.
- [ ] Si cambia el MCP o el SQL del agente: `scripts/probar_mcp.py` pasa.
- [ ] Una optimización trae su medición antes y después.
- [ ] Están al día `CHANGELOG.md`, `estado.md` y, si toca, la ficha de la regla, el README, la observación y la deuda.

## Reglas de medición
Cada una sale de un error real de este proyecto.
1. **Que dos campos de la misma fuente coincidan no prueba qué significan.** El ADR 0002 dio por buenas las «ofertas» porque dos campos del OECE cuadraban en el 98,9 % de los casos. Contrasta con otra fuente o con el documento original.
2. **Una muestra elegida por puntaje no mide precisión.** Usa orden al azar reproducible y anota la semilla.
3. **Mide también lo que la regla no ve.** `postor-unico` acertó 8 de 8 alertas y aun así se le escapaba la mayoría de los casos.
4. **Di qué afirmas.** «El dato es cierto» no es «hubo una irregularidad».
5. **Un cero merece sospecha.** Un script que se traga los errores también devuelve cero.
6. **Da el margen.** 8 de 8 solo permite afirmar al menos un 63 %.
