# SPEC-0019: consola para investigar y análisis por territorio

Estado: hecha · 2027-01-01 · Origen: pedido del dueño («un programa de consola aparte del MCP, que consuma los mismos recursos… navegar por regiones»)

## Problema
- `corrup` solo responde preguntas sueltas. Una persona no puede recorrer los datos: región → entidad → caso → órdenes que lo prueban.
- **Filtrar por departamento esconde alertas.** El filtro usa el departamento del proceso, y las alertas de órdenes no tienen proceso: con `--departamento` desaparecían 25 369 de 40 622 (62 %), todas las de `fraccionamiento`. No se avisaba.
- Callao figura con dos nombres: `CALLAO` en los procesos y `PROV.CONSTITUC.DEL CALLAO` en las órdenes.
- Una alerta de órdenes no tiene expediente: cita hasta cinco números y no hay forma de ver las órdenes.

## Resultado esperado
Las mismas consultas sirven a tres puertas: comandos, MCP y una consola navegable. Ninguna tiene datos ni reglas que las otras no tengan.

## Criterios de aceptación
- [x] CA-1. Filtrar por departamento incluye las alertas de órdenes. La suma por departamentos es igual al total. Con los datos reales: 38 400 casos en total y 38 400 sumando los 25 departamentos. Prueba `filtrar_por_departamento_no_esconde_las_alertas_de_ordenes`.
- [x] CA-2. Callao es un solo departamento en todas las salidas. 25 departamentos con los datos reales.
- [x] CA-3. `corrup regiones`, `entidades`, `entidad <ruc>` y `caso <id>` existen como comando y como herramienta MCP de solo lectura. También `proveedores`. `probar_mcp.py` las llama a todas.
- [x] CA-4. `caso` muestra las órdenes de la alerta y marca las que cita. Prueba `el_caso_muestra_sus_ordenes_y_marca_solo_las_citadas`.
- [x] CA-5. `corrup consola` recorre región → entidad → caso o expediente → proveedor con el teclado, sin congelarse mientras consulta. Prueba `se_navega_de_la_region_a_las_ordenes_y_se_vuelve`. Las consultas corren en otro hilo; con los datos reales cada pantalla tardó entre 0,1 y 1,6 s.
- [x] CA-6. Toda alerta se ve con sus explicaciones inocentes y su madurez. Prueba `toda_alerta_se_ve_con_sus_explicaciones`.
- [x] CA-7. La persona puede anotar su veredicto sobre un caso. Queda en su equipo, sin tocar la base de datos. Prueba `una_revision_se_guarda_y_se_ve_en_la_lista`.
- [x] CA-8. `estado` avisa si las alertas guardadas son de una versión anterior de las reglas. Prueba `avisa_si_las_alertas_son_de_otra_version`.

## Cómo leer las cifras por territorio
No es una clasificación de corrupción. Una región o entidad con más compras, o que las registra mejor, da más alertas. Por eso se muestra también la tasa por cada mil compras, y ni así compara culpas.

Las órdenes derivadas de un concurso repiten el monto de su proceso: los dos montos se muestran por separado y nunca se suman.

## Decisiones
- La consola parte de preguntas, no del mapa: quien la abre sin conocer el programa debe saber por dónde empezar. El territorio es una entrada más.
- Se usa Ratatui, con Crossterm: dibuja en memoria, así que las pruebas manejan la consola con teclas y leen la pantalla.
- Las anotaciones no miden la precisión de una regla: la persona eligió qué casos mirar. Para eso está SPEC-0007, con muestras al azar.
- Abrir un documento y volver a analizar piden confirmación: uno usa la red y el otro reemplaza las alertas.

## Fuera de alcance
Un mapa gráfico, un portal web y publicar resultados.
