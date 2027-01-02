# corrup: las compras del Estado peruano, convertidas en preguntas verificables

<!-- mcp-name: io.github.JOSETRA44/corrupt -->

CLI y servidor MCP que descargan los datos abiertos de contrataciones del Perú, aplican las mismas reglas a todos y señalan **qué merece investigarse**, con la fuente de cada dato. Para periodistas, ciudadanos y autoridades.

> Una alerta es una pregunta, no una acusación. Las reglas son **experimentales**: solo las seis de fraccionamiento tienen 30 o más [casos revisados](docs/validacion.md), y falta que una persona los repita.

## Qué puedes preguntarle

| Pregunta | Herramienta |
|---|---|
| «¿Qué casos conviene revisar en Puno?» | `corrup_alertas` |
| «¿Hubo competidores con un socio en común?» | `corrup_alertas` (`regla="socios-comunes"`) |
| «¿Cuánto compra esta municipalidad, a quién y con qué alertas?» | `corrup_entidad` |
| «Muéstrame las órdenes detrás de esta alerta» | `corrup_caso` |
| «Cuéntame todo sobre este proceso» | `corrup_expediente` |
| «¿Con qué empresas está vinculado este RUC?» | `corrup_proveedor` |
| «¿Qué experiencia exigían las bases?» | `corrup_documento` (`buscar="experiencia"`) |
| «Redacta el pedido de las actas que faltan» | `corrup_solicitud` |

## Instalación

Requisitos: Windows x64, Rust 1.90 o posterior y las herramientas de C++ de Visual Studio. Aún no hay paquete publicado.

```powershell
powershell -ExecutionPolicy Bypass -File scripts/preparar.ps1   # DuckDB y PDFium, con SHA-256 verificado
cargo build --release
powershell -ExecutionPolicy Bypass -File scripts/instalar.ps1   # lo copia y lo añade al PATH de tu usuario
```

Desde una terminal nueva basta con escribir `corrup`. Para actualizar, compila y repite el último paso; para quitarlo, añádele `-Quitar`.

**Linux (x86-64).** Cada ejecución del CI en main deja el artefacto `corrup-linux-x86_64` (30 días; no es una release): `corrup`, `libduckdb.so` y `libpdfium.so`, que van en la misma carpeta, con sus SHA-256. Para compilarlo: `sh scripts/preparar.sh` y `cargo build --release`. Con poca memoria, `CORRUP_MEMORIA=600MB` y `CORRUP_HILOS=2` bajan los topes de DuckDB, y `CORRUP_TEMPORAL=4GB` le deja más disco temporal.

Carga los datos y ejecuta las reglas:

```powershell
target\release\corrup sync --desde 2026-01
target\release\corrup analizar
target\release\corrup alertas --max 10
```

Cada mes pesa unos 27 MB; la lista de socios, unos 230 MB (se omite con `--sin-socios`).

## Consola

```powershell
corrup
```

Sin comando, en una terminal, abre un programa para investigar con el teclado. Parte de preguntas («¿qué caso miro primero?», «¿qué pasa en una entidad?», «¿quién es este proveedor?») y cada pantalla lleva a la siguiente: región → entidad → caso → órdenes → proveedor.

| Tecla | Qué hace |
|---|---|
| Enter, Esc | abrir, volver a donde estabas |
| Tab | siguiente pestaña |
| `/`, `b` | filtrar la lista, buscar en todo |
| `o`, `O` | ordenar por otra columna, invertir |
| `>`, `<` | página siguiente, anterior |
| `m` | anotar qué concluiste: en pie, explicada o dudosa |
| `e` | guardar lo que ves en CSV o texto |
| `?`, `q` | todas las teclas, salir |

Tus anotaciones quedan en `revisiones.jsonl`, en la carpeta de datos, y solo en tu equipo.

## Conectarlo a un agente

**Claude Code**
```powershell
claude mcp add corrup -- corrup mcp
```

**Claude Desktop** (`%APPDATA%\Claude\claude_desktop_config.json`), **Cursor** y otros
```json
{ "mcpServers": { "corrup": { "command": "C:\\ruta\\a\\corrup\\target\\release\\corrup.exe", "args": ["mcp"] } } }
```

## Configuración

| Variable | Para qué | ¿Obligatoria? |
|---|---|---|
| `CORRUP_HOME` | Carpeta de datos. Por defecto `%LOCALAPPDATA%\corrup` | No |
| `CORRUP_REGLAS` | Carpeta con reglas propias | No |
| `CORRUP_CONOSCE` | Dirección base de CONOSCE, si el OECE la cambia | No |

No usa claves ni contraseñas.

## Herramientas MCP

| Herramienta | Para qué | Parámetros |
|---|---|---|
| `corrup_estado` | Qué datos hay y qué falta | ninguno |
| `corrup_alertas` | Casos por prioridad | `regla`, `entidad`, `departamento`, `desde`, `monto_minimo`, `limite`, `pagina` |
| `corrup_buscar` | Buscar procesos por texto | `texto`, `limite`, `pagina` |
| `corrup_caso` | Una alerta de órdenes con las órdenes que la sustentan | `clave` |
| `corrup_regiones` | Compras y alertas por departamento | ninguno |
| `corrup_entidades` | Entidades con sus compras y alertas | `texto`, `departamento`, `orden`, `limite`, `pagina` |
| `corrup_entidad` | Perfil de una entidad: cuánto, cómo y a quién compra | `ruc` |
| `corrup_proveedores` | Proveedores que aparecen en alertas | `texto`, `limite`, `pagina` |
| `corrup_expediente` | Todo sobre un proceso | `ocid` |
| `corrup_proveedor` | Perfil y vínculos de una empresa | `ruc` |
| `corrup_documento` | Leer un documento por página | `url`, `desde_pagina`, `hasta_pagina`, `buscar` |
| `corrup_informe` | Informe con fuentes | `ocid` |
| `corrup_solicitud` | Borrador de solicitud; no la envía | `ocid`, `documentos` |
| `corrup_reglas` | Fichas de las reglas | ninguno |
| `corrup_sql` | SELECT de solo lectura | `consulta`, `limite` |

## Reglas

| Id | Pregunta | Peso |
|---|---|---|
| `socios-comunes` | ¿Compitieron de verdad dos empresas que comparten socio o representante? | 5 |
| `proveedor-sancionado` | ¿Cómo ganó una empresa inhabilitada en esa fecha? | 5 |
| `fraccionamiento` | ¿Se dividió una compra para no convocar un concurso? | 4 |
| `fraccionamiento-repartido` | ¿Se repartió una compra entre varios proveedores para que ninguna orden superara el tope? | 3 |
| `fraccionamiento-repartido-corte-de-mes` | ¿Se repartió una compra entre varios proveedores y entre dos meses para no convocar un concurso? | 3 |
| `unico-repetido` | ¿Por qué nadie más se presenta cuando esta entidad compra lo mismo? | 4 |
| `consorcio-y-oferta-propia` | ¿Por qué esta empresa presentó su propia oferta en el mismo ítem que ganó el consorcio del que forma parte? | 3 |
| `oferta-de-resguardo` | ¿Por qué esta empresa sigue ofertando donde siempre gana la misma, y nunca gana? | 3 |
| `ganadores-se-turnan` | ¿Compiten de verdad estas dos empresas, o se reparten los concursos de esta entidad? | 3 |
| `fraccionamiento-corte-de-mes` | ¿Se dividió una compra entre el final de un mes y el comienzo del siguiente para no convocar un concurso? | 4 |
| `fraccionamiento-anual` | ¿Por qué una necesidad que se repitió durante el año no se convocó en un solo procedimiento de selección? | 3 |
| `fraccionamiento-persona` | ¿Se dividió un servicio de una misma persona para no convocar un procedimiento de selección? | 3 |
| `monto-crece` | ¿Qué justificó que el costo final creciera tanto? | 4 |
| `postor-unico` | ¿Por qué solo una empresa presentó oferta? | 3 |
| `concentracion` | ¿Por qué casi siempre gana el mismo proveedor? | 2 |
| `plazo-corto` | ¿Hubo tiempo suficiente para competir? | 2 |
| `proveedor-nuevo` | ¿Tenía experiencia una empresa registrada hace tan poco? | 2 |

Cada una tiene su norma, umbrales, explicaciones inocentes y límites en [`reglas/`](reglas/). Para sumar otra: [guía](docs/agregar-una-regla.md).

## CLI para agentes

Cumple ARSENAL-SPEC: `-f table|json|jsonl|csv|md`, `-o`, `-q`, `--refresh` y `corrup describe`.
Salida: 0 bien · 1 fuente o programa · 2 uso · 3 no encontrado · 4 acceso bloqueado · 5 límite de solicitudes · 6 red.

```bash
corrup alertas --departamento PUNO --max 200 -f csv -o puno.csv
corrup entidades --departamento PUNO --orden tasa --max 20
corrup entidad 20131378620
corrup alertas --regla socios-comunes -f jsonl | jq -r .ocid
corrup informe 1266169 -o informe.md
corrup sql "SELECT metodo, count(*) n, avg(postores_oece) FROM proceso GROUP BY 1 ORDER BY 2 DESC" -f md
corrup expediente no-existe -f json     # sobre de error, código 3
```

## Problemas frecuentes

- **«el sitio rechazó al programa»** o **«pidió una verificación humana»**: abre el enlace en tu navegador, guarda el archivo y regístralo con `corrup documento <URL> --archivo <RUTA>`. El programa no elude bloqueos.
- **«la base de datos está en uso por otro proceso»**: espera a que terminen `sync` o `analizar`.
- **«no disponible: falta cargar…»**: a esa regla le falta su fuente. No significa que no haya alertas.

## Límites que debes conocer

- El OECE suele contar más postores que ofertas hubo: en 20 de 21 procesos revisados. Por eso `postor-unico`, `socios-comunes` y `unico-repetido` usan quién ofertó de verdad, según CONOSCE ([detalle](docs/observaciones/OBS-0001-ofertas-del-oece-infladas.md)).
- El OECE no publica las ofertas económicas ni las adendas como datos; solo están en los PDF.
- Lee PDF, DOCX y Word 97-2003 (`.doc`), sueltos y dentro de ZIP. De un RAR, o de un `.doc` de Word 6 o 95 o cifrado, solo guarda la copia y lo declara.
- Las páginas escaneadas se leen con el OCR en español de Windows, sin enviar nada a la red. Puede equivocarse en nombres y cifras: compruébalos en la copia. En Linux se leen con Tesseract, si está instalado con español (`tesseract-ocr-spa`); en macOS no se ha probado.
- Los socios son los de hoy. Las sanciones, las vigentes y las cumplidas en los últimos años; las más antiguas no aparecen. Desde la primera carga, `corrup` conserva lo que cada lista deja de publicar (`sancion_historia`, `socio_historia`).
- No conoce la fecha de creación de las empresas: SUNAT bloquea la consulta automática.
- Lo que significa cada campo, con pruebas: [ADR 0002](docs/adr/0002-significado-de-los-datos.md).

## Desarrollo

`cargo test --release --workspace` (sin red). Para continuar el proyecto, seas persona o agente, empieza en [`AGENTS.md`](AGENTS.md): estado, método, decisiones y lo que el código no explica. Las normas están en [`constitution.md`](constitution.md).

## Licencia

Código: [MIT](LICENSE). Datos: OECE, Portal de Contrataciones Abiertas, CC BY 4.0.
