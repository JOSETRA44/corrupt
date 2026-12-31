# Agregar una fuente

Una fuente nueva guarda datos nuevos, así que empieza con una [spec](plantillas/spec.md).

## Antes de programar
1. Descarga **un** archivo y míralo: codificación, separador, fechas, decimales, filas vacías.
2. Comprueba el acceso con el identificador propio de `corrup`. Si rechaza, para: no se elude (Constitución IV).
3. Contrasta el significado de los campos con otra fuente. El nombre de una columna no basta: así nació [OBS-0001](observaciones/OBS-0001-ofertas-del-oece-infladas.md).
4. Decide qué datos de personas son imprescindibles. Los documentos de identidad se guardan con seudónimo.

## Dónde va cada cosa

| Pieza | Dónde | Modelo |
|---|---|---|
| Descarga y lectura | `crates/infra/src/` | `oece.rs` si publica huella por mes (interfaz `FuenteMensual`); `conosce.rs` si son archivos sueltos |
| Tabla | `crates/infra/src/esquema.sql` | Sin índices ni claves; se reemplaza entera o por mes |
| Registro de la carga | `anotar_fuente(nombre, …)` | De aquí sale la URL, la fecha y la huella que ve el usuario |
| Uso en una regla | `requiere = ["nombre"]` en su `.toml`, junto a las demás que lea (el OECE también se declara: `"oece"`) | Si falta, la regla dice «no disponible» |
| Opción en la línea de comandos | `Sync` en `crates/cli/src/main.rs` | Solo si es pesada u opcional |

**El detalle que no se ve:** `requiere` es la lista completa: nada se exige por defecto. Compara con lo que hay **antes del primer guion** del nombre anotado. `ordenes-2026-01` se pide como `ordenes`; un nombre como `declaraciones-juradas` se pediría como `declaraciones`.

## Condiciones
- La carga es atómica: o entra completa o queda la anterior.
- Las columnas se buscan por nombre, no por posición. Si falta una, es un error y no un hueco.
- Un archivo vacío es un error: no borra lo que había.
- Se lee en flujo y se borra el archivo tras cargarlo.
- Hay una prueba con un archivo pequeño inventado, sin red.
- Queda descrita en [`fuentes.md`](fuentes.md) con sus trampas.
