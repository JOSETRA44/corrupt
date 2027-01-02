# SPEC-0030: leer el registro de visitas desde un archivo que baja la persona

Estado: **en curso** · 2027-01-02 · Sigue a la pista 2 de [SPEC-0027](SPEC-0027-comites-directas-y-tres-pistas.md)

## Problema
SPEC-0027 dejó abierta la pista de las visitas. El registro de visitas del Ejecutivo pide un captcha por consulta, y `corrup` no elude captchas: los resuelve la persona (Constitución IV, DEC-0004). El portal nacional de datos abiertos respondió 418 a un programa. La salida es la de CA-V1: la persona baja el registro con su navegador y `corrup` lo lee de ese archivo.

## Lo que no se sabe
No hay en este repositorio un ejemplo del archivo, y no se descargó ninguno: pediría resolver el captcha. Por eso el lector **no supone un formato**:
- reconoce las columnas por su nombre, con sinónimos;
- busca la fila de cabecera entre las primeras 20, porque una exportación puede traer un título encima;
- si falta lo esencial, se niega y nombra lo que falta, sin cargar nada.

Cuando la persona baje un archivo real, puede que haya que añadir un sinónimo. Eso se corrige en una línea y con su prueba.

## Qué hace
`corrup visitas <archivo>` lee un xlsx, xls, ods o CSV y lo guarda en la tabla `visita`. No usa la red.

| Campo | Se reconoce por (sin tildes ni mayúsculas) | ¿Obligatorio? |
|---|---|---|
| `fecha` | fecha, fecha de visita, fecha de ingreso, dia | sí |
| `visitante` | visitante, nombre del visitante, nombres y apellidos, apellidos y nombres | sí |
| `funcionario` | funcionario, funcionario visitado, empleado publico, servidor publico, persona visitada, a quien visita | sí |
| `institucion` | entidad del visitante, institucion, institucion del visitante, empresa, entidad o institucion, razon social | no |
| `cargo` | cargo, oficina, unidad, area, oficina cargo, lugar | no |
| `motivo` | motivo, motivo de la visita, asunto | no |
| `hora` | hora, hora de ingreso, hora ingreso | no |
| `entidad` | entidad visitada; si no viene, `--entidad` | no |

- **Lo que no se guarda.** Los números de documento (DNI y afines) se descartan al leer: la pista no los necesita, y una base con DNI sería un riesgo más (SECURITY). `corrup visitas` dice qué columnas ignoró.
- **Fechas.** `dd/mm/aaaa`, `aaaa-mm-dd` o una fecha de Excel. Una fila sin fecha válida o sin visitante se cuenta como descartada. Si son más de una de cada cinco, el archivo se rechaza entero: seguramente no es lo que parece.
- **Volver a cargar** el mismo archivo lo reemplaza: no duplica. Cada archivo queda anotado en `archivo_fuente` como `visitas-<huella>`, con su huella SHA-256.
- **Todo o nada.** Si algo falla, la tabla queda como estaba.

## Lo que esta spec no hace
- **El cruce con proveedores (CA-V2 de SPEC-0027).** Coincidir en el nombre no prueba identidad (Constitución III.2). Cuando se haga, será una pista con su propia spec, no una alerta.
- **Ninguna regla.** Una visita antes de una decisión es una coincidencia en el tiempo, no una prueba de influencia.
- **Ninguna descarga.** Ni del registro ni del portal de datos abiertos.

## Criterios de aceptación
- [ ] CA-1. `corrup visitas <archivo>` carga un CSV y un xlsx **sintéticos** (en `crates/infra/tests/datos/visitas/`, con personas inventadas). Uno trae la cabecera bajo un título, fechas de Excel y cabeceras con sinónimos.
- [ ] CA-2. Los números de documento no quedan en ninguna columna de la base.
- [ ] CA-3. Un archivo sin una columna obligatoria se rechaza, nombrándola, y la tabla no cambia.
- [ ] CA-4. Cargar dos veces el mismo archivo deja las mismas filas.
- [ ] CA-5. Pruebas en CI (`cargo test`), y `docs/fuentes.md` y `estado.md` al día.

## Evidencia
Se completa al cerrar.
