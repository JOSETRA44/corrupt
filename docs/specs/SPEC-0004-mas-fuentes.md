# SPEC-0004: más fuentes, dentro y fuera de las compras

Estado: borrador · 2026-12-30 · Cada bloque tendrá su propia spec al empezar

## Problema
Con las fuentes actuales no se ve a los consorcios, a los comités ni a los funcionarios, y todo se limita a compras.

## Bloque A: lo que CONOSCE ya publica
Acceso probado con otros archivos del mismo sitio. El diccionario (`reportes/Diccionario.xlsx`, leído el 2026-12-31) describe 23 conjuntos, entre ellos «Listado de ofertantes», «Consorcios adjudicados» (con `RUC_MIEMBRO`, útil para OBS-0002), miembros de comité, nulidades, desiertos, penalidades y arbitrajes. No trae las rutas de descarga: salvo el propio diccionario, el contenido sigue **sin explorar**.

| Archivo | Para qué serviría |
|---|---|
| `Diccionario.xlsx` | Leerlo primero: explica las columnas |
| Postores | Quizá resuelva SPEC-0001 sin descargar documentos |
| Consorcios | Conectado: integrantes con RUC ([SPEC-0026](SPEC-0026-consorcios.md)) |
| Miembros de comité (conectado, [SPEC-0027](SPEC-0027-comites-directas-y-tres-pistas.md)) | Quién evalúa, y si se repite con el mismo ganador |
| Penalidades, multas, inhabilitaciones | Historial de cumplimiento |

- [ ] CA-A1. Antes de crear tablas, un documento dice qué trae cada archivo, desde qué fecha y qué lo contradice.
- [ ] CA-A2. Las fotos de sanciones y socios se conservan con su fecha (paga DT-009).

## Bloque B: otros dominios
Congreso, obras, declaraciones juradas y aportes de campaña. De ninguno se ha comprobado aún el acceso ni el formato.

- [ ] CA-B1. Cada dominio empieza midiendo: qué se publica, en qué formato, si acepta programas y qué dice su licencia.
- [ ] CA-B2. Entra como fuente y reglas nuevas. Si obliga a cambiar `dominio`, hace falta un ADR: hoy ese núcleo solo conoce meses, RUC y reglas, y `alerta` se identifica por OCID, que fuera de las compras no existe.
- [ ] CA-B3. Personas: nunca se da por cierto un vínculo por coincidencia de nombre (Constitución III.2).
- [ ] CA-B4. Las mismas reglas para todos los partidos y cargos.

## Fuera de alcance
SUNAT mientras bloquee a los programas. Redes sociales y datos filtrados.
