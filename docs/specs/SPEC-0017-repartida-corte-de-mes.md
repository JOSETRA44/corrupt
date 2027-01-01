# SPEC-0017: la misma compra repartida entre varios proveedores y partida por el cambio de mes

Estado: fijada, sin medir · 2027-01-01 · Sigue a [SPEC-0014](SPEC-0014-corte-de-mes-v2.md) y [SPEC-0016](SPEC-0016-repartida-v7.md)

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
- [ ] CA-1. `repartida_corte.py alertas` cuenta las alertas, y su reconstrucción por celdas da la misma cifra.
- [ ] CA-2. El sello se sube a main antes de revisar.
- [ ] CA-3. 50 alertas revisadas a ciegas, con su IC95.
- [ ] CA-4. Veredicto según la regla de arriba.
- [ ] CA-5. `scripts/pruebas/probar_repartida_corte.py`, sin red y en CI. Ve el cemento de dos proveedores entre marzo y abril. No alerta con lo que ve `fraccionamiento-repartido` en el mes, ni con un solo proveedor, ni de diciembre a enero, ni con un tema sin objeto. La hoja muestra a los proveedores como letras.

## Evidencia
Pendiente.
