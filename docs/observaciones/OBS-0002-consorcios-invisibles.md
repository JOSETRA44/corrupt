---
id: OBS-0002
severidad: media
estado: abierta (en parte resuelta)
afecta: socios-comunes, proveedor-sancionado, proveedor-nuevo, corrup_proveedor
abierta: 2026-12-30
---

# OBS-0002: las reglas no ven a los integrantes de un consorcio

## Evidencia
Consulta sobre la tabla `postor`, 2024 a 2026:
- 129 676 participaciones de consorcios llevan un código que no es un RUC, en 64 744 procesos. Otras 16 245 empresas con «consorcio» en el nombre sí tienen forma de RUC.
- En **obras**, 19 926 de 21 984 procesos adjudicados (91 %) tienen algún consorcio. En servicios es el 41 % y en bienes el 12 %.

Los cruces con socios y sanciones usan el RUC, así que esos participantes quedan fuera en silencio.

## Por qué importa
Una empresa sancionada o vinculada con su competidora puede participar dentro de un consorcio sin que salte ninguna alerta. Donde más ocurre es en obras.

## Avance (2027-01-01)
Conectado el archivo de consorcios de CONOSCE ([SPEC-0026](../specs/SPEC-0026-consorcios.md)). Los integrantes se ven en el expediente, el informe y el perfil del proveedor. Ninguna **regla** los usa todavía: la v3 de `proveedor-sancionado` no pasó su criterio. De los consorcios que no ganaron se sigue sin saber quién los integra.

## Propuesta original
Los integrantes del ganador, con su RUC, están en el «Reporte de otorgamiento de buena pro» (visto en `1125810`). CONOSCE publica además un archivo de consorcios sin explorar. Conviene mirar primero ese archivo, que evita descargar documentos: [SPEC-0004](../specs/SPEC-0004-mas-fuentes.md).
