# SPEC-0026: ver dentro de los consorcios

Estado: **fuente conectada; `proveedor-sancionado` v3 no pasó** (sigue la v2) · 2027-01-01 · Resuelve parte de [OBS-0002](../observaciones/OBS-0002-consorcios-invisibles.md)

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
La v2 solo miraba al proveedor que gana con su RUC. La v3 mira también a cada integrante del consorcio ganador y lo dice en el detalle. Las 18 alertas de la v2 salían idénticas; se sumaban 20, en consorcios que ganaron S/ 93,1 millones.

### Criterio (fijado antes de abrir los documentos)
Se revisan **las 20**, no una muestra. Las filas ya se habían visto al explorar; lo que no se ha visto son los documentos. Cada una se contrasta con los documentos de buena pro o de presentación del SEACE, que no salen de CONOSCE:
- **En pie**: el documento nombra al sancionado, por RUC o razón social, como parte del consorcio ganador, y la oferta se presentó con la sanción ya en vigor.
- **Dudosa**, cuenta en contra: no se puede leer el documento, o la oferta se presentó antes de la sanción.
- **Dato incorrecto**: el documento nombra a otros integrantes.

Se adopta si al menos 16 de 20 están en pie contando las dudosas en contra, y ningún dato es incorrecto.

### Resultado
**No pasó: 10 de 20 en pie; pedía 16.** El criterio se subió en `3f73e0b`, antes de abrir los documentos.

- **Identidad: 20 de 20 correctas.** Los documentos del SEACE nombran al sancionado en el consorcio ganador. La fuente es fiable.
- **Fechas: 10 dudosas.** El consorcio presentó su oferta antes de que empezara la sanción, hasta un año antes. Ganó con la sanción ya en vigor, pero no se sabe qué pudo ver el comité.

En pie (`ocds-dgv273-seacev3-…`): 1094118, 1110189, 1122409, 1125036, 1129955, 1138235, 2024-50-222, 2025-137923-28, 2025-33-65, 2025-698-12. Estar en pie significa que la pregunta procede. Una medida judicial pudo suspender la sanción, y eso no se comprobó.

**v4 candidata** ([carpeta](../candidatas/proveedor-sancionado-v4/)): exige que el consorcio presentara su oferta con la sanción en vigor. Da esas 10, pero se diseñó después de verlas: no es una medida. Entra si se sostiene en casos nuevos, al cargar más meses.

**La v2 vigente tiene la misma duda.** De sus 18 alertas, 7 ofertaron antes de la sanción, 6 después y de 5 no hay fecha. Su ficha ya lo declara como explicación inocente.

Mientras tanto el hecho no se esconde: `corrup expediente` e `informe` muestran los integrantes del consorcio ganador con sus sanciones y fechas, y `corrup proveedor` lista lo ganado en consorcio.

## Una trampa: la misma oferta, dos veces
En 302 ítems de la tabla `oferta`, una empresa y un consorcio que integra figuran como ofertantes distintos. Parecía una empresa compitiendo consigo misma. **No lo es**: en 10 de 11 reportes de presentación leídos hay una sola oferta, con el RUC de la empresa y el nombre del consorcio. El otro no muestra ninguno de los dos códigos. Por eso no hay regla.

Importa al contar competidores: en 20 ítems, las dos ofertas de CONOSCE son una. `postor-unico` y `unico-repetido` no los ven como de un solo postor ([OBS-0003](../observaciones/OBS-0003-oferta-duplicada-del-consorcio.md)).

## DT-002
`proceso.ofertas` pasa a `postores_oece` y `procesos_ofertados` a `procesos_en_lista_oece`. Una base anterior se adapta sola al abrirla.
