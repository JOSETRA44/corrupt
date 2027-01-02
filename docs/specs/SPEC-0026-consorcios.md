# SPEC-0026: ver dentro de los consorcios

Estado: criterio fijado, **sin contrastar** · 2027-01-01 · Resuelve parte de [OBS-0002](../observaciones/OBS-0002-consorcios-invisibles.md)

## Problema
Un consorcio gana con un código del SEACE, no con un RUC. Ninguna regla veía a sus integrantes, y en obras hay consorcios en el 91 % de los procesos adjudicados.

## Fuente
CONOSCE, `consorcios/AAAA/CONSORCIOAAAA_0.xlsx` (1,0 a 1,2 MB por año): `AÑO, RUC_CONSORCIO, CONSORCIO, RUC_MIEMBRO, MIEMBRO`. Va a la tabla `consorcio`. El nombre de la carpeta se encontró en el código público de otro proyecto.

| Año de la buena pro | Códigos ganadores llamados «consorcio» | Con integrantes |
|---|---|---|
| 2024 | 12 424 | 11 178 (90 %) |
| 2025 | 14 895 | 13 426 (90 %) |
| 2026 | 14 802 | 12 278 (83 %) |

- El archivo se llama «Consorcios adjudicados»: trae a los ganadores. De la mayoría de los que solo ofertaron no se sabe quién los integra. Por eso `socios-comunes` **no** puede extenderse a ellos con esta fuente.
- El mismo código tiene siempre los mismos integrantes, aunque salga en dos años.

## `proveedor-sancionado` v3
La v2 solo miraba al proveedor que gana con su RUC. La v3 mira también a cada integrante del consorcio ganador y lo dice en el detalle. Las 18 alertas de la v2 salen idénticas; se suman 20.

### Criterio (fijado antes de abrir los documentos)
Se revisan **las 20**, no una muestra. Las filas ya se habían visto al explorar; lo que no se ha visto son los documentos. Cada una se contrasta con los documentos de buena pro o de presentación del SEACE, que no salen de CONOSCE:
- **En pie**: el documento nombra al sancionado, por RUC o razón social, como parte del consorcio ganador, y la oferta se presentó con la sanción ya en vigor.
- **Dudosa**, cuenta en contra: no se puede leer el documento, o la oferta se presentó antes de la sanción.
- **Dato incorrecto**: el documento nombra a otros integrantes.

Se adopta si al menos 16 de 20 están en pie contando las dudosas en contra, y ningún dato es incorrecto.
