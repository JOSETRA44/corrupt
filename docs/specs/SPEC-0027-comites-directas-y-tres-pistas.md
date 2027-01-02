# SPEC-0027: comités, compras directas y tres pistas del usuario

Estado: fuentes conectadas; `evaluador-recurrente` **candidata, sin medir** · 2027-01-01

## De dónde sale
El usuario propuso partir de casos de la prensa: la reparación de tres helicópteros del Ejército, las visitas relacionadas con Backus y los controles arqueológicos. Un caso real enseña qué no vemos.

## Fuentes nuevas
Las rutas salen del [portal oficial de datos abiertos del OECE](https://bi.seace.gob.pe/pentaho/api/repos/%3Apublic%3Aportal%3Adatosabiertos.html/content) (sus enlaces «Descargar» llevan la ruta en base64). Todas bajo la misma base de CONOSCE, de 2018 a hoy.

| Tabla | Archivo | Qué añade |
|---|---|---|
| `comite` | `miembroscomite/AAAA/MIEMBROCOMITEAAAA_0.xlsx` | Quién evaluó cada convocatoria. En 2025 casi todas traen un solo nombre |
| `directa` | `adjudicaciones/AAAA/ADJUDICACIONES_CDAAAA_0.xlsx` | La **causa legal** de cada compra sin concurso, que el OECE no trae |
| `contrato_seace` | `contratos/AAAA/CONTRATOSAAAA_0.xlsx` | Vigencia prevista y registrada, y si hay resolución |

`directa` y `contrato_seace` se cargan desde un año antes del primer mes pedido. Por eso se ve ya 2023.

## Pista 1: los helicópteros
Lo que dice la fuente oficial (convocatoria 958589):
- Contratación directa del Ejército por **situación de emergencia**. Convocada el 2023-11-07, buena pro el 09, firmada el 10.
- US$ 20 331 751,65 (S/ 77 402 978,53). Debía terminar el 2024-08-13; el fin registrado es el 2026-09-18, y consta una resolución.

Coincide con lo publicado por [La República](https://larepublica.pe/politica/2026/11/04/contraloria-pide-al-ejercito-no-pagar-la-reparacion-de-3-helicopteros-hnews-186480), que cita a la Contraloría. Hay una investigación fiscal; no hay sentencia.

**Lo que la fuente muestra y las notas leídas no dicen.** De 2023 a 2026 hubo seis contrataciones de un millón de soles o más por emergencia cuyo objeto nombra mantenimiento mayor, preventivo o programado, *overhaul* o «mantenimiento aplicado». Es una búsqueda por palabras: puede faltar alguna. Tres son del Ejército, los tres de helicópteros, adjudicados de julio a noviembre de 2023: convocatorias 925683, 925850 y 958589, S/ 177,4 millones. Un mantenimiento así suele poder programarse, y la pregunta es qué lo volvió una emergencia. Puede haber respuesta: lo dirá la resolución que aprobó cada contratación. Con seis casos no se hace una regla.

### Dos reglas que parecían buenas y no lo son
- **«Emergencia que se alarga».** De 245 contratos de emergencia con fechas, 27 pasaron su fin en 180 días o más y al menos duplicaron el plazo. Al cruzarlos con las ampliaciones, 12 mencionan la *liquidación*, es decir, papeleo posterior; otros 13 dan motivos variados (suspensión, adicionales o solo «prorrogar la vigencia») y 2 no tienen ampliación registrada. `fin_registrado` **no mide el atraso**.
- **«Contrato resuelto, mala señal».** Hay 3 916 contratos con archivo de resolución. El primero que se leyó, de la misma empresa y otro contrato del Ejército, se resolvió por **fuerza mayor**: la pieza era irreparable. Sin leer la causa, la regla acusaría a quien no falló.

## Pista 2: las visitas
No se pudo comprobar nada sobre Backus. El registro de visitas del Ejecutivo pide un captcha por consulta, según el código de otro proyecto que lo estudió, y `corrup` no elude captchas (Constitución IV); los resuelve la persona (DEC-0004). El portal nacional de datos abiertos respondió 418 a un programa.
- [ ] CA-V1. El usuario descarga el registro con su navegador y `corrup` lo lee de ese archivo.
- [ ] CA-V2. Una visita se cruza con empresas por nombre **solo como pista**: coincidir en el nombre no prueba identidad (Constitución III.2).

Una visita antes de una decisión es una coincidencia en el tiempo, no una prueba de influencia.

## Pista 3: normas que quitan controles
El DL 1759 exonera del CIRAS y del PMAR a ciertos trabajos, según la prensa. El Ministerio de Cultura lo limita a expropiaciones fuera de áreas con bienes prehispánicos o posteriores. No es una compra: necesita una fuente de normas (El Peruano) y preguntas de otro tipo. Queda en el rumbo abierto.

## `evaluador-recurrente`: candidata
[Carpeta](../candidatas/evaluador-recurrente/). De 8 932 personas con seis o más concursos evaluados en una entidad, hay 46 parejas de entidad y proveedor en que este gana al menos el 40 % con esa persona (cuatro o más veces) y como mucho el 10 % sin ella.

**No entra todavía.** La explicación inocente es fuerte: quien sabe de reactivos evalúa siempre reactivos. Antes de medir:
- [ ] CA-E1. Comparar con concursos del mismo tipo de bien evaluados por otros.
- [ ] CA-E2. Criterio y sello subidos antes de revisar. Ya se vieron las parejas y sus objetos al explorar: hay que decirlo.
