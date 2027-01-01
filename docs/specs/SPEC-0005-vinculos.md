# SPEC-0005: análisis de vínculos: ¿se reparte una compra entre empresas de las mismas personas?

Estado: **cerrada con resultado negativo** · 2027-01-01 · La primera muestra (2026-12-31) la dejó como candidata frágil; la [confirmación](#confirmacion) no la sostuvo: el vínculo no aporta y no nace ninguna regla · Encargo de la dueña: explorar estrategias nuevas de detección y medir si alguna aporta

## Problema
`fraccionamiento` v2 es precisa (38 de 40) pero ve más o menos la mitad de las celdas con pregunta (fase 2 de [SPEC-0002](SPEC-0002-validar-reglas.md#fase-2)). Por diseño agrupa por proveedor: si una entidad reparte la misma necesidad entre **dos empresas distintas**, ninguna supera el tope sola y no hay alerta. La fase 2 lo dejó fuera de alcance («necesidades repartidas entre proveedores distintos»).

Repartir entre proveedores cualesquiera es lo normal: comprar lo mismo a varios en un mes no dice nada. Repartir entre empresas que **comparten socio o representante** sí: la entidad compra a lo que, en la lista pública de conformación, es la misma gente, y cada orden queda bajo el tope. `socios-comunes` mira vínculos, pero entre **postores** de un procedimiento, y necesita el OECE, que aquí responde 403. Ninguna de las ocho reglas cruza socios con órdenes.

## Estrategias consideradas
La vara: una alerta es una pregunta verificable sobre un caso, con fuente, y una estrategia solo entra si gana a la más simple en una medida sellada. Complejidad no es valor.

| Estrategia | Decisión | Por qué |
|---|---|---|
| **Vínculos empresa-persona cruzados con las órdenes** | **Se prueba** | Los datos están aquí (CONOSCE: órdenes y socios). Produce una pregunta por caso, con fuente: «estas órdenes, a estas empresas, que comparten esta persona». Ataca el hueco medido de la v2 |
| Comunidades y centralidad en el grafo | No, por ahora | Las personas más centrales son estudios contables y apoderados de muchas empresas. Un puntaje de centralidad no es una pregunta sobre una compra. Se usa el grafo solo para unir, y se descartan esas personas (más de 10 empresas proveedoras) |
| Resolución de entidades por nombre | No | Constitución III.2: no se da por cierto un vínculo por coincidencia de nombre. Sí se usa la coincidencia exacta de documento: un RUC 10 es «10» + DNI + dígito, la misma persona que figura con ese DNI en la lista |
| Pantallas de colusión de la OCDE (rotación, precios de cobertura, ofertas perdedoras) | Espera datos del OECE o del SEACE | Necesitan las ofertas de cada postor. El OECE responde 403 aquí y no se rodea |
| Comités, consorcios, postores en el grafo | Espera datos | Los miembros de comité y los consorcios están en CONOSCE sin explorar (SPEC-0004, bloque A) o en el OECE |
| Ley de Benford, acumulación de montos bajo el tope | No | Miden a una entidad entera, no un caso: el resultado no es una pregunta verificable sobre una compra y castiga a quien compra mucho |
| Similitud de textos | Ya probada | Es lo que hizo la v3 (plurales y obras): no pasó su regla (SPEC-0002, fase 3; DEC-0006) |
| Puntaje que ensambla señales | No | Calibrar un puntaje exige etiquetas. Solo `fraccionamiento` tiene casos revisados, y una sola regla no es un ensamble |

## Estrategia: fraccionamiento entre empresas vinculadas
1. **Grafo.** Con la lista de conformación jurídica de CONOSCE (socios, órganos de administración y representantes legales), una arista une a dos proveedores que comparten persona. Se descartan las personas con más de 10 empresas proveedoras. La persona natural con RUC 10 se une con su DNI, sin nombres. El vínculo consta desde la fecha del cargo más reciente de los dos.
2. **Celda.** Entidad × objeto × tema × mes, con el tema de `fraccionamiento` v2 tal cual (mismos filtros, descartes y tope; `scripts/vinculos.py` toma el SQL de la regla y comprueba que sea la v2). La celda junta las órdenes menores de **dos o más proveedores conectados por aristas directas entre ellos, vigentes en ese mes**, con al menos 3 órdenes que juntas superan el tope.
3. **Nueva.** Solo cuenta si la v2 no la ve: ningún proveedor de la celda tiene, solo, 3 órdenes de ese tema que superen el tope. Además se contrasta con la salida real de la v2 (`alerta_fraccionamiento_v2`): si algún proveedor de la celda tiene alerta en ese tema y mes, la celda sale.

La pregunta que haría: «¿Se dividió una compra entre empresas que comparten socio o representante para no convocar un procedimiento de selección?».

## Línea base: lo mismo sin vínculo
Para saber si el vínculo aporta, la misma celda con proveedores **sin** ninguna persona en común, en ninguna fecha. Si esas celdas sostienen la pregunta igual de a menudo, el grafo no añade nada que no dé agrupar por tema y mes, y se descarta como análisis de vínculos. Agrupar por tema todas las órdenes agota la memoria en este equipo: la base se calcula en 1/16 de las celdas entidad × mes, elegido por `md5`, y su población se multiplica por 16. La rama vinculada junta casi siempre 2 empresas y, en la mitad de prueba, nunca más de 3; la base llega a 31. Para comparar lo comparable, **la muestra de la base solo toma celdas de 2 o 3 proveedores**. Esta restricción se fijó al ver los totales por número de proveedores, antes de sellar y sin mirar ninguna celda.

## Protocolo, fijado antes de mirar ninguna celda
- **Datos.** Órdenes de CONOSCE de 2024-01 a 2026-11 (las de SPEC-0002). Lista de conformación jurídica de CONOSCE, bajada una vez el 2026-12-31 (228 737 888 bytes). Al bajarla se seudonimiza con la fórmula del programa (`left(md5('corrup|' || tipo || '|' || número), 16)`), se quedan RUC, seudónimo, cargo y fecha, y el archivo crudo se borra. No se guardan nombres de personas ni números de documento.
- **Mitades propias.** Ajuste si el primer carácter de `md5('corrup-vinculos|' || entidad || '|' || objeto || '|' || tema || '|' || MM/AAAA)` es menor que `8`; si no, prueba. Es otra partición que la de `fraccionamiento`: no reabre su mitad de prueba ni revisa de nuevo ninguno de sus casos. **Nada se ajustó**: los parámetros (10 empresas por persona, 2 proveedores, aristas vigentes en el mes) se fijaron por el sentido del vínculo antes de contar celdas. De la mitad de ajuste solo se miran totales.
- **Muestra.** 30 celdas nuevas de cada rama (vinculada y base), de la mitad de prueba, ordenadas por `md5(semilla || '|' || clave)` con semilla **`spec0005-vinculos-1`**.
- **Hoja ciega.** Las 60 celdas barajadas y mostradas igual: entidad, objeto, mes, las órdenes con su fecha, monto y descripción, y el proveedor como letra (A, B, C…). No dice qué celdas comparten persona ni muestra nombres de proveedores, que podrían delatarlo. La llave va aparte; el sello (huellas de hoja, llave, regla, script y lista de socios) se publica antes de revisar.
- **Cajas**, como la fase 2 de SPEC-0002, pero exigiendo que la necesidad esté repartida:
  1. **Dato incorrecto.** Las órdenes no permiten juzgar: se repiten o los montos no cuadran.
  2. **Sin pregunta.** No hay al menos 3 órdenes de una misma necesidad, de **dos o más proveedores**, que sean compras nuevas y juntas superen el tope: son necesidades distintas, la descripción no dice qué se compró, o son recibos, actualizaciones o pagos de algo previo.
  3. **Explicación inocente visible.** Hay esas órdenes, pero el registro muestra pacientes o beneficiarios identificados, o una emergencia o desabastecimiento declarados.
  4. **Pregunta en pie.** Hay esas órdenes y el registro no muestra explicación.

  «Misma necesidad» se define como en la fase 1 de SPEC-0002.
- **Medidas.** *Pregunta en pie*, caja 4 sobre n, por rama, con su intervalo exacto del 95 % (Clopper-Pearson). La comparación entre ramas, con la prueba exacta de Fisher de una cola.

## Regla de decisión, fijada antes de sellar
La estrategia pasa a **candidata experimental** (una regla nueva, que nace experimental) solo si se cumplen las tres:
- **(a) Volumen.** Al menos 100 celdas nuevas de la rama vinculada en la mitad de prueba.
- **(b) Se sostiene.** En la rama vinculada, pregunta en pie en al menos el 80 % de la muestra y con el extremo inferior del IC95 en al menos el 60 % (con 30 casos: 24 o más).
- **(c) El vínculo aporta.** La rama vinculada supera a la base con p < 0,05 (Fisher, una cola).

Si falla (a) o (b): **descartada**. Si pasan (a) y (b) pero no (c): **descartada como análisis de vínculos**. Lo que sostendría la pregunta sería agrupar por tema y mes sin mirar al proveedor, que es otra estrategia con su propia spec y su propia medida; esta no la adopta. En cualquier caso, el resultado se publica. `scripts/vinculos.py abrir` aplica esta regla tal cual.

## Criterios de aceptación
- [x] CA-1. El prototipo corre sobre los datos locales y da, por mitad, las celdas nuevas de cada rama y cuántas ya vería la v2.
- [x] CA-2. El sello (semilla, poblaciones, parámetros, huellas de la regla, del script, de la lista de socios, de hoja y llave) se publica en un commit **anterior** al del resultado.
- [x] CA-3. 30 celdas por rama revisadas a ciegas, con la pregunta en pie y su intervalo por rama, y la prueba de Fisher.
- [x] CA-4. El veredicto aplica la regla de arriba sin cambiarla. Sin nombres de personas ni de empresas: totales y claves.
- [x] CA-5. `estado.md` y esta spec dicen qué se probó, qué no y qué sigue.
- [x] CA-6. `scripts/pruebas/probar_vinculos.py` comprueba, con datos inventados y sin red, que el prototipo ve la compra repartida entre empresas vinculadas, une la persona natural por su DNI, no cuenta un vínculo posterior al mes, no repite lo que ya ve la v2, no delata la rama en la hoja y aplica la regla de decisión. Corre en GitHub Actions.

## Fuera de alcance
- **Publicar alertas.** Aunque pase, nace experimental, y el repositorio es público: ni nombres ni RUC de los casos.
- **Historia de los cargos.** La lista publica la conformación **vigente a la fecha de corte**: una persona que salió antes no aparece, y una que entró después del mes se filtra por su fecha de inicio. DT-009 guarda la historia desde ahora, no hacia atrás.
- Lo que necesita el OECE o el SEACE: postores, ofertas, consorcios, comités. Con esos datos el grafo podría unir también a quienes compiten entre sí, pero aquí esa vía no está disponible (403).
- Pedir requerimientos a las entidades: sería enviar solicitudes (Constitución III.3).
- Órdenes por encima del tope, otras monedas y servicios de personas naturales: los mismos descartes de `fraccionamiento`.

## DUTIC-mcp: qué puede aportar
[DUTIC-mcp](https://github.com/JOSETRA44/DUTIC-mcp) es un servidor MCP y una CLI en TypeScript para el aula virtual de la UNSA: tareas, notas y materiales de la sesión del propio estudiante. Se leyó su README, su documentación y la estructura de `src/`.
- **Detección: nada.** No trae datos de compras ni técnicas de análisis.
- **Caché y candados: nada nuevo.** `corrup` ya guarda todo en su base local, reutiliza los documentos bajados (`LECTOR`) y coordina procesos con candados y pausas compartidas (DT-001, DT-017, DT-018).
- **Lo que no se debe copiar.** Su inicio de sesión toma la sesión del Chrome del usuario. Usar el navegador del usuario para pasar el 403 del OECE sería rodear un bloqueo: prohibido.
- **Lo único reutilizable.** `dutic setup` registra el servidor MCP en varios agentes y copia una skill. Un `corrup setup` parecido ahorraría pasos a quien instala. Es ergonomía, no detección, y no entra en esta spec.

## Evidencia
**CA-1, el prototipo sobre los datos de este equipo** (sin nombres; `scripts/vinculos.py grupos` y `celdas`, 2026-12-31). Es lo único que se miró antes de sellar: totales.

| Grafo | |
|---|---|
| Lista de conformación: filas, RUC, personas | 1 502 539 · 371 168 · 665 688 |
| Proveedores con órdenes en CONOSCE (2024-01 a 2026-11) | 1 266 053 (128 819 con RUC 20; 1 129 432 con RUC 10) |
| Personas con al menos una empresa proveedora | 218 489 |
| Aristas entre proveedores (personas con 2 a 10 empresas proveedoras) | 64 185, de ellas 43 968 con una persona natural unida por su DNI |
| Proveedores vinculados | 94 203, en grupos de 2 (28 011 grupos), 3 (6 833), 4 a 9 (3 327) y 10 o más (91; el mayor, 773, unido en cadena) |

El grupo de 773 se forma en cadena; por eso una celda exige aristas **directas** entre sus proveedores, no pertenecer al mismo grupo.

| Celdas (entidad × objeto × tema × mes) | Ajuste | Prueba |
|---|---|---|
| Vinculadas con 3+ órdenes que superan el tope | 2 265 en total; 1 235 ya las ve la v2 en algún proveedor | |
| **Vinculadas nuevas** (aristas directas vigentes en el mes, sin alerta de la v2) | 340 (S/ 26,5 millones) | **307** (S/ 24,7 millones) |
| de ellas, con 2 empresas | 315 | 282 |
| de ellas, con una persona natural | 95 de las 647 | |
| Base nueva en la submuestra de 1/16 | 904 | 896 (≈ 14 300 en el total) |
| Base nueva de 2 o 3 proveedores, en la submuestra | | 444 (≈ 7 100) |

La comprobación contra la salida real de la v2 sacó 2 celdas que la cuenta interna daba por nuevas. Una entidad y su proveedor pueden tener además alerta de la v2 **en otro tema** del mismo mes: pasa en 84 celdas vinculadas nuevas. Esas siguen contando, porque la necesidad es otra.

**Volumen.** Con 307 celdas en la mitad de prueba, (a) se cumple. Es poco al lado de las 23 104 alertas de la v2: si todo se sostuviera, añadiría del orden de 650 preguntas en 35 meses.

**CA-2, sello antes de revisar.** Commit `7c9132f`, [`vinculos-spec0005-vinculos-1.sello.json`](../muestras/vinculos-spec0005-vinculos-1.sello.json): semilla, poblaciones (307 vinculadas y 444 de base en la submuestra), parámetros y huellas de la regla, del script (`a2cf1f34…`, el del commit `15e00e5`), de la lista seudonimizada, de la hoja y de la llave. Al abrir, `vinculos.py abrir` comprobó que la llave coincide con el sello. Resultado sin nombres: [`…resultado.json`](../muestras/vinculos-spec0005-vinculos-1.resultado.json).

**CA-3, medida.** 60 celdas revisadas a ciegas por un agente, leyendo solo las descripciones de CONOSCE, antes de abrir la llave.

| Rama | n | Pregunta en pie | IC95 exacto | Sin pregunta | Explicación inocente | Dato incorrecto |
|---|---|---|---|---|---|---|
| **Vinculada** | 30 | **28 (93 %)** | 78–99 % | 2 | 0 | 0 |
| Base sin vínculo (2 o 3 proveedores) | 30 | 20 (67 %) | 47–83 % | 10 | 0 | 0 |

Fisher, una cola: p = 0,011.

Los 2 «sin pregunta» de la rama vinculada son descripciones que no dicen qué se compró («productos farmacéuticos», «material médico»). Los 10 de la base son, sobre todo, servicios distintos unidos por un tema genérico («mantenimiento correctivo» de ascensores, tableros y servicios higiénicos; consultorías distintas; señalización vial y de evacuación), y una suma que solo supera el tope con una orden de otra cosa.

**CA-4, veredicto según la regla fijada: candidata experimental.** (a) 307 celdas ≥ 100; (b) 28/30, con el extremo inferior del IC95 en 78 % ≥ 60 %; (c) p = 0,011 < 0,05.

**Dos reservas que debilitan (c)**, encontradas después de abrir la llave. No cambian el veredicto, porque la regla se fijó antes, pero deciden el paso siguiente:
1. **El número de proveedores confunde la comparación.** La muestra vinculada tiene 29 celdas de 2 proveedores y 1 de 3; la base, 11 de 2 y 19 de 3. En la base, las celdas de 2 sostienen la pregunta en 9 de 11 (82 %, IC95 48–98 %) y las de 3, en 11 de 19 (58 %, 34–80 %). Comparando solo celdas de 2 proveedores, 27/29 frente a 9/11: p = 0,30. Limitar la base a 2 o 3 proveedores no bastó para igualar: parte de la ventaja viene de que tres proveedores juntan más a menudo cosas distintas bajo un tema genérico, no del vínculo.
2. **El resultado depende de cómo se lea «misma necesidad».** Se siguió el criterio de SPEC-0002 (el mismo tipo de bien o servicio; el área usuaria, el lugar o el activo no lo rompen; «mantenimiento de varios locales» y «dispositivos con nombres distintos» cuentan como lo mismo, como en la fase 2). Durante la revisión, antes de abrir la llave, dos casos se pasaron de caja 2 a 4 para seguir ese criterio (uno resultó de cada rama). Con la lectura estricta de la fase 1, en la que «proyectos distintos» rompen la necesidad, cambiarían 5 casos: 4 vinculados (obras o materiales para locales distintos) y 1 de la base. Quedaría 24/30 (80 %, IC95 61–92 %) frente a 19/30, con p = 0,13: (b) pasaría justo y (c) fallaría.

**Qué sí es firme.** La pregunta que hace la rama vinculada se sostiene: 93 % (78–99 %) con el criterio de la fase 2, y 80 % (61–92 %) con el más estricto. Esas celdas no las ve ninguna de las ocho reglas. Lo que **no** queda demostrado con robustez es que el vínculo aporte sobre agrupar por tema y mes entre dos proveedores cualesquiera.

**Lo que esta medida no dice.** Revisó un agente, no una persona, sin requerimientos ni PAC; la hoja no decía la rama, pero una celda de 3 proveedores era más probablemente de la base. No se verificó que la persona siguiera en ambas empresas en el mes: la lista es la vigente a su fecha de corte, y solo se filtró el cargo que empezó después. La medida dice que la afirmación se sostiene con el registro público, no que haya habido fraccionamiento ni acuerdo entre las empresas.

## Siguiente paso
1. **Confirmar (c) con una muestra nueva, fijada antes**: semilla nueva, solo celdas de **2 proveedores** en las dos ramas, el criterio de «misma necesidad» escrito caso por caso antes de sellar (incluido qué hacer con proyectos distintos) y, si se puede, una persona que repita la revisión. Con 29 frente a 11 no hay potencia; hacen falta más celdas de base de 2 proveedores (la submuestra de 1/16 tiene 174 en la mitad de prueba; subir a 1/8 las duplica).
2. Si (c) se confirma, escribir `reglas/fraccionamiento-vinculado.toml` y `.sql` con `requiere = ["ordenes", "socio"]`, experimental, con sus pruebas en `crates/infra/tests/reglas.rs` y su caso de empates. Si no se confirma, la pregunta firme es la de la línea base («la misma necesidad repartida entre dos proveedores»), que necesita su propia spec y su propia medida; el vínculo quedaría como dato de contexto en el expediente, no como regla.
3. Lo que espera datos: postores, consorcios y comités en el grafo (OECE, 403 aquí; CONOSCE sin explorar, SPEC-0004).

<a id="confirmacion"></a>
## Confirmación (2027-01-01): ¿aporta el vínculo entre dos proveedores?
Cumple el punto 1 del «Siguiente paso». La pregunta es una sola: **entre celdas de exactamente 2 proveedores, ¿la pregunta se sostiene más a menudo cuando comparten persona que cuando no?** Si no, el vínculo no aporta sobre agrupar la misma necesidad entre dos proveedores cualesquiera.

### Qué cambia respecto de la primera muestra
- **Solo celdas de 2 proveedores** en las dos ramas. Así la hoja ya no deja adivinar la rama por el número de proveedores.
- **Línea base sobre 1/8** de las celdas entidad × mes (`md5` que empieza por `0` o `1`), en vez de 1/16. La submuestra anterior (solo `0`) queda dentro, con las mismas claves.
- **Mismas mitades** (`corrup-vinculos`) y la misma mitad de prueba. Quedan **fuera las 60 celdas ya revisadas** (`--excluir` con el resultado de `spec0005-vinculos-1`). La primera muestra no ajustó nada: ni parámetros ni criterio se tocaron después de abrirla, salvo fijar por escrito el criterio de abajo.
- Lista de socios: la misma copia seudonimizada de la exploración (`socio_parquet_sha256` en el sello); no se vuelve a bajar.

### Totales antes de sellar (solo conteos)
Con la base en 1/8 (`vinculos.py celdas`, 51 s): celdas nuevas en la mitad de prueba, **281 vinculadas de 2 proveedores** (307 en total) y **327 de base de 2 proveedores** en la submuestra (1 717 en total, unas 13 700 en todo el universo). Sin las 60 ya revisadas quedan unas 252 y 316. La comprobación contra la salida real de la v2 sacó 3 celdas.

### Muestra
Semilla **`spec0005-vinculos-confirmacion-1`**, **50 celdas por rama**, barajadas en una hoja ciega: proveedor como A o B, sin nombres ni rama. El sello se publica antes de revisar.

**Potencia**, calculada antes de sellar con la regla de abajo (exacta sobre la binomial):

| Realidad supuesta (vinculada frente a base) | Probabilidad de confirmar |
|---|---|
| 93 % frente a 60 % | 0,99 |
| 93 % frente a 70 % | 0,89 |
| 93 % frente a 75 % | 0,74 |
| 93 % frente a 82 % (lo que sugería la primera muestra en celdas de 2) | 0,40 |
| 85 % frente a 85 % (el vínculo no aporta) | 0,03 |

Un negativo, entonces, quiere decir «no hay una diferencia grande», no «no hay diferencia». Detectar 93 frente a 82 pediría unas 150 celdas por rama: más de lo que un agente revisa con cuidado en una ventana.

### Criterio de «misma necesidad», fijado antes de sellar
Se mira solo el registro (fecha, monto, descripción). Se aplica igual a las dos ramas.
1. **Bienes del mismo tipo** (el mismo producto o la misma familia: cemento, combustible, cánulas, repuestos, útiles) son la misma necesidad, aunque cambien el área usuaria, el destino, la cantidad, la marca o la obra a la que van. Los bienes se pueden consolidar en una sola compra.
2. **Servicios del mismo tipo sobre bienes o locales de la entidad** (alquiler de maquinaria o vehículos, mantenimiento de vehículos o maquinaria, seguros, transporte, refrigerios, publicidad) son la misma necesidad aunque cambie el vehículo, el local o el área.
3. **Obras, servicios de ejecución y estudios para proyectos, obras o sitios distintos nombrados** (rehabilitar el colegio X y el colegio Y, mantener el camino X y el camino Y, la ficha técnica del proyecto X y la del Y) **no** son la misma necesidad (caja 2), salvo que citen el mismo proyecto, CUI o meta.
4. **Lo que cita el mismo proyecto, CUI o meta** es la misma necesidad aunque los bienes o servicios sean distintos.
5. **Mantenimientos de clase distinta** (ascensores, tableros, central telefónica, servicios higiénicos) son necesidades distintas, aunque compartan la palabra «mantenimiento».
6. **Sin objeto claro** (descripciones que no dicen qué se compró: «servicios comerciales», «productos farmacéuticos», «material médico», o solo el nombre de una clase del catálogo) → caja 2.
7. **No son compras nuevas** (pagos de periodos ya ejecutados, recibos, actualizaciones, pagos que citan una orden o contrato previos) → caja 2.
8. **Suma.** Las órdenes de la misma necesidad que sean compras nuevas deben ser 3 o más, venir de **los dos** proveedores y superar juntas el tope. Si solo se llega al tope sumando otra cosa → caja 2.

Las cajas son las de la primera muestra (1 dato incorrecto, 2 sin pregunta, 3 explicación inocente visible, 4 pregunta en pie).

### Regla de decisión, fijada antes de sellar
La misma de la primera muestra (`vinculos.py abrir` la aplica tal cual), ahora sobre celdas de 2 proveedores:
- (a) al menos 100 celdas vinculadas de 2 proveedores en la mitad de prueba, sin contar las ya revisadas;
- (b) en la rama vinculada, pregunta en pie en al menos el 80 % y con el extremo inferior del IC95 en al menos el 60 % (con 50 casos: 40 o más);
- (c) la rama vinculada supera a la base con p < 0,05 (Fisher, una cola).

**Si se cumplen las tres: se confirma** y nace `fraccionamiento-vinculado` como regla experimental (punto 2 del «Siguiente paso»). **Si falla cualquiera: no se confirma.** El negativo se publica aquí, no se escribe la regla, y la pregunta de la línea base («la misma necesidad repartida entre dos proveedores») queda para su propia spec. No hay una tercera vía ni se mira otra lectura del criterio para rescatarla.

### Resultado (2027-01-01)
**Sello antes de revisar.** Commit `82ea205`, [`vinculos-spec0005-vinculos-confirmacion-1.sello.json`](../muestras/vinculos-spec0005-vinculos-confirmacion-1.sello.json): 252 celdas vinculadas y 316 de base, todas de 2 proveedores, en la mitad de prueba y sin las 60 ya revisadas; script `02d005b8…` (el del commit `c1e6fb1`, donde quedó fijado este protocolo). Revisó un agente las 100 celdas a ciegas con el criterio de arriba, y después abrió la llave. `vinculos.py abrir` comprobó que la llave coincide con el sello. Resultado sin nombres: [`…confirmacion-1.resultado.json`](../muestras/vinculos-spec0005-vinculos-confirmacion-1.resultado.json).

| Rama (2 proveedores) | n | Pregunta en pie | IC95 exacto | Sin pregunta | Explicación inocente |
|---|---|---|---|---|---|
| Vinculada | 50 | **30 (60 %)** | 45–74 % | 20 | 0 |
| Base sin vínculo | 50 | **33 (66 %)** | 51–79 % | 15 | 2 |

Fisher, una cola: **p = 0,80**. Diferencia −6 puntos (IC95 aproximado −25 a +13).

**Veredicto según la regla fijada: no se confirma.** (a) se cumple (252 ≥ 100); (b) falla: 60 % < 80 % y el extremo inferior del IC95, 45 %, queda bajo el 60 %; (c) falla: la rama vinculada no supera a la base. **No se escribe `fraccionamiento-vinculado`.** Ni siquiera pasando a caja 4 las cinco celdas vinculadas más dudosas de caja 2, (c) se cumpliría: 35/50 frente a 33/50 da p = 0,42.

**Por qué no se sostiene** (notas por regla del criterio, sin nombres): en la rama vinculada, 10 de los 20 «sin pregunta» son descripciones que no dicen qué se compró (regla 6: «material médico», «dispositivos médicos», «medicamentos»), 4 son pagos de servicios ya prestados (regla 7), 3 son mantenimientos de clase distinta (regla 5) y 1 son obras en sitios distintos (regla 3). En la base pesan más las obras en sitios distintos (5) y las sumas que solo llegan al tope con otra cosa (2). El vínculo no hace que la necesidad sea la misma más a menudo.

**Cómo leerlo junto con la primera muestra.** Aquella dio 28 de 30 con un criterio más amplio, no escrito caso por caso, y mezclaba celdas de 2 y 3 proveedores; esta fija el criterio antes, iguala el número de proveedores y tiene 50 por rama. No se suman: miden con criterios distintos. Lo que queda firme es lo que ya advertían las reservas: la ventaja de la primera muestra venía de la composición y del criterio, no del vínculo. Con esta potencia (0,74 si la realidad fuera 93 % frente a 75 %), una diferencia grande a favor del vínculo habría tenido buenas probabilidades de verse; una pequeña no se puede descartar.

**Lo que no dice.** Revisó un agente, no una persona: falta que alguien repita al menos 20 casos. Con la regla 6, la rama vinculada pierde muchas celdas de compras de salud descritas de forma genérica; con requerimientos o el PAC, algunas podrían resultar la misma necesidad. No se verificó que la persona siguiera en ambas empresas en el mes (la lista es la vigente a su fecha de corte).

### Qué queda
- **El vínculo queda como contexto, no como regla.** Que dos proveedores de una celda compartan persona es un dato verificable que podría mostrarse en el expediente o en el perfil del proveedor; no se mide aquí ni se hace.
- **La pregunta de la línea base** («la misma necesidad repartida entre dos proveedores cualesquiera») se sostuvo en 33 de 50 (IC95 51–79 %) con este criterio, en un universo del orden de 2 600 celdas de 2 proveedores (327 × 8 en la mitad de prueba). Si se quiere como regla, necesita su propia spec y su propia medida, con semilla nueva; esta spec no la adopta.
- `scripts/vinculos.py` queda como instrumento de medida, con su prueba en CI.
