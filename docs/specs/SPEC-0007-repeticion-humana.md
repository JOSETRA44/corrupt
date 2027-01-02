# SPEC-0007: que una persona repita 20 casos por regla

Estado: **lista para ejecutar** · 2027-01-01 · La hoja está preparada y sellada; falta que una persona la revise

## Problema
Todas las medidas de precisión del proyecto las hizo un agente:
- `fraccionamiento` v2: 38 de 40;
- `fraccionamiento-repartido` v1: 42 de 50;
- las muestras de SPEC-0005.

Cada una dice lo mismo: «falta que una persona repita al menos 20 casos». Sin esa repetición no se sabe si el criterio del agente coincide con el de una persona, y ninguna regla puede pasar a `validada` (Constitución II.4). Preparar la repetición no necesita a nadie; revisarla sí necesita a una persona.

## Qué se hace
`scripts/repetir.py preparar` toma, de cada regla medida, 20 casos al azar de su muestra sellada:
- de `fraccionamiento`, los de la muestra de la v2;
- de `fraccionamiento-repartido`, los de la rama candidata.

Los orden por `md5(semilla|regla|clave)` y los pone en una hoja nueva, en dos partes, cada una con su criterio. **La hoja no muestra lo que decidió el agente**, ni su caja ni su nota. El texto de cada caso es el mismo que vio el agente.

## Protocolo, fijado antes de que nadie revise
- **Semilla:** `spec0007-repeticion-1`. 40 casos: A01–A20 (`fraccionamiento`) y B01–B20 (`fraccionamiento-repartido`).
- **Sello:** [`repeticion-spec0007-repeticion-1.sello.json`](../muestras/repeticion-spec0007-repeticion-1.sello.json), con las huellas de la hoja, la llave, el script y los sellos de origen.
- **Revisión:** la persona anota en `revision.csv` una caja por caso:
  1. dato incorrecto;
  2. regla mal aplicada o sin pregunta;
  3. explicación inocente visible;
  4. pregunta en pie.

  Usa el criterio de la parte: [SPEC-0002, fase 1](SPEC-0002-validar-reglas.md#fase-1) para la A y la [confirmación de SPEC-0005](SPEC-0005-vinculos.md#confirmacion) para la B. No abre `llave.json` hasta terminar.
- **Medidas, por regla:**
  - acuerdo en «pregunta en pie o no» entre persona y agente, con su IC95 exacto;
  - kappa de Cohen;
  - pregunta en pie según la persona, con su IC95.
- **Regla de decisión:** la medida del agente se da por **repetida** para una regla si la persona coincide en al menos **17 de 20** casos (85 %). Si no, queda **en duda**. En ese caso [validación](../validacion.md) lo dice junto a la cifra, y los desacuerdos se listan por clave, sin nombres.

## Parte C: el tramo que pasó por un caso (añadida el 2027-01-01)
[SPEC-0011](SPEC-0011-repartida-v5.md) amplió `fraccionamiento-repartido` a celdas de 4 a 6 proveedores con 41 de 50, un caso por encima del umbral. Es la medida donde más vale una persona. Hay una segunda hoja, que no cambia la primera:
- semilla **`spec0007-repeticion-c-1`**, 20 casos de la muestra de SPEC-0011 ([sello](../muestras/repeticion-spec0007-repeticion-c-1.sello.json));
- se prepara con `repetir.py preparar spec0007-repeticion-c-1 20 --partes=C` y se abre igual;
- la misma regla de decisión: repetida si la persona coincide en 17 de 20.

La hoja 1 se regeneró con el script nuevo y dio la misma huella que su sello (`11c5cbea…`).

## Parte D: la regla nueva del cambio de mes (añadida el 2027-01-01)
[SPEC-0014](SPEC-0014-corte-de-mes-v2.md) hizo nacer `fraccionamiento-corte-de-mes` con 43 de 50, tres casos por encima del umbral, y su criterio suma una regla (la 9: que cada orden cubra un mes distinto no rompe la necesidad). Es una lectura que una persona podría hacer distinto. Hay una tercera hoja, que no cambia las otras dos:
- semilla **`spec0007-repeticion-d-1`**, 20 casos de la muestra de SPEC-0014 ([sello](../muestras/repeticion-spec0007-repeticion-d-1.sello.json)), con el criterio de [SPEC-0013](SPEC-0013-corte-de-mes.md);
- se prepara con `repetir.py preparar spec0007-repeticion-d-1 20 --partes=D` y se abre igual;
- la misma regla de decisión: repetida si la persona coincide en 17 de 20.

Con el script nuevo, las hojas 1 y C se regeneraron y dieron las huellas de sus sellos (`11c5cbea…` y `803caf78…`).

## Parte E: la regla del cruce entre proveedores y cambio de mes (añadida el 2027-01-01)
[SPEC-0017](SPEC-0017-repartida-corte-de-mes.md) hizo nacer `fraccionamiento-repartido-corte-de-mes` con 43 de 50, también tres casos por encima del umbral. Una cuarta hoja, que no cambia las otras:
- semilla **`spec0007-repeticion-e-1`**, 20 casos de la muestra de SPEC-0017 ([sello](../muestras/repeticion-spec0007-repeticion-e-1.sello.json)), con el criterio de esa spec;
- se prepara con `repetir.py preparar spec0007-repeticion-e-1 20 --partes=E` y se abre igual;
- la misma regla de decisión: repetida si la persona coincide en 17 de 20.

Con el script nuevo, las hojas 1, C y D dan las huellas de sus sellos.

## Partes F, G y H: las tres reglas de competencia entre oferentes (añadidas el 2027-01-02)
[SPEC-0034](SPEC-0034-ganadores-se-turnan-v2.md), [SPEC-0035](SPEC-0035-oferta-de-resguardo.md) y [SPEC-0036](SPEC-0036-consorcio-y-oferta-propia.md) hicieron nacer tres reglas que leen solo CONOSCE. Dieron 49, 49 y 50 de 50. Son las cifras más altas del proyecto, y todas las revisó un agente. Son tres hojas más, que no cambian las anteriores:

| Parte | Regla | Semilla | Casos de la muestra | Sello |
|---|---|---|---|---|
| F | `ganadores-se-turnan` v2 | **`spec0007-repeticion-f-1`** | 20 de los 50 de SPEC-0034 | [sello](../muestras/repeticion-spec0007-repeticion-f-1.sello.json) (hoja `71fd283f…`) |
| G | `oferta-de-resguardo` | **`spec0007-repeticion-g-1`** | 20 de los 50 de SPEC-0035 | [sello](../muestras/repeticion-spec0007-repeticion-g-1.sello.json) (hoja `24d344c9…`) |
| H | `consorcio-y-oferta-propia` | **`spec0007-repeticion-h-1`** | 20 de los 50 de SPEC-0036 | [sello](../muestras/repeticion-spec0007-repeticion-h-1.sello.json) (hoja `53f5a1fd…`) |

- **Casos revisados por el agente.** Son los mismos que vio el agente, y no casos nuevos: la repetición mide si una persona llega a lo mismo **en los mismos casos**. La persona no ve la caja ni la nota del agente, ni la respuesta esperada. Se prepararon con `repetir.py preparar <semilla> 20 --partes=F` (G o H).
- **Regla de decisión, fijada antes de que nadie repita.** La de la parte A: la cifra del agente se da por **repetida** si la persona coincide en «pregunta en pie o no» en al menos **17 de 20**. Si no, queda **en duda**, y [validación](../validacion.md) lo dice junto a la cifra.
- **Parte H, además.** La revisión del agente solo comprobó que el dato se sostiene: que la empresa y su consorcio figuran los dos como postores. Una persona puede hacer lo que el agente no pudo, que es abrir el acta del ítem en el SEACE con su navegador. La hoja pide anotar en la nota «acta: dos ofertas», «acta: una» o «acta: no vista». Regla fijada aquí: si **alguna** acta vista muestra una sola oferta de la empresa, la cifra de SPEC-0036 queda en duda aunque haya 17 de 20 de acuerdo. Las actas no son obligatorias: la parte H vale sin ellas, con la regla de 17 de 20.
- **Tiempo.** Unos 20 minutos por parte. La H toma unos 40 si se abren las actas.
- Con el script nuevo, las hojas 1, C, D y E siguen dando las huellas de sus sellos (`11c5cbea…`, `803caf78…`, `31511e88…` y `3f871573…`).

## Cómo ejecutarla (unos 40 minutos, más unos 20 por cada parte C a H)
1. En el equipo donde están las muestras (`CORRUP_MEDIR`; aquí, `~/corrup-datos/medir`), abrir `muestras/repeticion-spec0007-repeticion-1/hoja.md` y, después, `muestras/repeticion-spec0007-repeticion-c-1/hoja.md` `muestras/repeticion-spec0007-repeticion-d-1/hoja.md`, `muestras/repeticion-spec0007-repeticion-e-1/hoja.md` y las de las partes F, G y H (`repeticion-spec0007-repeticion-f-1`, `-g-1` y `-h-1`). Llevan nombres de entidades: no se publican.
2. Llenar `revision.csv` en esa misma carpeta (ya trae los 40 casos y las columnas).
3. Ejecutar `python -I -X utf8 scripts/repetir.py abrir <carpeta>`. Comprueba la llave contra el sello y escribe `resultado.json`, sin nombres, para publicar.

En otro equipo, la hoja se regenera igual con `repetir.py preparar spec0007-repeticion-1 20` si están las dos hojas selladas de origen. Solo están en este equipo: no se publican, porque llevan nombres.

## Criterios de aceptación
- [x] CA-1. `repetir.py preparar` genera la hoja sin la decisión del agente, con el texto original de cada caso, y la sella.
- [x] CA-2. `scripts/pruebas/probar_repetir.py`, sin red y en CI, comprueba CA-1, que la revisión incompleta no se abre, y que el acuerdo, el kappa, el umbral de 17 de 20 y la lista de desacuerdos son correctos.
- [ ] CA-3. Una persona revisa los 40 casos (y los 20 de cada parte de la C a la H), y el resultado se publica con el veredicto por regla. **Depende de una persona; el agente no puede hacerlo.**

## Fuera de alcance
- Que el agente rellene la hoja: sería medirse a sí mismo.
- Las muestras de SPEC-0005: su regla no nació.
