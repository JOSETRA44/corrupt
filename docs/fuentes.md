# Fuentes

«Conectada» significa que `corrup sync` la carga. Comprobado entre el 2026-12-28 y el 2026-12-30.

| Fuente | Estado | Formato | Acceso |
|---|---|---|---|
| OECE, contrataciones abiertas | conectada | ZIP con JSON OCDS por mes, ~27 MB | Rechaza el identificador por defecto de herramientas como curl y también a GitHub Actions |
| CONOSCE: sanciones | conectada | CSV | Sin restricciones, también desde la nube |
| CONOSCE: conformación jurídica (socios) | conectada | CSV, ~230 MB | Igual |
| CONOSCE: órdenes de compra | conectada | XLSX por mes | Igual |
| CONOSCE: listado de ofertantes | conectada | XLSX por año, 6–10 MB | Igual |
| SEACE: documentos | a pedido | PDF, ZIP, RAR, DOCX | Rechaza ráfagas: ver [incidente](incidentes/2026-12-30-seace-rechaza-descargas.md) |
| SUNAT: consulta RUC | **bloqueada** | web | HTTP 403 a programas. No se elude |

## OECE
- Base: `https://contratacionesabiertas.oece.gob.pe/api/v1/file/seace_v3/{json|sha}/AAAA/MM/`.
- La huella oficial es del **JSON interior**, no del ZIP.
- Los meses cerrados también cambian: se compara la huella, no la fecha.
- En la carga de 2024 a 2026 ningún OCID se repite entre meses.

- Cada mes se recarga entero mientras puede cambiar (hasta 45 días después del cierre). Desde DT-010, `version_oece` guarda lo que cambió en cada recarga: las filas que salieron («baja») y las que entraron («alta»), como JSON, con la fecha y las huellas de las dos versiones. La versión anterior es la vigente sin las altas y con las bajas. Los archivos crudos se siguen borrando tras cargarlos.

## CONOSCE
- Base: `https://conosce.osce.gob.pe/buscador/assets/67ae6c4a/reportes`. El tramo `67ae6c4a` parece generado por el sitio y puede cambiar. Si todo CONOSCE falla a la vez, búscalo en el portal y usa `CORRUP_CONOSCE`.
- Los CSV separan con `|`, no usan comillas y vienen en **Windows-1252**, no en UTF-8 ni latin-1.
- Sanciones y socios son una foto de **hoy**. La de sanciones trae también las cumplidas en los últimos años: la del 2026-12-26 tenía 6 886 de 9 802 filas ya vencidas, la más antigua terminada el 2022-12-26. Lo anterior desaparece. Un `FECHA_FIN` vacío (1 104 filas) no dice si la sanción es definitiva. Desde DT-009, `corrup` guarda la historia de cada lista en `sancion_historia` y `socio_historia`: cada fila con `visto_desde` (primera carga en que apareció) y `visto_hasta` (primera carga en que ya no estaba, o NULL si sigue). Lo publicado antes de la primera carga con `corrup` no se puede recuperar.
- Las órdenes de un mes siguen cambiando semanas después; por eso se vuelven a bajar hasta 45 días tras el cierre.
- **Ofertantes** (`postor/AAAA/POSTORAAAA_0.xlsx`, tabla `oferta`): una fila por convocatoria, ítem y ofertante. Sus trampas:
  - El año es el de la convocatoria. El enlace con un proceso es la convocatoria: el `adjudicacion_id` del OECE empieza por ella (`1116814-…`) y los OCID recientes terminan en ella (`…-seacev3-1116814`). Un OCID como `2025-2406-329` solo se enlaza si hubo adjudicación.
  - Un consorcio viene con su código del SEACE (7 cifras), no con el RUC de sus integrantes.
  - Cuando un ítem se convoca de nuevo, la convocatoria nueva trae solo ese ítem; el reporte del SEACE sigue mostrando los del concurso original.
  - Falta cerca del 8 % de los procesos competitivos adjudicados, y más de la mitad en el último mes. Sin filas no hay «cero ofertas»: no se sabe.
- **Consorcios** (`consorcios/AAAA/CONSORCIOAAAA_0.xlsx`, tabla `consorcio`): integrantes de los consorcios que ganaron, por código del SEACE. Hay también un `.csv`, pero el de 2025 era más viejo que el `.xlsx`. Algunos integrantes llevan un código que no es un RUC peruano (`99…`, `L0…`).
- **Comités, directas y contratos** (tablas `comite`, `directa`, `contrato_seace`): [SPEC-0027](specs/SPEC-0027-comites-directas-y-tres-pistas.md). `fin_registrado` **no mide el atraso**: varias entidades lo mueven para registrar la liquidación.
- El **portal oficial** (`https://bi.seace.gob.pe/pentaho/api/repos/%3Apublic%3Aportal%3Adatosabiertos.html/content`) enlaza los veinte conjuntos. El último parámetro de cada «Descargar» es la ruta en base64.
- Sin conectar en la misma base: `nulos/`, `desiertos/`, `arbitraje/`, `ampliaciones/`, `proveedores/`, `pronunciamientos/` y `convocatorias/` por año; `penalidades/penalidades.csv`, `inhabilitaciones/inhabilitaciones_judiciales.csv`, `sancionados/sancionados_multa.csv`, `entidadescontratantes/entidades_contratantes.csv` y `Diccionario.xlsx` con las columnas ([SPEC-0004](specs/SPEC-0004-mas-fuentes.md)).
- `Diccionario.xlsx` está en la raíz de `reportes/`, pero no da rutas. La página `/buscador/` no lista archivos. No adivines rutas: sácalas del portal oficial.

- Desde DT-008, si una lista cambia (falta una columna que se usa, fechas que ya no se leen, menos de la mitad de filas, o un 404 donde antes cargaba), `sync` la marca `fuente_cambio` y conserva la foto anterior. Las columnas nuevas se cargan y quedan en `aviso_fuente`. Si el cambio es legítimo, hay que adaptar `Lista` en `crates/infra/src/conosce.rs`.

- **Buena pro por ítem** (`adjudicaciones/{año}/ADJUDICACIONES{año}_0.xlsx`, tabla `buena_pro`, fuente `buenapro`). Trae la entidad, el tipo de procedimiento, la descripción del ítem, el valor referencial y lo adjudicado en soles, el RUC ganador y las fechas. Se carga como las ofertas. No necesita el OECE (SPEC-0031, SPEC-0034).

## SEACE
- Los enlaces salen de la tabla `documento`: 1,23 millones en `prod1.seace.gob.pe` y 0,33 millones en `prod4.seace.gob.pe:9000` (contratos y anexos).
- Títulos útiles, con cuántos ZIP o PDF hay de cada uno:

| Título | Cantidad | Contiene |
|---|---|---|
| Documentos de Presentación de Propuestas | 176 185 | Reporte del sistema: RUC, nombre, fecha y hora de **cada oferta** |
| Documentos de Calificación y Evaluación | 138 205 | Cuadros y reportes: admitidos, descalificados, puntaje, precio |
| Documentos de Otorgamiento de Buena Pro | 216 908 | Acta y reporte, con los **integrantes del consorcio** ganador |
| Archivos del contrato | 210 025 | El contrato, a menudo escaneado |
| Archivos del adicional, de la ampliación, del complementario | ~44 000 | Lo que explica un monto que crece |

- También hay RAR y DOCX (unas 63 000 bases). Desde DT-006 los DOCX se leen por la misma vía que un PDF, sueltos o dentro de un ZIP, con dos diferencias. Sus imágenes pasan por OCR solo si son PNG o JPEG: una página que solo tiene otra clase de imagen sale sin texto, y la lectura, `parcial`. Y los encabezados, pies de página y notas se añaden al texto: los dos primeros en la página 1 y cada nota en la página que la llama. Los RAR y los `.doc` antiguos se guardan, pero no se leen.

## Registro de visitas (archivo de la persona)
El registro de visitas del Ejecutivo pide un captcha por consulta, y `corrup` no lo elude (Constitución IV, DEC-0004). La persona lo baja con su navegador y `corrup visitas <archivo>` lo carga en la tabla `visita` ([SPEC-0030](specs/SPEC-0030-registro-de-visitas.md)). Acepta xlsx, xls, ods y CSV (UTF-8 o Windows-1252), reconoce las columnas por su nombre y no guarda los números de documento. Nunca se vio aquí un archivo real: si uno no carga, el mensaje dice qué columna no encontró, y se añade el sinónimo con su prueba. Una visita es una coincidencia en el tiempo, no una prueba de influencia, y cruzarla con empresas por nombre es solo una pista: `corrup visitantes` lista las visitas cuya institución se llama como una empresa (RUC 20) que contrata con el Estado, con todos los RUC que comparten ese nombre y sus órdenes de los 90 días alrededor ([SPEC-0032](specs/SPEC-0032-visitas-y-empresas.md)).

## Lo que ninguna fuente publica como dato
Precio de las ofertas perdedoras, adendas, firmantes, fecha de creación de la empresa y sanciones ya cumplidas.
