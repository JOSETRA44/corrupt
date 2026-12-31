# SPEC-0002: medir la precisión de cada regla

Estado: aprobada como criterio en la Constitución (II.4); en curso · 2026-12-30

## Problema
Las ocho reglas son experimentales. Sin una medida, nadie puede saber cuánto confiar en una alerta.

## Criterios de aceptación
- [ ] CA-1. Cada regla tiene al menos 30 casos al azar revisados con documentos, con su semilla anotada en [`validacion.md`](../validacion.md).
- [ ] CA-2. Se publica la precisión con su intervalo del 95 %, no solo el porcentaje.
- [ ] CA-3. Se mide también **lo que la regla no ve**, sobre casos al azar que no alertaron.
- [ ] CA-4. La ficha muestra la medida, y la regla pasa a `validada` o se corrige.
- [ ] CA-5. Un cambio de versión invalida la medida anterior.

## Avance
| Regla | Casos | Nota |
|---|---|---|
| `postor-unico` | 8 | Acierta, pero pierde muchos. Espera a SPEC-0001 |
| `monto-crece` | 8 (v1) | Repetir con la v2 |
| `socios-comunes` | 1 | Espera a SPEC-0001 |
| Las otras cinco | 0 | Empezar por `fraccionamiento`, la de más alertas |

## Pistas
- `scripts/validar.py regla <id> 30` reúne los pasajes; decidir le toca a quien revisa.
- `fraccionamiento` no tiene documentos enlazados. Hay que leer las descripciones de las órdenes y, para confirmar, pedir los requerimientos.
- Otra vía es contrastar con informes de control ya publicados por la Contraloría.
- Se mide si el dato es cierto. Que haya irregularidad es otra pregunta y no la responde `corrup`.

## Pregunta para el dueño
¿Qué precisión mínima exige «validada»? La Constitución pide medirla, pero no fija el número.
