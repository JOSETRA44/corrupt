# Constitución de corrup

Estas reglas mandan sobre cualquier decisión de código. Cambiarlas exige un ADR en `docs/adr/`.

## I. Evidencia
1. Todo dato publicado lleva su fuente: URL, fecha de obtención y SHA-256; si sale de un documento, también la página.
2. Lo que no se pudo obtener se declara **no disponible**. Nunca equivale a «sin alerta».
3. Los originales no se modifican. Una versión nueva se guarda junto a la anterior.
4. Las cifras las calcula el programa, no el modelo de lenguaje.

## II. Neutralidad
1. Las mismas reglas se aplican a todos. Está prohibido excluir o señalar por nombre a una entidad, empresa, persona o partido.
2. Una alerta es una **pregunta que merece respuesta**, no una acusación. No se escribe «corrupto», «delito» ni «culpable» como conclusión.
3. Cada regla publica su norma, sus umbrales, sus explicaciones inocentes y cómo verificarla.
4. Una regla nace «experimental» y solo pasa a «validada» con precisión medida sobre casos revisados a mano.
5. Se compara entre pares (mismo método y categoría), para no castigar a una entidad por su tamaño.

## III. Personas
1. Solo se guarda lo necesario (Ley 29733). Los documentos de identidad se guardan seudonimizados y no se muestran.
2. Una coincidencia de nombre no prueba identidad ni parentesco.
3. Ningún mensaje sale en nombre de alguien sin su aprobación expresa de ese texto y ese destinatario.

## IV. Acceso responsable
1. Orden: descarga masiva oficial, API, HTTP, navegador del usuario, solicitud de información.
2. El programa se identifica, limita su ritmo y respeta los bloqueos. No resuelve captchas, no rota identidades ni direcciones.
3. Ante un bloqueo se detiene y explica el siguiente paso.

## V. Arquitectura
1. Las dependencias apuntan hacia adentro: `cli → infra → aplicacion → dominio`. El dominio no conoce red, disco ni base de datos.
2. Añadir una regla es añadir archivos en `reglas/`, sin tocar el núcleo. Añadir una fuente es implementar una interfaz.
3. El lenguaje se elige por el resultado medido, no por lo rápido que se escribe.

## VI. Eficiencia
1. Se procesa en flujo: la memoria no crece con el tamaño del archivo.
2. No se descarga ni se recalcula lo que no cambió.
3. Una optimización se acepta con una medición antes y después.
4. Las respuestas al agente son breves y paginadas; el detalle se pide aparte.

## VII. Calidad
1. Cada regla tiene casos que deben alertar y casos que no.
2. Las pruebas no usan red.
3. Un límite conocido se documenta donde el usuario lo va a leer.
