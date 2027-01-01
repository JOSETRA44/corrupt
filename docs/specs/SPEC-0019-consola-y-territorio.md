# SPEC-0019: consola para investigar y análisis por territorio

Estado: en curso · 2027-01-01 · Origen: pedido del dueño («un programa de consola aparte del MCP, que consuma los mismos recursos… navegar por regiones»)

## Problema
- `corrup` solo responde preguntas sueltas. Una persona no puede recorrer los datos: región → entidad → caso → órdenes que lo prueban.
- **Filtrar por departamento esconde alertas.** El filtro usa el departamento del proceso, y las alertas de órdenes no tienen proceso: con `--departamento` desaparecían 25 369 de 40 622 (62 %), todas las de `fraccionamiento`. No se avisaba.
- Callao figura con dos nombres: `CALLAO` en los procesos y `PROV.CONSTITUC.DEL CALLAO` en las órdenes.
- Una alerta de órdenes no tiene expediente: cita hasta cinco números y no hay forma de ver las órdenes.

## Resultado esperado
Las mismas consultas sirven a tres puertas: comandos, MCP y una consola navegable. Ninguna tiene datos ni reglas que las otras no tengan.

## Criterios de aceptación
- [ ] CA-1. Filtrar por departamento incluye las alertas de órdenes. La suma por departamentos es igual al total.
- [ ] CA-2. Callao es un solo departamento en todas las salidas.
- [ ] CA-3. `corrup regiones`, `entidades`, `entidad <ruc>` y `caso <id>` existen como comando y como herramienta MCP de solo lectura.
- [ ] CA-4. `caso` muestra las órdenes de la alerta y marca las que cita.
- [ ] CA-5. `corrup consola` recorre región → entidad → caso o expediente → proveedor con el teclado, sin congelarse mientras consulta.
- [ ] CA-6. Toda alerta se ve con sus explicaciones inocentes y su madurez.
- [ ] CA-7. La persona puede anotar su veredicto sobre un caso. Queda en su equipo, sin tocar la base de datos.
- [ ] CA-8. `estado` avisa si las alertas guardadas son de una versión anterior de las reglas.

## Cómo leer las cifras por territorio
No es una clasificación de corrupción. Una región o entidad con más compras, o que las registra mejor, da más alertas. Por eso se muestra también la tasa por cada mil compras, y ni así compara culpas.

Las órdenes derivadas de un concurso repiten el monto de su proceso: los dos montos se muestran por separado y nunca se suman.

## Fuera de alcance
Un mapa gráfico, un portal web y publicar resultados.
