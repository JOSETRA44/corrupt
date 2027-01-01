# SPEC-0017: la misma compra repartida entre varios proveedores y partida por el cambio de mes

Estado: **medida; nace como experimental** · 2027-01-01 · Sigue a [SPEC-0014](SPEC-0014-corte-de-mes-v2.md) y [SPEC-0016](SPEC-0016-repartida-v7.md)

## Problema
Hay dos reglas que ven la misma compra partida:
- `fraccionamiento-repartido` ve la que se reparte entre 2 y 6 proveedores, pero **dentro de un mes calendario**;
- `fraccionamiento-corte-de-mes` ve la que cruza el cambio de mes, pero **de un solo proveedor**.

Si una entidad reparte la misma necesidad entre dos proveedores, a los dos lados del cambio de mes, ninguna de las dos la ve. SPEC-0013 dejó este cruce fuera de alcance, para su propia spec. Es un hueco de diseño que se enuncia antes de mirar los datos, no uno pescado en ellos.

## La candidata: `fraccionamiento-repartido-corte-de-mes` v1
Está en [`docs/candidatas/fraccionamiento-repartido-corte-de-mes/`](../candidatas/fraccionamiento-repartido-corte-de-mes/).
- **Igual que `fraccionamiento-repartido` v7:** tema, tope, descartes y filtros (sin objeto, ya servido, emergencia, servicios sobre bienes, mantenimiento de vehículos). El SQL copia sus expresiones y sus parámetros.
- **La celda** es entidad × objeto × tema, en una **ventana de 30 días** que empieza en una orden, cruza el cambio de mes y no sale del año: la misma ventana que `fraccionamiento-corte-de-mes`.
- **Entre 2 y 6 proveedores**, al menos 3 órdenes que juntas superan el tope, y **ningún proveedor que solo lo haga**: ese caso es de `fraccionamiento-corte-de-mes`.
- **No ve lo que ya ve `fraccionamiento-repartido`:** si uno de los dos meses ya da su alerta con ese tema, esta no sale.
- **Una alerta** por entidad, objeto, tema y mes de inicio: la de mayor suma; con la misma suma, la que empieza antes.
- `requiere = ["ordenes"]`.

Nada de esto se ajustó con datos: son las piezas de dos reglas ya medidas.

**Conteo, antes de sellar** (solo cifras; `repartida_corte.py alertas`, con 500 MB y un hilo): **5 265 alertas** (5 265 `id` distintos), por S/ 345 millones. Son 4 194 de bienes y 1 071 de servicios; 1 635 de 2 proveedores, 2 082 de 3 y 1 548 de 4 a 6. La reconstrucción por celdas da la misma cifra. Todas cruzan el cambio de mes, caben en 30 días y tienen de 2 a 6 proveedores. Ninguna cae en una celda de `fraccionamiento-repartido` v7 con el mismo tema. **85 (1,6 %)** comparten entidad, tema y mes de inicio con una alerta de `fraccionamiento-corte-de-mes`, en otra ventana: se declara como límite, no se ajusta.

## Protocolo, fijado antes de sellar
- **Universo de medida.** Las alertas cuyos **dos meses** caen en la **mitad de ajuste** de `corrup-vinculos`, la partición de `fraccionamiento-repartido`: **1 309**. Ninguna muestra anterior tomó ventanas de esta regla. Las muestras de `fraccionamiento-repartido` miraron celdas de un mes de esta misma mitad, pero nunca para esta pregunta.
- **Muestra.** Semilla **`spec0017-rcorte-1`**, 50 alertas ordenadas por `md5(semilla || '|' || clave)`. Sin control.
- **Hoja ciega.** Entidad, objeto y fechas de la ventana; cada orden con el proveedor como letra, fecha, monto y descripción. El sello se sube a main antes de revisar.
- **Cajas y criterio.** Las cuatro cajas y las reglas 1 a 8 de la [confirmación de SPEC-0005](SPEC-0005-vinculos.md#confirmacion), más la regla 9 de [SPEC-0013](SPEC-0013-corte-de-mes.md): que cada orden cubra un mes distinto no rompe la necesidad; solo es caja 2 si paga un periodo ya ejecutado.
- **Medida.** Pregunta en pie (caja 4) sobre n, con su IC95 exacto (Clopper-Pearson).

## Regla de decisión, fijada antes de sellar
La de SPEC-0006 y SPEC-0014. La candidata **nace como regla experimental** solo si se cumplen las dos:
- (a) al menos 100 alertas en los 35 meses;
- (b) pregunta en pie en al menos 40 de 50 (80 %), con el extremo inferior del IC95 en al menos el 60 %.

Si nace: pasa a `reglas/` sin cambios de lógica, con sus pruebas en `crates/infra/tests/reglas.rs` (un caso que alerta, los que no, y su caso de empates), en el README, en `comparar_binario.py` y en la prueba del binario. Si no nace: el negativo se documenta aquí y la candidata queda en `docs/candidatas/`. `scripts/repartida_corte.py abrir` aplica esta regla tal cual.

## Criterios de aceptación
- [x] CA-1. `repartida_corte.py alertas` cuenta las alertas, y su reconstrucción por celdas da la misma cifra.
- [x] CA-2. El sello se sube a main antes de revisar.
- [x] CA-3. 50 alertas revisadas a ciegas, con su IC95.
- [x] CA-4. Veredicto según la regla de arriba.
- [x] CA-5. `scripts/pruebas/probar_repartida_corte.py`, sin red y en CI. Ve el cemento de dos proveedores entre marzo y abril. No alerta con lo que ve `fraccionamiento-repartido` en el mes, ni con un solo proveedor, ni de diciembre a enero, ni con un tema sin objeto. La hoja muestra a los proveedores como letras.

## Evidencia
**CA-1.** 5 265 alertas, con la reconstrucción por celdas de `repartida_corte.py` en la misma cifra. Ver «Conteo, antes de sellar».

**CA-2, sello antes de revisar.** El commit `85393cf` subió esta spec, la candidata, el instrumento y su prueba. El commit `e5199e4` subió el [sello](../muestras/fraccionamiento-repartido-corte-de-mes-spec0017-rcorte-1.sello.json) antes de revisar. Recoge la semilla `spec0017-rcorte-1`, 5 265 alertas, 1 309 en la mitad de ajuste, y las huellas de la regla (`692beb5e…`), del script (`4ea0309e…`, el de `85393cf`), de la hoja y de la llave. `repartida_corte.py abrir` comprobó que la llave coincide con el sello. Resultado sin nombres: [`…spec0017-rcorte-1.resultado.json`](../muestras/fraccionamiento-repartido-corte-de-mes-spec0017-rcorte-1.resultado.json).

**CA-3, medida.** Revisó un agente, a ciegas, las 50 ventanas con el criterio escrito arriba.

| | n | Pregunta en pie | IC95 exacto |
|---|---|---|---|
| **Todas** | 50 | **43 (86 %)** | **73–94 %** |

Cajas: 0 dato incorrecto, 7 sin pregunta, 0 explicación inocente, 43 pregunta en pie. De los 7 «sin pregunta»:
- 3 son descripciones sin objeto: «material, insumos e instrumental», «consumibles» y «suministros».
- 3 son bienes distintos bajo una palabra amplia o un código de trámite: equipos de medición, medicamentos distintos nombrados, y bienes bajo «carq».
- 1 son terrenos distintos para obras distintas, que no se consolidan.

**CA-4, veredicto según la regla fijada: nace como experimental.** (a) 5 265 alertas ≥ 100; (b) 43 de 50 ≥ 40, con el extremo inferior del IC95 en 73 % ≥ 60 %. Pasa por tres casos: con 39 de 50 no habría nacido.

**Implementación.** El SQL y la ficha pasaron a `reglas/` sin cambios de lógica. La ficha suma dos límites: la coincidencia parcial con `fraccionamiento-corte-de-mes` y la medida. Pruebas:
- en `crates/infra/tests/reglas.rs`, `fraccionamiento_repartido_corte_de_mes`. Alerta el cemento de dos proveedores entre marzo y abril. No alertan lo del mes, un proveedor solo, diciembre-enero, un tema sin objeto ni más de 30 días;
- su caso en `con_empates`;
- `todas_las_reglas_corren_sobre_datos_vacios`, que ahora cuenta 12.

La regla entra en el README, en `comparar_binario.py` y en la prueba del binario del CI.

**Lo que esta medida no dice.** Revisó un agente, no una persona. Muchas cajas 4 son compras que se repiten (EPP, combustible, alimentos), que las reglas 1 y 9 cuentan como la misma necesidad. No mide si hubo fraccionamiento.
