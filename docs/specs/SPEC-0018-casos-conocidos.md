# SPEC-0018: probar las reglas contra casos ya documentados

Estado: hecha · 2027-01-01 · Origen: pedido del dueño («ver noticias de casos denunciados y si el algoritmo es capaz de detectarlos»)

Nació como SPEC-0017 y cambió de número porque otra spec con ese número llegó antes a `main`. Las muestras, sus semillas y los mensajes de commit conservan «0017».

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

## Dos candidatas
Salen de los casos de diseño. Ninguna pasó la medida. Ninguna nombra entidades ni proveedores.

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
- `sin-proceso-habitual`: en pie en **13 de 25** (52 %, IC95 33–70 %). No pasa y queda en [candidatas](../candidatas/sin-proceso-habitual/). Detecta su caso de diseño, el seguro médico del Congreso, pero la mitad de lo demás son temas sin objeto.

### Segunda medida, fijada antes de revisar
La v2 de `directa-inusual` quita lo que explicaba 7 de los 14 fallos: supervisiones, emergencias escritas de otro modo, compras excepcionales y las que ordena una ley. Se mide con 50 alertas nuevas (semilla `spec0017-directa-2`), sin las vistas al diseñar ni las 50 de la v1. Mismo criterio y misma decisión. Es el último intento de esta spec: si no pasa, queda como candidata.

### Resultado de la segunda muestra
`directa-inusual` v2: en pie en **36 de 50** (72 %, IC95 58–83 %). No pasa y queda en [candidatas](../candidatas/directa-inusual-v2/). Las causas ya son otras: rellenos sanitarios posiblemente únicos en la zona, decretos de urgencia, calendarios electorales forzados.

## Lo que enseñó un caso ciego: `fraccionamiento-persona`
Una municipalidad dio a la misma persona 23 órdenes en un mes por S/ 190 125, 4,6 veces el tope, para alquilar sonido, estrados, sillas y baños. `fraccionamiento` no lo ve: en servicios solo mira empresas (RUC 20), para no confundir los honorarios mensuales de una persona con una compra partida. La candidata cubre ese hueco solo para los servicios que consisten en poner o llevar un bien, con la lista `servicios_sobre_bienes` ya usada por `fraccionamiento-repartido`. No cuenta honorarios ni alquiler de inmuebles.

**Medida, fijada antes de revisar:** 50 alertas al azar (semilla `spec0017-persona-1`), sin las 30 del diseño ni las del caso que la inspiró. La pregunta está en pie si las descripciones muestran el mismo servicio, o partes de una misma necesidad, sin explicación a la vista (emergencia, pago de un contrato previo, honorarios). En la duda, no. **Entra si se sostiene en el 80 % o más.**

### Resultado
En pie en **44 de 50** (88 %, IC95 76–94 %). **Entra** como experimental: 324 alertas en 98 entidades. Los seis fallos son vuelos para pacientes en emergencia (4), traslados aéreos que parecen pasajes y servicios fluviales distintos. Cuatro de las 44 eran discutibles; sin ellas serían 40 de 50, justo en el umbral.

El sello guarda la huella de la lista, no los casos: nombrarían a personas. Se comprueba sobre el commit `296fd7f`, con la base local y la lista de alertas vistas al diseñar, que no se publica. Después del sello solo cambiaron la ficha, que ahora cita esta medida, y el número de spec en un comentario del SQL.

## Resultado del banco
16 casos, en [`casos/casos.json`](../../casos/casos.json). «Antes» son las diez reglas que había al empezar.

| Casos | Visibles en los datos | Antes | Ahora |
|---|---|---|---|
| Ciegos (11) | 5 | 1 | 1, más el de Ate, que ya no es ciego |
| De diseño (5) | 4, tres de ellos en parte | 0 | 0 |

- **Detectado a ciegas:** los expedientes técnicos de Balsapuerto, con `fraccionamiento`.
- **Se escapan aunque están en los datos:** Monsefú (40 días, a caballo entre dos meses), el control interno de Arequipa (cuatro órdenes de febrero a noviembre a una persona) y los adicionales de SEAL (24,4 %, bajo el límite legal: el defecto es de trámite).
- **No están en los datos:** puntajes, ofertas perdedoras, conformidades, entregas. Ninguna regla los verá sin leer documentos (SPEC-0001).
- El seguro médico del Congreso y el internet de Loreto solo los ven las dos candidatas que no pasaron. Se corren a mano: `scripts/casos.py directa-inusual-v2 sin-proceso-habitual`.

**Límites.** Cinco casos visibles no estiman una sensibilidad. Cuatro páginas de gob.pe no se pudieron leer directamente (rechazan lecturas automáticas): se citan por el resumen del buscador y el banco lo dice (`fuente_leida`). `socios-comunes` no cabe en memoria con `corrup sql`, y `scripts/casos.py` lo avisa. Su tabla de alertas guardada, de una versión anterior, no tenía ninguno de los casos.

**Lo que enseña para la próxima regla:** dos de los tres que se escapan son la misma compra partida fuera de la ventana de un mes. Monsefú y Arequipa pasan a ser casos de diseño de esa regla; hará falta buscar otros ciegos.

## Criterios de aceptación
- [x] CA-1. Las muestras se sellan en un commit anterior a su revisión.
- [x] CA-2. `scripts/casos.py` dice por cada caso si se detecta, se escapa o no es visible.
- [x] CA-3. Cada regla que entra tiene pruebas de lo que alerta y de lo que no.

## Repetición con las 13 reglas (2027-01-01)
Siguen siendo 1 de 5 a ciegas. `fraccionamiento-anual` **no ve Monsefú**, aunque ese caso la inspiró: la v1 sí lo veía, pero la v2 descarta las órdenes que nombran un mes anterior al de su emisión, y dos de las tres compras de combustible dicen «periodo enero» y «periodo febrero» con emisión en febrero y marzo ([SPEC-0020](SPEC-0020-partida-en-el-anio.md)). Arequipa también sigue escapando.

La fecha del caso se amplió hasta abril, porque una alerta anual lleva la fecha de su última orden; con eso, la v1 cuenta como detección. Para medir de verdad hacen falta casos nuevos.

## Cinco casos nuevos (2027-01-01)
Salen de informes de control citados por la prensa. Dónde debía aparecer cada uno se escribió antes de mirar las alertas. Con ellos, los casos ciegos son 16, 8 de ellos visibles, y se detecta **1 de 8**. De los tres visibles nuevos, ninguno:

| Caso | Por qué se escapa |
|---|---|
| Chiclayo 2025: impresiones, señalización, videos | Las compras están: 29 órdenes de impresión por S/ 315 252 a 20 proveedores, de febrero a diciembre. Las reglas de reparto miran un mes o 30 días, y la anual, un solo proveedor. La entidad tiene 8 alertas en 2025 por otros temas (asfalto, repuestos, mobiliario); la noticia no permite saber si alguna es de las 17 |
| Té Verde 2024, Huánuco: profesionales contratados por separado | Los técnicos de campo se contratan por tandas: 9 personas a S/ 7 110 el 13 de marzo, 10 a S/ 10 800 el 30 y 31 de julio, 10 a S/ 2 700 el 29 de noviembre. La noticia no dice el año; en la base el proyecto solo aparece en 2024. Las reglas descartan los servicios de personas para no confundir honorarios mensuales con una compra partida |
| Miraflores: postores vinculados | Ninguna pareja de ofertantes de las siete obras de 2024 comparte socio en la lista vigente, y más de un tercio de los ofertantes no figura en ella. El parentesco no está en los datos |

Los otros dos no son visibles: las bases de El Paraíso no son datos abiertos, y la obra de Pillco Marca no está entre los procesos descargados.

**Lo que enseña:** Té Verde tiene una forma precisa que hoy nadie mira, varias personas contratadas el mismo día y por el mismo monto para el mismo trabajo. Se exploró después y no da una regla: es la forma normal de contratar personal en casi todo el Estado ([SPEC-0025](SPEC-0025-socios-comunes-y-tandas.md)). Repartir entre muchos proveedores durante el año es más difícil: 20 imprentas pueden ser 20 necesidades.

## Fuera de alcance
El recorte del presupuesto contra la anemia. No es una compra, sino una decisión de gasto: necesita una fuente de presupuesto (SPEC-0004) y preguntas de otro tipo.

## Un caso propuesto por el usuario (2027-01-01)
Los helicópteros del Ejército (`ejercito-helicopteros-2023`, el caso 22). Es de diseño, no ciego: sirvió para elegir fuentes. Ninguna regla lo detecta ([SPEC-0027](SPEC-0027-comites-directas-y-tres-pistas.md)).
