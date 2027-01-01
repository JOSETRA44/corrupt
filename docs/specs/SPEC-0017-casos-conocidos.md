# SPEC-0017: probar las reglas contra casos ya documentados

Estado: en curso · 2027-01-01 · Origen: pedido del dueño («ver noticias de casos denunciados y si el algoritmo es capaz de detectarlos»)

## Problema
Hasta hoy solo se medía la **precisión**: de lo que una regla señala, cuánto se sostiene. Nadie había preguntado lo contrario: de los casos que la Contraloría o la prensa ya documentaron, ¿cuántos habría señalado `corrup`? Además, casi todo el trabajo reciente trata una sola trampa, el fraccionamiento.

## Resultado esperado
Un banco de casos con su fuente y una orden que dice, por cada uno, si alguna regla lo ve, si se le escapa o si los datos no alcanzan para verlo.

## Reglas del banco
- Solo entran casos con un informe de control o con documentos citados por la prensa. **Un rumor no entra.**
- Estar en el banco no prueba un delito: casi todos son hallazgos presuntos. Cada caso dice quién lo afirma.
- No se nombra a personas ni a proveedores.
- Cada caso se marca `diseno` (sirvió para idear una regla) o `ciego` (se buscó después de idearlas). **Acertar un caso de diseño no demuestra nada.**
- Que aparezca una alerta cuenta solo si trata de los mismos hechos: misma entidad, mismas fechas y mismas órdenes o proceso.

## Dos reglas nuevas
Salen de los casos de diseño. Ninguna nombra entidades ni proveedores.

- **`directa-inusual`**: contratación directa de un millón de soles o más en algo que otras 10 entidades o más compran con concurso al menos el 80 % de las veces.
- **`sin-proceso-habitual`**: la entidad declaró «sin proceso de selección previo» la misma compra al mismo proveedor en dos años o más, por 500 000 soles o más en total.

## Medida, fijada antes de revisar
- `directa-inusual`: 50 alertas al azar (semilla `spec0017-directa-1`), sin las que se vieron al diseñar.
- `sin-proceso-habitual`: todas las del tramo de 500 000 a 1 000 000 de soles. Ese tramo no se miró al diseñar; el de más de un millón sí, y no cuenta.

La pregunta **está en pie** si se cumplen las dos:
1. El registro dice qué se compró y es algo que varios proveedores pueden ofrecer.
2. El propio registro no muestra una explicación suficiente: otra entidad pública, servicio regulado, marca o proveedor único, desastre o emergencia declarada, norma que lo excluye.

En la duda, no está en pie. Solo se miran los datos abiertos, no la resolución que aprobó la compra.

**Decisión:** la regla entra si la pregunta está en pie en el 80 % o más. Si no, queda como candidata y se publica el resultado.

### Resultado de la primera muestra
- `directa-inusual` v1: en pie en **36 de 50** (72 %, IC95 58–83 %). No pasa.
- `sin-proceso-habitual`: en pie en **13 de 25** (52 %, IC95 34–70 %). No pasa y queda en [candidatas](../candidatas/sin-proceso-habitual/). Detecta su caso de diseño, el seguro médico del Congreso, pero la mitad de lo demás son temas sin objeto.

### Segunda medida, fijada antes de revisar
La v2 de `directa-inusual` quita lo que explicaba 7 de los 14 fallos: supervisiones, emergencias escritas de otro modo, compras excepcionales y las que ordena una ley. Se mide con 50 alertas nuevas (semilla `spec0017-directa-2`), sin las vistas al diseñar ni las 50 de la v1. Mismo criterio y misma decisión. Es el último intento de esta spec: si no pasa, queda como candidata.

### Resultado de la segunda muestra
`directa-inusual` v2: en pie en **36 de 50** (72 %, IC95 58–83 %). No pasa y queda en [candidatas](../candidatas/directa-inusual-v2/). Las causas ya son otras: rellenos sanitarios posiblemente únicos en la zona, decretos de urgencia, calendarios electorales forzados.

## Lo que enseñó un caso ciego: `fraccionamiento-persona`
Una municipalidad dio a la misma persona 23 órdenes en un mes por S/ 190 125, 4,6 veces el tope, para alquilar sonido, estrados, sillas y baños. `fraccionamiento` no lo ve: en servicios solo mira empresas (RUC 20), para no confundir los honorarios mensuales de una persona con una compra partida. La candidata cubre ese hueco solo para los servicios que consisten en poner o llevar un bien, con la lista `servicios_sobre_bienes` ya usada por `fraccionamiento-repartido`. No cuenta honorarios ni alquiler de inmuebles.

**Medida, fijada antes de revisar:** 50 alertas al azar (semilla `spec0017-persona-1`), sin las 30 del diseño ni las del caso que la inspiró. La pregunta está en pie si las descripciones muestran el mismo servicio, o partes de una misma necesidad, sin explicación a la vista (emergencia, pago de un contrato previo, honorarios). En la duda, no. **Entra si se sostiene en el 80 % o más.**

## Criterios de aceptación
- [ ] CA-1. Las muestras se sellan en un commit anterior a su revisión.
- [ ] CA-2. `scripts/casos.py` dice por cada caso si se detecta, se escapa o no es visible.
- [ ] CA-3. Cada regla que entra tiene pruebas de lo que alerta y de lo que no.

## Fuera de alcance
El recorte del presupuesto contra la anemia. No es una compra, sino una decisión de gasto: necesita una fuente de presupuesto (SPEC-0004) y preguntas de otro tipo.
