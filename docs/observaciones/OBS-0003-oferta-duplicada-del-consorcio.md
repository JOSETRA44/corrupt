---
id: OBS-0003
severidad: baja
estado: abierta
afecta: postor-unico, unico-repetido
abierta: 2027-01-01
---

# OBS-0003: CONOSCE cuenta dos veces la oferta de algunos consorcios

## Evidencia
En 302 ítems de `oferta` figuran a la vez una empresa (con su RUC) y un consorcio que ella integra (con su código). Se leyeron 11 reportes de presentación del SEACE: en 10 hay una sola oferta, a nombre del consorcio y con el RUC de la empresa. En el otro (`1054919`) no aparece ninguno de los dos códigos.

Solo se puede ver cuando se conocen los integrantes, es decir, casi siempre en el ganador. Puede haber más.

## Por qué importa
- En 20 ítems, lo que parece dos ofertas es una: las reglas de postor único no los ven.
- Quien cruce `oferta` con `consorcio` creerá que una empresa compitió consigo misma. Es falso.

## Propuesta
Contar como una sola oferta la de la empresa y la de su consorcio en el mismo ítem. Cambia `postor-unico` y `unico-repetido`, así que exige versión nueva y medida. Con 20 ítems no urge.
