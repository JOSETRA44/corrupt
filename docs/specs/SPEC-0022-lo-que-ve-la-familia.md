# SPEC-0022: ¿ven las reglas nuevas lo que `fraccionamiento` no ve?

Estado: **medida** (descriptiva; no cambia ninguna regla) · 2027-01-01 · Sigue a la [fase 2 de SPEC-0002](SPEC-0002-validar-reglas.md#fase-2)

## Problema
La fase 2 de SPEC-0002 midió lo que `fraccionamiento` no ve. Revisó 40 celdas al azar sin alerta: entidad × proveedor × objeto × mes, con al menos 3 órdenes menores que juntas superan el tope. 14 tenían la pregunta en pie. De ahí salió que la regla ve ~53 % (IC95 43–65 %) de las celdas con pregunta.

Desde entonces nacieron cuatro reglas que miran la misma compra partida de otro modo:
- `fraccionamiento-repartido` (varios proveedores en el mes);
- `fraccionamiento-corte-de-mes` (un proveedor, partida por el cambio de mes);
- `fraccionamiento-repartido-corte-de-mes` (las dos cosas);
- `fraccionamiento-persona` (servicios de una persona con negocio).

Nadie ha medido cuánto de aquel 47 % que se escapa ven ahora. `estado.md` sigue diciendo «~53 %», como si solo existiera `fraccionamiento`.

## Qué se mide
Sobre las **40 celdas de control de la fase 2**, ya revisadas y selladas (semilla `spec0002-fraccionamiento-ca3-1`, commit `6f36d34`): cuántas quedan cubiertas por una alerta de las versiones vigentes de esas cuatro reglas. Se reutilizan sus cajas tal cual: no se revisa nada de nuevo.

**Cubierta**, fijado antes de calcular: alguna alerta de una de las cuatro reglas incluye al menos una orden de la celda. Es decir, una orden de la misma entidad, el mismo proveedor y el mismo objeto, emitida ese mes.
- En `fraccionamiento-repartido`, `fraccionamiento-corte-de-mes` y `fraccionamiento-repartido-corte-de-mes`, por las órdenes que forman la alerta (las mismas que muestran sus hojas).
- En `fraccionamiento-persona`, que no guarda sus órdenes, por entidad, proveedor y mes de la alerta, con objeto servicios.

Por cada celda cubierta se anota también cuántas de sus órdenes entran en alguna alerta. Es diagnóstico.

Estas celdas son de la **mitad de prueba** de `corrup-particion`. Así queda el cruce con lo ya revisado:
- Las muestras de `fraccionamiento-corte-de-mes` salieron de la mitad de ajuste de esa misma partición, en sus dos meses. No pueden ser estas celdas.
- `fraccionamiento-persona` no puede cubrirlas: el filtro `candidato` de `fraccionamiento` deja fuera los servicios de personas naturales.
- Las dos repartidas usan otra partición (`corrup-vinculos`), así que una de sus muestras pudo incluir una de estas celdas. Por eso `familia.py` dice, por celda cubierta, si la alerta que la cubre ya se revisó en una muestra de esa regla.

*(Corregido antes de calcular: la primera versión de este párrafo prometía comparar las 40 claves con las llaves de esas muestras. Esas claves se calculan con fórmulas distintas, así que la comparación no probaría nada.)*

## Medidas, fijadas antes de calcular
- **c**: de las 14 celdas con pregunta en pie (caja 4), cuántas quedan cubiertas. Se da con su IC95 exacto.
- **Sensibilidad de la familia**, con el método de la fase 2: (V + E·c) / (V + E).
  - V = 9 069 son las celdas vistas con pregunta: las 9 546 alertas de la v2 por su precisión de 0,95.
  - E = 8 170 son los escapes estimados: 23 344 × 14/40.
  - El intervalo sale de los extremos del de c y no propaga la incertidumbre de E, igual que en la fase 2.
- **Diagnóstico**: de las 26 celdas sin pregunta, cuántas quedan cubiertas. Una alerta sobre una celda sin pregunta no es por fuerza un error, porque la alerta puede juntar otras órdenes; solo se informa.

Esta spec no decide nada ni cambia ninguna regla. Si c sale bajo, se dice que las reglas nuevas no cierran el hueco de `fraccionamiento`. Si sale alto, `estado.md` da la sensibilidad de la familia junto a la de `fraccionamiento`.

## Criterios de aceptación
- [x] CA-1. El protocolo se sube a main antes de calcular (commit `ce04ffb`).
- [x] CA-2. `scripts/familia.py` calcula la cobertura de las 40 celdas por regla, sin nombres en su salida. Su prueba `scripts/pruebas/probar_familia.py` corre sin red y en CI.
- [x] CA-3. c con su IC95 y la sensibilidad de la familia, aquí, en `validacion.md` y en `estado.md`.

## Evidencia
**CA-1 y CA-2.** El commit `ce04ffb` subió el protocolo. El `cd3f1ec` subió `familia.py`, su prueba y la corrección del cruce con lo ya revisado, los dos antes de calcular; CI verde (ejecución `53201988991`). Resultado sin nombres, solo claves, cajas y conteos: [`familia-spec0022.resultado.json`](../muestras/familia-spec0022.resultado.json). Se hallaron las 40 celdas con la clave con que se sellaron. Ninguna alerta que cubre una celda se había revisado en una muestra anterior de su regla.

**CA-3, medida** (versiones vigentes: `fraccionamiento-repartido` v8, `fraccionamiento-corte-de-mes` v3, `fraccionamiento-repartido-corte-de-mes` v2 y `fraccionamiento-persona` v1):

| Celdas de control de la fase 2 | n | Cubiertas | IC95 exacto |
|---|---|---|---|
| **Con pregunta en pie** (c) | 14 | **5 (36 %)** | **13–65 %** |
| Sin pregunta (diagnóstico) | 26 | 3 | |

- **Por regla, entre las 14 con pregunta:** `fraccionamiento-repartido` cubre 4 y `fraccionamiento-corte-de-mes` 1. `fraccionamiento-repartido-corte-de-mes` y `fraccionamiento-persona` no cubren ninguna. Persona no podía, por construcción.
- **Sensibilidad de la familia:** **~70 % (59–83 %)**, frente al ~53 % (43–65 %) de `fraccionamiento` sola.
- **Cuántas órdenes de la celda entran** (diagnóstico). En 3 de las 5 cubiertas, la alerta incluye **una sola** orden de la celda: ve una parte de la compra, no la compra que la revisión juzgó. En las otras 2 incluye 2 y 3 órdenes. Con un criterio más estricto, de al menos 2 órdenes, serían 2 de 14 (IC95 2–43 %) y la sensibilidad de la familia, ~59 % (54–73 %). El criterio fijado es el de una orden; el estricto se da para que no se lea de más.

**Qué dice.** Las reglas nuevas cierran una parte del hueco de `fraccionamiento`, no todo. La mayor parte de lo que se escapa, y casi todo si se exige más de una orden, son compras de un solo proveedor en el mismo mes que la revisión juntó como una necesidad y el tema separa. Son las «variantes de la misma necesidad con otro nombre» de la fase 2. Las reglas nuevas no miran eso: miran otros proveedores y otros meses. Cerrar ese hueco es agrupar temas, como intentó la v3 de SPEC-0002 (fase 3), y eso pide su propia medida.

**Lo que esta medida no dice.** Son 14 celdas: el intervalo es ancho. Las cajas son de la revisión de la fase 2 (un agente), que no sabía de estas reglas. La sensibilidad hereda la aproximación de la fase 2, que no propaga la incertidumbre de los escapes y puede estar algo sobreestimada (ver la corrección a la fase 2 en SPEC-0002).
