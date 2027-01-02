# AGENTS.md: empieza aquí

Guía para cualquier agente o persona que retome `corrup`. Es un **mapa**: lo que se deduce leyendo el código no está aquí, y lo que no se deduce está enlazado.

`corrup` descarga las compras del Estado peruano, aplica las mismas reglas a todos y entrega preguntas verificables con su fuente. Las compras son el primer dominio, no el límite: Congreso, obras, declaraciones juradas y aportes de campaña están previstos ([hoja de ruta](docs/estado.md)).

## Antes de tocar nada
1. [`constitution.md`](constitution.md): manda sobre todo lo demás.
2. [`docs/estado.md`](docs/estado.md): qué funciona, qué está en duda y qué sigue.
3. [`docs/conocimiento.md`](docs/conocimiento.md): lo que el código no te dirá y ya costó averiguar.
4. [`docs/metodo.md`](docs/metodo.md): cómo se trabaja (spec → plan → tareas → prueba) y cuándo algo está terminado.

Lee solo lo demás que necesites:

| Vas a… | Lee |
|---|---|
| Cambiar o crear una regla | [agregar-una-regla](docs/agregar-una-regla.md), [validacion](docs/validacion.md), observaciones abiertas |
| Conectar una fuente | [agregar-una-fuente](docs/agregar-una-fuente.md), [fuentes](docs/fuentes.md) |
| Interpretar un campo del OECE | [ADR 0002](docs/adr/0002-significado-de-los-datos.md) |
| Cambiar la arquitectura | [invariantes](docs/invariantes.md), [adr/](docs/adr/) |
| Saber qué casos conocidos ve y cuáles no | [`casos/`](casos/), [SPEC-0018](docs/specs/SPEC-0018-casos-conocidos.md) |
| Elegir en qué trabajar | [observaciones/](docs/observaciones/), [specs/](docs/specs/), [deuda-tecnica](docs/deuda-tecnica.md) |

## Comandos

```powershell
powershell -ExecutionPolicy Bypass -File scripts/preparar.ps1   # una vez: DuckDB y PDFium
sh scripts/preparar.sh                                          # en Linux, una vez: DuckDB (o usa el artefacto del CI)
cargo build --release                                           # ~2,5 min y ~1,3 GB
powershell -ExecutionPolicy Bypass -File scripts/instalar.ps1   # copia lo compilado y lo pone en el PATH del usuario
cargo test --release --workspace                                # sin red
cargo clippy --release --workspace --all-targets -- -D warnings
target\release\corrup estado -f json                            # qué datos hay
target\release\corrup                                           # consola para investigar (SPEC-0019)
python -I -X utf8 scripts/probar_mcp.py                         # MCP de punta a punta, sin red
python -I -X utf8 scripts/validar.py                            # muestras para medir reglas
python -I -X utf8 scripts/casos.py                              # ¿ven las reglas los casos ya documentados?
python -I -X utf8 scripts/medir.py                              # muestras selladas sin el binario (cualquier sistema)
python -I -X utf8 scripts/pruebas/probar_validar.py            # prueba validar.py con un sustituto del binario
python -I -X utf8 scripts/comparar_binario.py <corrup>         # alertas del binario frente a medir.py, mismas órdenes
```

Usa siempre `--release`: mezclar perfiles duplica el espacio ocupado.

## Lo que no debes suponer
- **«Ofertas» del OECE no son ofertas.** La columna `proceso.postores_oece` cuenta de más en casi todos los casos revisados ([OBS-0001](docs/observaciones/OBS-0001-ofertas-del-oece-infladas.md)).
- **Una regla con muchas alertas no es una regla buena.** Las diecisiete son experimentales.
- **Cambiar un `.sql` o `.toml` no cambia nada** hasta recompilar (van dentro del binario) y ejecutar `corrup analizar`.
- **Cero alertas no significa que todo esté bien**: puede faltar la fuente. Mira `corrup estado`.
- **Varios `corrup` a la vez ya se coordinan**: comparten la pausa por sitio (DT-001), el cortacircuito (DT-017) y la pausa tras un rechazo (DT-018). Si uno recibe un 403 o un captcha, todos dejan ese sitio durante 6 horas. Aun así, prueba primero **un** documento antes de lanzar muchos ([incidente](docs/incidentes/2026-12-30-seace-rechaza-descargas.md)).
- **La nube no puede cargar datos del OECE**: rechaza a GitHub Actions. Allí solo corren las pruebas.

## Prohibido
- Eludir bloqueos o captchas, cambiar de identidad o rotar direcciones.
- Enviar una solicitud o mensaje sin que el usuario apruebe ese texto y ese destinatario.
- Publicar alertas con nombres de personas o empresas: **el repositorio es público** y las reglas no están validadas. Totales y OCID de casos revisados, sí.
- Subir la base de datos: contiene nombres de personas y seudónimos reversibles ([SECURITY](SECURITY.md)).
- Añadir a un agente de IA como autor, coautor o colaborador en commits o PR (decisión del dueño, [DEC-0003](docs/decisiones.md)).

## Al terminar
Cumple la [definición de terminado](docs/metodo.md#terminado) y deja [`docs/estado.md`](docs/estado.md) al día: es lo primero que leerá quien siga.
