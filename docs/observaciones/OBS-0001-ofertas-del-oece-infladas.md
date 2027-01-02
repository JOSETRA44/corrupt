---
id: OBS-0001
severidad: alta
estado: cerrada
afecta: postor-unico, socios-comunes, ADR 0002
abierta: 2026-12-30
---

# OBS-0001: `numberOfTenderers` cuenta más postores que ofertas hubo

## Evidencia
El SEACE publica por proceso un «Reporte de presentación de propuesta» con el RUC, la fecha y la hora de cada oferta. Se comparó con `numberOfTenderers` en procesos competitivos adjudicados, de 1 a 8 postores, elegidos al azar (orden `md5('of1' || ocid)`):

| Resultado | Procesos |
|---|---|
| El reporte muestra **menos** ofertas que el OECE | 20 de 21 |
| Coinciden | 1 de 21 |
| El reporte muestra más | 0 de 21 |
| Una sola oferta en el reporte y más de un postor en el OECE | 12 de 21 |

Hubo otros 10 que no se pudieron leer porque el SEACE empezó a rechazar las descargas.

Se repite con `python -I -X utf8 scripts/validar.py ofertas 21` (con `--solo-local` si ya están guardados).

En dos procesos de **comparación de precios**, un método que las reglas no miran, sí coincidieron.

En `1125810`, el reporte de evaluación técnica, un documento distinto, también nombra a 2 postores donde el OECE cuenta 4. El acta, escaneada, parece listar más participantes que esos 4.

## Qué no se sabe
- **Qué cuenta exactamente el OECE.** No son las ofertas del reporte y, en ese caso, tampoco parecen ser todos los participantes registrados.
- Si el reporte omite ofertas retiradas o no válidas. Solo se contrastó con otro documento en un proceso.

## Por qué importa
- `postor-unico` ve 1 622 casos y, según esta muestra, se le escapan muchos más. Lo que sí señala se sostiene: 8 de 8.
- `socios-comunes` decía que dos empresas competían «entre N ofertas». Puede que una de ellas nunca ofertara. Eran 5 506 afirmaciones sobre empresas concretas sin esa comprobación.
- El ADR 0002 lo dio por comprobado porque dos campos **de la misma fuente** coincidían en el 98,9 %.

## Hecho
Las dos reglas pasan a la versión 2: dicen «postores según el OECE», advierten que falta confirmarlo y explican el límite. **La detección sigue igual**: solo cambió lo que se afirma.

## Actualización, 2027-01-01
`socios-comunes` v3 ya usa quién ofertó de verdad, con el «Listado de ofertantes» de CONOSCE. `postor-unico` sigue con el número del OECE: la v3 con ofertas reales no pasó su muestra ([SPEC-0023](../specs/SPEC-0023-unico-ofertante.md)). Parte de lo que se le escapa lo ve `unico-repetido`, que sí usa quién ofertó.

## Cierre, 2027-01-01
`postor-unico` v4 también usa quién ofertó de verdad ([SPEC-0024](../specs/SPEC-0024-comparar-por-texto-y-pagar-tarde.md)). Ninguna regla depende ya del número de postores del OECE. La columna `proceso.ofertas` sigue existiendo y sigue engañando: su nombre se cambia en [SPEC-0001](../specs/SPEC-0001-ofertas-reales.md), CA-6.
