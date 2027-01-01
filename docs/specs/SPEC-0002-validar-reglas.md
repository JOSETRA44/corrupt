# SPEC-0002: medir la precisión de cada regla

Estado: aprobada como criterio en la Constitución (II.4); en curso (fases 1, 2 y 3 hechas; la v3 no pasó) · 2026-12-31

## Problema
Las ocho reglas son experimentales. Sin una medida, nadie puede saber cuánto confiar en una alerta.

## Criterios de aceptación
- [ ] CA-1. Cada regla tiene al menos 30 casos al azar revisados con documentos, con su semilla anotada en [`validacion.md`](../validacion.md).
- [ ] CA-2. Se publica la precisión con su intervalo del 95 %, no solo el porcentaje.
- [ ] CA-3. Se mide también **lo que la regla no ve**, sobre casos al azar que no alertaron. Hecho para `fraccionamiento` ([fase 2](#fase-2)).
- [ ] CA-4. La ficha muestra la medida, y la regla pasa a `validada` o se corrige.
- [ ] CA-5. Un cambio de versión invalida la medida anterior.

## Avance
| Regla | Casos | Nota |
|---|---|---|
| `postor-unico` | 8 | Acierta, pero pierde muchos. Espera a SPEC-0001 |
| `monto-crece` | 8 (v1) | v2 sin medir: en este equipo no hay OECE (403). Muestra fijada y lista para ejecutar ([fase 4](#fase-4)) |
| `socios-comunes` | 1 | Espera a SPEC-0001 |
| `fraccionamiento` | 47 alertas y 50 celdas | v2: la afirmación se sostiene en 38 de 40 (IC95 83–99 %), pero ve ~53 % (IC95 43–65 %) de las celdas con pregunta. Ver [fase 1](#fase-1) y [fase 2](#fase-2) |
| Las otras cuatro | 0 | `proveedor-sancionado` (DT-014) y `proveedor-nuevo` (DT-015) pasaron a v2 por su texto. Tenían 0 casos revisados: no se invalida ninguna medida (CA-5) |

## Pistas
- `scripts/validar.py regla <id> 30` reúne los pasajes; decidir le toca a quien revisa.
- `scripts/medir.py` saca muestras selladas y calcula la precisión sin el binario ni el OECE (fase 1).
- `fraccionamiento` no tiene documentos enlazados. Hay que leer las descripciones de las órdenes y, para confirmar, pedir los requerimientos.
- Otra vía es contrastar con informes de control ya publicados por la Contraloría.
- Se mide si el dato es cierto. Que haya irregularidad es otra pregunta y no la responde `corrup`.

## Pregunta para el dueño
¿Qué precisión mínima exige «validada»? La Constitución pide medirla, pero no fija el número. Mientras no se decida, ninguna regla cambia de madurez por esta spec.

<a id="fase-1"></a>
## Fase 1: `fraccionamiento` (2026-12-31)

### Por qué esta y no SPEC-0001
`estado.md` pone primero SPEC-0001, pero desde este equipo no se puede cerrar:
- SPEC-0001 necesita el OECE para saber qué reportes bajar, y el OECE rechaza este entorno (`HTTP/1.1 403 Forbidden` a un solo `HEAD` de `…/seace_v3/sha/2025/03/`, 2026-12-31) y también a GitHub Actions ([fuentes](../fuentes.md)). No se insistió.
- CA-2 de SPEC-0001 exige bajar 30 reportes del SEACE, que ya rechazó al programa ([incidente](../incidentes/2026-12-30-seace-rechaza-descargas.md)).

`fraccionamiento` solo usa las órdenes de CONOSCE, que responden (`HTTP/1.1 200 OK` al mismo `HEAD`). Es la regla de más alertas (25 369 de unas 60 600, el 42 %) y no depende de las «ofertas» del OECE (OBS-0001). Medirla es lo de más valor que se puede terminar hoy.

### Qué mostró la exploración
Se miró solo la **mitad de ajuste** (definida abajo) de marzo de 2025: 30 alertas al azar (orden `md5('explorar1' || detalle)`) y el recuento de temas. La v1 toma como tema «las dos primeras palabras con contenido». En muchas órdenes esas palabras no son el objeto:

| Lo que la v1 tomó como tema | Lo que dice la orden | Por qué falla |
|---|---|---|
| el lugar o la unidad: «hospital nacional», «local asistencial» | «material médico **para** el hospital…» | El objeto es vago, la regla lo sabe (prueba `20H`), pero el destino se cuela como tema |
| «objeto presente» | «la presente orden tiene por objeto la adquisición de **agregados**» | Fórmula de trámite delante del objeto: junta bienes distintos |
| «anexo meta», «oficio …» | «ANEXO 5 N° 2017***META 197***ALQUILER DE AVIONETA» | Códigos de documento delante del objeto |
| «cumplimiento metas», «contratados» | «cumplimiento de metas programadas», «otros servicios contratados» | No dice qué se compró |
| «energía eléctrica», «agua potable» | recibos mensuales de servicios públicos | No hay concurso posible; `descarta` solo cubría «suministro de energía» |
| «actualización resolución», «reconocimiento deuda» | «actualización de orden de compra N°…» | No son compras nuevas |

En esa mitad no hubo órdenes repetidas dentro de un grupo: `DISTINCT` ya las quita.

Además, el `id` de alerta (`md5(regla|ocid|entidad|sujeto|fecha)`) se repite cuando un par entidad–proveedor tiene dos temas con la misma última fecha: 873 alertas y 849 `id` en ese mes. Sortear por `id`, como hace `validar.py`, sesga la muestra. El instrumento usa otra clave. Se corrigió después (DT-012): ahora el `id` incluye el detalle.

### Qué cambia (v2)
Solo cómo se lee el objeto y qué se descarta; los umbrales siguen igual.
1. Se quitan las referencias de trámite con su código («OFICIO N° 42-2025-…», «ANEXO 5», «RJ 009-2025»), la puntuación y las palabras con dígitos.
2. El objeto termina donde empieza el destino: «PARA», «USUARIO», «DESTINADO», «SEGÚN», «MARCA», «PROCEDENCIA», «CORRESPONDIENTE», «A FAVOR».
3. Se suman palabras de trámite a las genéricas: OBJETO, PRESENTE, TIENE, ANEXO, META(S), CUMPLIMIENTO, PROGRAMADA(S), OFICIO, NOTA, CONTRATADO(S).
4. `descarta` añade los recibos de agua, luz y alcantarillado, las actualizaciones de órdenes y los reconocimientos de deuda.

Ninguna palabra nombra a una entidad, empresa o persona (Constitución II.1).

### Protocolo
Adapta el de muestra sellada y revisión a ciegas en cuatro casillas al método del repositorio.
- **Mitades.** Cada celda entidad × proveedor × mes cae para siempre en una mitad: ajuste si el primer carácter de `md5('corrup-particion|' || entidad_id || '|' || sujeto_id || '|' || MM/AAAA)` es menor que `8`; si no, prueba. **Ajustar solo mira la mitad de ajuste; medir solo usa la de prueba.**
- **Universo.** Las alertas de cada versión en la mitad de prueba, con las órdenes de enero de 2024 a noviembre de 2026 bajadas de CONOSCE.
- **Muestra.** 40 alertas por versión, ordenadas por `md5(semilla || '|' || clave)`, con semilla **`spec0002-fraccionamiento-1`**. La clave junta entidad, proveedor, objeto, mes y las órdenes del grupo. Un caso igual en las dos versiones se revisa una vez.
- **Sello.** `medir.py sellar` escribe la hoja ciega (casos barajados y sin versión), la llave aparte y el SHA-256 de ambas y de los archivos de cada regla. El sello se publica antes de revisar. La llave no se abre hasta terminar.
- **Cajas.** Quien revisa lee las órdenes del grupo y elige una:
  1. **Dato incorrecto.** Las órdenes no sostienen las cifras: se repiten, faltan, o el monto o la fecha no cuadran.
  2. **Regla mal aplicada.** No son una misma necesidad (bienes o servicios distintos unidos por palabras de trámite, de lugar o de destino; estudios o proyectos distintos), la descripción no deja saber qué se compró, o no son compras nuevas (recibos de servicios públicos, actualizaciones, reconocimientos de deuda, pagos que citan una orden, contrato o concurso previos).
  3. **Explicación inocente visible.** Es una misma necesidad y el propio registro muestra una explicación: atención individual a pacientes o beneficiarios identificados, o emergencia o desabastecimiento declarados.
  4. **Pregunta en pie.** Es una misma necesidad y el registro no muestra ninguna explicación.

  «Misma necesidad» es el mismo tipo de bien o servicio, o el mismo proyecto o requerimiento citado. Cambiar la cantidad, la marca o el área usuaria no la rompe.
- **Medidas.** *Afirmación sostenida*, cajas 3 + 4 sobre n: lo que la regla dice («N órdenes de lo mismo, al mismo proveedor, en el mes, suman más que el tope») es cierto. *Pregunta en pie*, caja 4 sobre n. Ambas con su intervalo exacto (Clopper-Pearson) del 95 %. Para el costo, se cuenta cuántas *preguntas en pie* de la muestra de una versión siguen teniendo alerta de la otra en la misma celda.
- **Decisión fijada de antemano.** La v2 queda si su afirmación sostenida supera a la de la v1 y mantiene alerta en al menos el 80 % de las preguntas en pie de la muestra de la v1. Si no, se vuelve a la v1 y el resultado se publica igual.

### Criterios de aceptación de la fase
- [x] F1-1. `scripts/medir.py` reproduce la regla del binario: mismo SQL, mismos parámetros y el mismo total de alertas que `corrup analizar` sobre los mismos meses.
- [x] F1-2. El sello (semilla, versiones con su SHA-256, población y huellas de hoja y llave) se publica en un commit **anterior** al de los resultados.
- [x] F1-3. Al menos 30 casos revisados por versión, con la precisión y su intervalo.
- [x] F1-4. Una prueba en `crates/infra/tests/reglas.rs` falla con la v1 y pasa con la v2: tema tomado del destino, fórmula de trámite, códigos de documento y recibos de servicios públicos no alertan; el caso que sí debe alertar sigue alertando.
- [x] F1-5. Total de alertas antes y después, con los mismos meses, y tres casos leídos.
- [x] F1-6. La ficha muestra la medida de la versión vigente.

### Fuera de alcance
- **Pedir los requerimientos** a las entidades para confirmar: sería enviar solicitudes, y eso exige aprobación (Constitución III.3).
- **CA-3 completo**, es decir, casos al azar que no alertaron con ninguna versión. Aquí solo se mide lo que una versión pierde frente a la otra.
- Pasar a `validada`: falta la decisión del dueño sobre el umbral.
- Corregir la colisión de `id` en el núcleo: cambia los `id` de todas las reglas y las muestras ya publicadas. Se pagó después, como DT-012; el alcance de lo que invalida está en [validación](../validacion.md) y en el CHANGELOG.
- DT-007 (topes anteriores a la Ley 32069) y DT-011 (UIT de 2027). Ambas cerradas el 2026-12-31. DT-007 sin cambio: los topes de 8 UIT, 25 % y 15 % son los mismos en el TUO de la Ley 30225 y en la Ley 32069, así que la medida de la fase 1 vale igual para 2024 y 2025.
- Las otras siete reglas.

### Límites de esta medición
- La primera revisión la hace un agente, con la hoja ciega y estas cajas, leyendo solo las descripciones de CONOSCE. La hoja no dice qué versión señaló cada caso, pero quien revisa conoce la lógica de ambas. Conviene que una persona repita al menos 20 casos para medir el acuerdo.
- Se mide si la afirmación de la regla se sostiene con el registro público, no si hubo una irregularidad.

### Evidencia
**Datos.** Órdenes de CONOSCE de enero de 2024 a noviembre de 2026: 35 archivos, 1 436 271 077 bytes, 10 893 300 órdenes, bajados uno a uno el 2026-12-31 con URL y SHA-256 en el manifiesto local. Las filas de cada Parquet coinciden con las del XLSX; ninguna fecha ni monto vacío. Noviembre de 2026 solo trae 7 826 órdenes: así está publicado hoy.

**F1-1, el instrumento reproduce al binario.** Con esos meses, `medir.py` da **25 369 alertas de la v1, la misma cifra** que `corrup analizar` en [estado](../estado.md) (2026-12-30). La prueba nueva, ejecutada por el binario en GitHub Actions contra la v1, señaló `{20I, 20J, 20K, 20L, 20M, 20N}`, el mismo conjunto que `medir.py` había predicho con esos `INSERT`.

**F1-4, la prueba falla sin el cambio.** [Ejecución 52902000012](https://github.com/JOSETRA44/corrupt/actions/runs/52902000012) (commit `203c70f`, solo la prueba): `fraccionamiento_lee_el_objeto_y_no_el_tramite ... FAILED`, `left: {"PE-RUC-20I", "PE-RUC-20J", "PE-RUC-20K", "PE-RUC-20L", "PE-RUC-20M", "PE-RUC-20N"}`, `right: {"PE-RUC-20N"}`; 11 pasan y 1 falla. [Ejecución 52902673932](https://github.com/JOSETRA44/corrupt/actions/runs/52902673932) (commit `a34c54c`, con la v2): `cargo test --release --workspace --locked` y `cargo clippy … -D warnings` en verde.

**F1-2, sello antes de revisar.** Commit `0f1baf4`, [`fraccionamiento-spec0002-fraccionamiento-1.sello.json`](../muestras/fraccionamiento-spec0002-fraccionamiento-1.sello.json): huellas de hoja, llave y archivos de cada versión. Al abrir, `medir.py abrir` comprobó que la llave coincide con el sello.

**F1-3, medida.** 47 casos distintos revisados (33 los señalan ambas versiones). Resultado sin nombres: [`…resultado.json`](../muestras/fraccionamiento-spec0002-fraccionamiento-1.resultado.json).

| | v1 | v2 |
|---|---|---|
| Alertas, 2024-01 a 2026-11 | 25 369 | 23 104 (−8,9 %) |
| Dato incorrecto | 1 | 1 |
| Regla mal aplicada | 6 | 1 |
| Explicación inocente visible | 0 | 0 |
| Pregunta en pie | 33 | 38 |
| **Afirmación sostenida (IC95 exacto)** | **33/40 = 82 % (67–93 %)** | **38/40 = 95 % (83–99 %)** |
| Alerta en la celda de las preguntas en pie de la otra muestra | 37 de 38 | **33 de 33** |

Los intervalos se solapan: con 40 casos por versión, la mejora no se demuestra solo con ellos. La comparación pareada sí es clara: de los 7 errores de la muestra de la v1, la v2 deja de alertar 5 (recibos de luz, «cumplimiento de metas», «suministro y material para el funcionamiento», un informe sin objeto y la fórmula de trámite delante de bienes distintos) y no deja de alertar ninguna de sus 33 preguntas en pie. Si la v2 no distinguiera, cada una de esas 5 caídas sería igual de probable entre aciertos y errores: p = 0,5⁵ ≈ 0,03 (prueba de signos, una cola).

**Decisión, según la regla fijada.** La v2 supera a la v1 (95 % frente a 82 %) y mantiene el 100 % de sus preguntas en pie: **la v2 queda.**

**Lo que sigue fallando en la v2.** (1) Compras por la plataforma de la central de compras («pasajes aéreos plataforma de …»): son derivadas y `descarta` no las ve. (2) Un mismo pedido repetido tres veces con el mismo monto en días seguidos: sin las repeticiones, la suma no pasa el tope. La regla no detecta repeticiones con número distinto.

**F1-5, tres casos leídos** (sin nombres). C014: 32 órdenes de sillas giratorias el mismo día para distintas unidades de una entidad, S/ 120 537 en total; pregunta en pie en ambas versiones. C031: tres recibos de energía eléctrica de la distribuidora; la v1 alerta, la v2 no. C028: ocho órdenes que empiezan con «la presente orden tiene por objeto…» para protección personal, un winche, herramientas, una balanza y señalización de proyectos distintos; la v1 los une como «objeto presente», la v2 no.

**Lo que esta medida no dice.** Revisó un agente, con la hoja ciega y las cajas de arriba, sin requerimientos ni PAC. Las cajas son estrictas: «explicación inocente» exige pacientes identificados o emergencia declarada, y nadie la encontró. Por eso «afirmación sostenida» y «pregunta en pie» coinciden aquí. Un 95 % significa que lo que la regla afirma de las órdenes se sostiene, **no** que haya un 95 % de fraccionamientos. Falta que una persona repita al menos 20 casos para medir el acuerdo, y falta CA-3 completo.

<a id="fase-2"></a>
## Fase 2: lo que `fraccionamiento` no ve (CA-3, 2026-12-31)

### Por qué esto y no tapar los huecos de la v2
Los dos huecos que dejó la fase 1 (compras por la plataforma de la central de compras y pedidos repetidos con otro número) salieron una vez cada uno en 40 alertas. Taparlos llevaría la precisión de ~95 % a ~97–100 %, una diferencia que con 40 casos no se distingue. En cambio, lo que la regla **no ve** nunca se midió, y es la lección de `postor-unico` (regla de medición 3): acertaba 8 de 8 y aun así se le escapaba la mayoría.

El tamaño lo justifica. En la mitad de prueba hay **34 453 celdas candidatas**: entidad × proveedor × objeto × mes con al menos 3 órdenes menores que juntas superan el tope (el filtro `candidato` de la regla, igual en v1 y v2). La v2 alerta en 9 546. **Ninguna versión alerta en 23 344.** Contar celdas no exige mirar su contenido; no se miró nada más.

### Qué se mide
La proporción de celdas sin alerta en las que, aun así, hay una pregunta en pie. De ahí sale una estimación de la sensibilidad: celdas con pregunta que la regla ve, entre todas las que la tienen.

### Protocolo
- **Universo.** Las 23 344 celdas candidatas de la mitad de prueba sin alerta de la v1 ni de la v2. La mitad de ajuste sigue siendo la única que se puede usar para ajustar una v3.
- **Muestra.** 40 celdas ordenadas por `md5(semilla || '|' || clave)` con semilla **`spec0002-fraccionamiento-ca3-1`**.
- **Señuelos.** 10 celdas con alerta de la v2, también de la mitad de prueba y fuera de las 47 ya revisadas. Se mezclan en la misma hoja y se muestran igual: todas las órdenes menores de la celda, ordenadas por descripción, sin el tema ni la afirmación de la regla. Sirven para que la hoja no delate qué es control, y como comprobación de que quien revisa encuentra la pregunta cuando existe.
- **Sello.** El mismo de la fase 1: hoja ciega, llave aparte y huellas publicadas antes de revisar.
- **Cajas, a nivel de celda.**
  1. **Dato incorrecto.** Las órdenes no permiten juzgar: se repiten o los montos no cuadran.
  2. **Sin pregunta.** No hay al menos 3 órdenes de una misma necesidad que sean compras nuevas y juntas superen el tope: son necesidades distintas, la descripción no dice qué se compró, o son recibos, actualizaciones o pagos de algo previo.
  3. **Explicación inocente visible.** Hay esas 3 o más órdenes, pero el registro muestra pacientes identificados o una emergencia o desabastecimiento declarados.
  4. **Pregunta en pie.** Hay esas 3 o más órdenes y el registro no muestra explicación.

  «Misma necesidad» se define igual que en la fase 1.
- **Medidas.** *Escapes*: caja 4 entre los 40 controles, con su intervalo exacto. *Sensibilidad estimada*: V / (V + E), con V = 9 546 × 0,95 celdas vistas con pregunta (precisión de la v2 en la fase 1) y E = escapes × 23 344. El intervalo sale de los extremos del de escapes; no propaga la incertidumbre de la precisión, y se dice. *Señuelos*: cuántos de los 10 caen en la caja 4.
- **Para qué sirve después.** Las notas de los escapes describen patrones, sin nombres. Una v3 debe redescubrirlos en la mitad de ajuste: no se ajusta con estos casos.

### Criterios de aceptación de la fase
- [x] F2-1. El sello (semilla, universo, versiones con su SHA-256 y huellas de hoja y llave) se publica en un commit anterior al del resultado.
- [x] F2-2. Ningún control tiene alerta de la v1 ni de la v2, y todos los señuelos tienen alerta de la v2. Lo comprueba `medir.py` al sellar y aborta si falla.
- [x] F2-3. 40 controles y 10 señuelos revisados, con los escapes y su intervalo, y la sensibilidad estimada con el suyo.
- [x] F2-4. La ficha de la regla y `estado.md` muestran lo que la regla no ve.

### Fuera de alcance
- Cambiar la regla. Si los escapes muestran un patrón grande, se abre una v3 con su propia medida.
- Las celdas que el filtro `candidato` ya excluye: servicios de personas naturales, otras monedas y órdenes por encima del tope. Ahí la regla no opina por diseño.
- Lo que no está en CONOSCE: órdenes no registradas y necesidades repartidas entre proveedores distintos.

### Evidencia
**F2-1, sello antes de revisar.** Commit `6f36d34`, [`…ca3-1.sello.json`](../muestras/fraccionamiento-spec0002-fraccionamiento-ca3-1.sello.json). Resultado: [`…ca3-1.resultado.json`](../muestras/fraccionamiento-spec0002-fraccionamiento-ca3-1.resultado.json). El SHA-256 de la v2 difiere del de la fase 1 porque la ficha ganó una línea de `limites`; el SQL no cambió (`git diff 0f1baf4 HEAD -- reglas/fraccionamiento.sql` vacío).

**F2-2.** `medir.py sellar-celdas` comprobó que el filtro `candidato` es el mismo en v1 y v2, que ninguno de los 40 controles tiene alerta y que los 10 señuelos sí la tienen. Excluyó las 47 celdas revisadas en la fase 1.

**F2-3, medida.**

| | Casos | Pregunta en pie | IC95 exacto | Explicación inocente | Sin pregunta |
|---|---|---|---|---|---|
| Controles (sin alerta) | 40 | **14 (35 %)** | 21–52 % | 0 | 26 |
| Señuelos (con alerta de la v2) | 10 | 6 | 26–88 % | 2 | 2 |

- **Escapes estimados** en la mitad de prueba: 0,35 × 23 344 ≈ **8 170 celdas** (4 809–12 069).
- **Sensibilidad estimada de la v2: 53 %** (43–65 %): de las celdas con una pregunta en pie, la regla ve más o menos la mitad. El intervalo no incluye la incertidumbre de la precisión (0,95; IC 83–99 %); con ella sería algo más ancho.
- **Señuelos.** La afirmación se sostiene en 8 de 10, coherente con la fase 1. Los dos que no se sostienen son patrones nuevos de la v2: pagos de adquisiciones anteriores («cert. para pago … en cumplimiento a …») y descripciones que solo traen códigos y unidades.

**Por qué se escapan.** Patrones de las 14 notas, sin nombres y para redescubrir en la mitad de ajuste:
1. **Variantes de la misma necesidad con temas distintos** (9): singular y plural («equipo» y «equipos de protección»), sinónimos («vestuario», «vestuario de seguridad», «indumentaria»), seguros distintos del mismo parque de vehículos, repuestos y dispositivos con nombres distintos, medicamentos de la misma familia, mantenimiento de varios establecimientos con distintos nombres de obra.
2. **Bienes o servicios distintos para la misma obra o proyecto** (4): la regla agrupa por tema, nunca por obra. Ejemplos: seis servicios para una misma obra, que suman cuatro veces el tope; siete órdenes de materiales para un mismo proyecto.
3. **Iniciales o códigos sin cifras delante del objeto** (1): «MCAB-», «MCABR-» y «MCABRE-» parten en tres temas el mismo guante.

**Lo que esta medida no dice.** Revisó un agente con la hoja ciega, leyendo solo las descripciones (en K029 consultó la descripción completa en la copia local, porque la hoja la cortaba). Los controles y los señuelos se mostraron igual, pero una celda que agrupa bien un mismo tema se reconoce. Con 40 controles, el intervalo de la sensibilidad es ancho.

**Qué implica.** La regla es precisa pero poco sensible: un 0 en una entidad no dice que no haya compras partidas (Constitución I.2). Subir la sensibilidad sin perder precisión es una v3: agrupar variantes de la misma necesidad (raíz de la palabra, plural) y, aparte, órdenes que citan la misma obra. Hay que medirla con semillas nuevas en las dos direcciones, precisión y escapes, y ajustarla solo con la mitad de ajuste.

<a id="fase-3"></a>
## Fase 3: una v3 que vea más sin perder precisión (2026-12-31)

### Por qué
La fase 2 mostró que la v2 ve ~53 % (IC95 43–65 %) de las celdas con pregunta. De los 14 escapes, 9 son variantes de la misma necesidad con otro nombre y 4 son compras distintas para la misma obra. Agrupar más puede subir la sensibilidad y bajar la precisión: hay que medir las dos.

### Qué cambia (v3, candidata)
1. **Raíz singular.** Cada palabra del tema pierde su plural: «equipos» → «equipo», «materiales» → «material». El tema sigue siendo de dos palabras.
2. **Grupos por obra.** Un tipo nuevo de alerta: al menos 3 órdenes menores del mismo proveedor en el mes que citan la misma obra o proyecto (CUI o el nombre que sigue a «obra», «proyecto» o «IOARR»), que juntas superan el tope y abarcan **al menos dos temas distintos**. Así solo aparece cuando aporta algo sobre los grupos por tema.
3. Todo lo demás, igual a la v2. Se ajusta solo con la mitad de ajuste; luego se congela con un commit **antes** de sellar.

### Protocolo de medida
- **Precisión de lo nuevo.** De la mitad de prueba, 30 alertas de la v3 que **no son idénticas** a un grupo de la v2 (nuevas o cambiadas), al azar con semilla `spec0002-fraccionamiento-v3-alertas-1`, fuera de las celdas ya revisadas. Se usan las cajas de la fase 1. Así se mide `p_nuevo`. Para las alertas idénticas a la v2 vale la precisión de la fase 1 (38/40). La precisión de la v3 es la mezcla ponderada por cuántas hay de cada clase.
- **Escapes.** De la mitad de prueba, 40 celdas candidatas sin alerta de la v3, al azar con semilla `spec0002-fraccionamiento-v3-celdas-1`, más 10 señuelos con alerta de la v3, fuera de las celdas ya revisadas. Se usan las cajas y la estimación de la fase 2.
- **Regla de decisión, fijada aquí.** La v3 reemplaza a la v2 solo si se cumplen las tres:
  1. `p_nuevo` ≥ 80 % (punto) y su intervalo inferior ≥ 60 %;
  2. la precisión mezclada de la v3 ≥ 90 % (punto);
  3. la sensibilidad estimada de la v3 supera a la de la v2 (53 %) y la proporción de escapes en celdas sin alerta baja del 35 % (punto).

  Si falla alguna, la v2 se queda y el resultado negativo se publica igual. No se prueba otra candidata sobre esta mitad de prueba.

### Criterios de aceptación de la fase
- [x] F3-1. Una prueba en `reglas.rs` falla con la v2 y pasa con la v3: variantes en plural se agrupan; tres compras distintas para la misma obra alertan; dos órdenes de la misma obra no alertan; un grupo por obra de un solo tema no se duplica.
- [x] F3-2. `medir.py` reconstruye los grupos de la v3, por tema y por obra, y cuadra con el total de alertas.
- [x] F3-3. Sellos publicados antes de los resultados, con ambas medidas y sus intervalos.
- [x] F3-4. Se aplica la regla de decisión tal como está escrita, y la ficha, el estado y el CHANGELOG lo dicen.

### Evidencia
**F3-1.** La prueba `fraccionamiento_une_plurales_y_compras_de_una_misma_obra` falló con la v2 en la [ejecución 52914583066](https://github.com/JOSETRA44/corrupt/actions/runs/52914583066) (`ae4966d`): `left: {"PE-RUC-20S"}`, `right: {"PE-RUC-20P", "PE-RUC-20Q", "PE-RUC-20S"}`. Con la v3 pasa en `medir.py`. Como la v3 se descarta, la prueba queda con `#[ignore]` y su motivo.

**F3-2.** `medir.py` reconstruye los grupos por tema y por obra de la v3, y cuadran con el total de alertas (25 476).

**F3-3, sellos antes de revisar.** La v3 se congeló en `74f6680` y los sellos se publicaron en `2ec20b2`, antes de revisar. Resultados: [`…v3-alertas-1`](../muestras/fraccionamiento-spec0002-fraccionamiento-v3-alertas-1.resultado.json) y [`…v3-celdas-1`](../muestras/fraccionamiento-spec0002-fraccionamiento-v3-celdas-1.resultado.json).

| Medida (mitad de prueba) | v2 | v3 candidata |
|---|---|---|
| Alertas | 11 572 | 12 724 (10 862 idénticas a la v2 y 1 862 nuevas o cambiadas) |
| Celdas con alerta | 9 546 | 10 675: **contiene todas las de la v2** y añade 1 129 |
| Precisión de lo nuevo (`p_nuevo`) | — | **30/30 = 100 %** (IC95 88–100 %) |
| Precisión mezclada | 95 % (38/40, fase 1) | ≈ 95,7 % (83,8–99,5 % con los extremos de ambos intervalos) |
| Celdas sin alerta con pregunta en pie | 14/40 = 35 % (21–52 %) | **20/40 = 50 % (34–66 %)** |
| Sensibilidad estimada | 53 % (43–65 %) | 46 % (39–56 %) |
| Señuelos que se sostienen | 8/10 | 9/10 |

**F3-4, decisión según la regla fijada.** Se cumplen el criterio 1 (`p_nuevo` 100 %, cota inferior 88 %) y el 2 (≈ 95,7 %). **Falla el 3**: los escapes no bajan del 35 % y la sensibilidad estimada no supera el 53 %. **La v3 no reemplaza a la v2.** La candidata queda en [`docs/candidatas/fraccionamiento-v3`](../candidatas/fraccionamiento-v3/fraccionamiento.toml). No se prueba otra candidata sobre esta mitad.

**Por qué el resultado contradice lo que se sabe por construcción.** La v3 alerta en todas las celdas de la v2 y en 1 129 más, y lo nuevo se sostiene en 30 de 30. Por fuerza ve al menos lo que ve la v2. Aun así, la muestra de escapes salió peor (50 % frente a 35 %). La diferencia cabe en el azar de dos muestras independientes de 40 (los intervalos se solapan casi por completo). Además, el universo no era el mismo: el de la fase 2 excluía también las celdas de la v1. Y quien revisa pudo juzgar con distinto criterio en las dos hojas: en esta contó más veces como una sola necesidad las familias amplias, como «material médico y medicamentos». **El fallo está en la regla de decisión, no en la v3:** dos muestras independientes de escapes no pueden ordenar dos versiones cuando una contiene a la otra. Se publica como resultado negativo, tal como se fijó.

**Corrección a la fase 2.** Su universo eran las celdas sin alerta de la v1 **ni** de la v2 (23 344). Para la v2 sola son 24 907: quedaron fuera 1 563 celdas que solo alertaba la v1. Según la fase 1, son sobre todo falsos positivos: la v2 conservó 33 de 33 de las preguntas de la v1. Por eso la sensibilidad del 53 % puede estar algo sobreestimada.

**Qué haría falta para adoptar la v3.** Una medida emparejada, fijada antes: una muestra de las 1 129 celdas que la v3 añade, mezclada a ciegas con celdas que alertan ambas. Si las nuevas se sostienen como las demás, la v3 gana sensibilidad sin perder precisión. Lo decide la dueña, porque reabre la mitad de prueba. **Decidido (2026-12-31, DEC-0006): no se hace.** Se queda la v2 y la mitad de prueba no se reabre.

<a id="fase-4"></a>
## Fase 4: precisión de `monto-crece` v2 (2026-12-31)

### Por qué
La v1 se sostuvo por completo en 6 de 8 casos. La v2, que solo avisa si se supera el tope, nunca se muestreó, y CA-5 dice que un cambio de versión invalida la medida anterior. Tiene 2 220 alertas.

### Bloqueo en este equipo, con evidencia
- **Datos.** La regla lee `contrato`, `proceso` y `adjudicacion`, que solo llena el OECE. Aquí no hay base de `corrup` (ninguna `corrup.duckdb` en el disco), solo las órdenes de CONOSCE en Parquet.
- **Fuente.** El OECE responde `HTTP/1.1 403 Forbidden` a un solo `HEAD` de `…/seace_v3/sha/2025/03/` (2026-12-31T08:53:33Z) y también rechaza a GitHub Actions ([fuentes](../fuentes.md)). Se declara no disponible y no se insiste.
- **Revisión.** Confirmar el dato exige los documentos de adicionales y contrataciones complementarias, como en la muestra de la v1 ([validación](../validacion.md)). Sus enlaces salen también del OECE (tabla `documento`), y el SEACE ya rechazó al programa ([incidente](../incidentes/2026-12-30-seace-rechaza-descargas.md)). Revisar solo con los montos del OECE sería comparar la fuente consigo misma (regla de medición 1).
- **No hay otra regla revisable aquí.** Las otras seis leen tablas del OECE. Cuando se escribió esto, `faltantes()` además exigía el OECE a todas (DT-003, pagada después: ahora cada regla declara lo que lee). Solo `fraccionamiento` se pudo medir sin él, con `medir.py`, y ya está medida (fases 1 a 3).

Por eso esta fase deja la medida **fijada y lista para ejecutar** donde el OECE responda (el equipo de la dueña), sin abrir otro frente.

### Protocolo, fijado antes de mirar ningún caso
- **Mitades.** Cada OCID cae para siempre en una mitad: ajuste si el primer carácter de `md5('corrup-particion|' || ocid)` es menor que `8`; si no, prueba. Se mide solo en la de prueba; una corrección se ajusta solo en la de ajuste.
- **Muestra.** 30 alertas de `monto-crece` v2 de la mitad de prueba, ordenadas por `md5(semilla || '|' || ocid || '|' || detalle)`, con semilla **`spec0002-monto-crece-v2-1`**. Se excluyen los 8 OCID revisados con la v1.
- **Sello.** `validar.py sellar` escribe la hoja (detalle de la alerta y pasajes de los documentos), la llave y el sello con sus SHA-256, antes de revisar. El sello se publica en un commit anterior al del resultado.
- **Cajas.**
  1. **Dato incorrecto.** Los documentos contradicen el monto contratado o el final.
  2. **Regla mal aplicada.** El aumento no es de ese contrato: el monto final suma otros contratos u otro objeto, la categoría (obra o bien) no corresponde, la moneda no cuadra, o al contrato le correspondía el tope de la ley anterior (DT-007).
  3. **Explicación inocente visible.** Los montos son ciertos y los documentos muestran una explicación de la ficha: contratación complementaria dentro de su límite, reajuste previsto o adicional autorizado por quien debía.
  4. **Pregunta en pie.** Los montos son ciertos y los documentos no muestran explicación.
  5. **No verificable.** No se pudo leer ningún documento del caso.
- **Medidas.** *Afirmación sostenida*: cajas 3 + 4 sobre los casos verificables, con su intervalo exacto. Además, una cota pesimista que cuenta los no verificables como fallos.
- **Regla de decisión.**
  - Si la afirmación sostenida es ≥ 80 % (punto) con cota inferior ≥ 60 %, la v2 se queda tal cual y la ficha muestra la medida. Sigue `experimental` hasta que la dueña fije el umbral.
  - Si no, la v2 se queda pero la ficha dice que la medida salió baja y por qué. Cualquier corrección se ajusta en la mitad de ajuste y se mide con una semilla nueva; mientras no se mida, se declara candidata.
  - Si más de 10 de los 30 casos son no verificables, la medida no vale y se repite cuando el SEACE responda.

### Criterios de aceptación de la fase
- [x] F4-1. `validar.py sellar` y `validar.py abrir` funcionan de punta a punta: muestra reproducible por semilla, exclusión de OCID, mitad de prueba, hoja, llave y sello con huellas, y apertura que rechaza una llave alterada. Se comprueba aquí con un sustituto del binario sobre datos inventados.
- [ ] F4-2. Ejecución real en un equipo con OECE: sello publicado, 30 casos revisados, medida con intervalo. **Pendiente**: depende de ese equipo.

### Fuera de alcance
- Medir otra regla: ninguna es revisable aquí.
- Pedir las resoluciones de los adicionales a las entidades: sería enviar solicitudes (Constitución III.3).

### Evidencia
**F4-1.** `scripts/pruebas/probar_validar.py` usa un sustituto del binario (`corrup_falso.py`, 200 alertas inventadas, sin nombres). Comprueba 12 cosas y todas pasan:
- la misma semilla da la misma muestra, y otra semilla, otra;
- 30 casos distintos, todos de la mitad de prueba, sin los OCID excluidos;
- la hoja muestra pasajes y declara los documentos que no pudo leer;
- no deja rehacer una muestra sellada;
- `abrir` calcula 26/28 sobre lo verificable (IC95 76,5–99,1 %) y 26/30 pesimista;
- `abrir` rechaza una llave alterada.

Con el `validar.py` anterior, la prueba falla en el primer paso (`FALLA: sella en a`), porque `sellar` no existía. Desde este commit corre también en GitHub Actions.

**Para ejecutar F4-2 en un equipo con OECE y SEACE**, con `corrup sync` y `corrup analizar` ya hechos:

```powershell
python -I -X utf8 scripts/validar.py sellar monto-crece spec0002-monto-crece-v2-1 30 --excluir=ocds-dgv273-seacev3-1140268,ocds-dgv273-seacev3-1160861,ocds-dgv273-seacev3-1176784,ocds-dgv273-seacev3-2024-2000-325,ocds-dgv273-seacev3-1142024,ocds-dgv273-seacev3-2024-10199-71,ocds-dgv273-seacev3-1125175,ocds-dgv273-seacev3-2024-21-31
# publicar %LOCALAPPDATA%\corrup\muestras\monto-crece-spec0002-monto-crece-v2-1\sello.json en docs/muestras/ y hacer commit
# revisar hoja.md y anotar revision.csv (caso,caja,nota); luego:
python -I -X utf8 scripts/validar.py abrir %LOCALAPPDATA%\corrup\muestras\monto-crece-spec0002-monto-crece-v2-1
```

`sellar` baja los documentos de uno en uno, con el ritmo del binario, y se detiene ante un rechazo sin crear la muestra. Lo ya bajado queda guardado, así que repetirlo después no vuelve a pedirlo.
