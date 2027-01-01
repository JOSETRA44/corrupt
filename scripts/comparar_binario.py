"""Cuenta las alertas con el binario real sobre las mismas órdenes que `medir.py` y compara, alerta por alerta.

Uso (con `python -I -X utf8`, `CORRUP_MEDIR` apuntando a los datos de `medir.py`):

  comparar_binario.py <binario corrup> [regla ...]

Arma una base de `corrup` en `$CORRUP_MEDIR/binario/` con las órdenes en Parquet de `medir.py`, ejecuta
`corrup analizar` y compara, para cada regla que solo lee órdenes (por defecto `fraccionamiento` y
`fraccionamiento-repartido`), las alertas del binario con las que calcula `medir.py` con el mismo SQL: cuántas,
qué `id` y qué detalle, valor, monto y fecha. Imprime solo conteos y huellas: nada de nombres.

No compara la lectura de los Excel de CONOSCE (`conosce.rs` frente a `medir.py cargar`): las dos bases parten del
mismo Parquet. Para eso haría falta que el binario bajara los meses, y aquí no se repiten esas descargas.
"""
import hashlib, json, os, re, subprocess, sys, time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import medir  # noqa: E402

duckdb = medir.duckdb
POR_DEFECTO = ("fraccionamiento", "fraccionamiento-repartido")


def base_desde_parquet(destino):
    """La base que el binario abrirá: la tabla `orden` con el esquema de `esquema.sql` y cada mes anotado como fuente."""
    archivos = sorted((medir.DATOS / "ordenes").glob("*.parquet"))
    if not archivos:
        sys.exit("No hay órdenes en Parquet: ejecuta  medir.py cargar 2024-01 2026-11")
    destino.mkdir(parents=True, exist_ok=True)
    base = destino / "corrup.duckdb"
    for p in (base, base.with_name(base.name + ".wal")):
        p.unlink(missing_ok=True)
    c = duckdb.connect(str(base))
    c.execute(f"SET memory_limit='{os.environ.get('CORRUP_MEMORIA', '1GB')}'; SET threads=2")
    c.execute(medir.ESQUEMA)
    c.execute("CREATE TABLE archivo_fuente (nombre VARCHAR, url VARCHAR, sha256 VARCHAR, obtenido TIMESTAMP, filas BIGINT)")
    for a in archivos:
        mes = a.stem
        assert re.fullmatch(r"\d{4}-\d{2}", mes), a
        n = c.execute(f"INSERT INTO orden SELECT * FROM read_parquet('{a.as_posix()}')").fetchone()[0]
        c.execute("INSERT INTO archivo_fuente VALUES (?, ?, ?, now()::TIMESTAMP, ?)",
                  [f"ordenes-{mes}", f"medir.py:{a.name}", hashlib.sha256(a.read_bytes()).hexdigest(), n])
    filas = c.execute("SELECT count(*) FROM orden").fetchone()[0]
    c.close()
    return base, len(archivos), filas


def analizar(binario, home):
    env = {**os.environ, "CORRUP_HOME": str(home)}
    env.setdefault("CORRUP_MEMORIA", "600MB")
    env.setdefault("CORRUP_HILOS", "2")
    t = time.time()
    r = subprocess.run([str(binario), "analizar", "-q", "-f", "json"], capture_output=True, text=True, env=env, encoding="utf-8")
    if r.returncode != 0:
        sys.exit(f"corrup analizar falló ({r.returncode}): {r.stderr.strip()[:2000]}")
    return {f["regla"]: f["alertas"] for f in json.loads(r.stdout)["rows"]}, round(time.time() - t)


COLUMNAS = "id, detalle, round(valor, 6), round(monto, 2), fecha"


def comparar(base, reglas):
    c = medir.conectar()
    c.execute(f"ATTACH '{base.as_posix()}' AS bin (READ_ONLY)")
    informe = {}
    for ident in reglas:
        ficha, tabla = medir.alertas(c, ident)
        binario = f"(SELECT {COLUMNAS} FROM bin.alerta WHERE regla = '{ident}')"
        propio = f"(SELECT {COLUMNAS} FROM {tabla})"
        uno = lambda q: c.execute(q).fetchone()[0]
        informe[ident] = {
            "version": ficha["version"],
            "binario": uno(f"SELECT count(*) FROM {binario}"),
            "medir": uno(f"SELECT count(*) FROM {propio}"),
            "ids_distintos_binario": uno(f"SELECT count(DISTINCT id) FROM {binario}"),
            "version_binario": c.execute(f"SELECT list(DISTINCT version) FROM bin.alerta WHERE regla = '{ident}'").fetchone()[0],
            "solo_binario": uno(f"SELECT count(*) FROM ({binario} EXCEPT ALL {propio})"),
            "solo_medir": uno(f"SELECT count(*) FROM ({propio} EXCEPT ALL {binario})"),
            "huella_ids": hashlib.sha256("\n".join(r[0] for r in c.execute(f"SELECT id FROM {binario} ORDER BY id").fetchall()).encode()).hexdigest(),
        }
        informe[ident]["iguales"] = informe[ident]["solo_binario"] == 0 == informe[ident]["solo_medir"] and \
            informe[ident]["binario"] == informe[ident]["medir"]
    c.close()
    return informe


def main(binario, reglas):
    binario = Path(binario).resolve()
    home = medir.DATOS / "binario"
    base, meses, filas = base_desde_parquet(home)
    analizadas, segundos = analizar(binario, home)
    informe = {"binario_sha256": hashlib.sha256(binario.read_bytes()).hexdigest(), "meses": meses, "ordenes": filas,
               "segundos_analizar": segundos, "analizar": analizadas, "reglas": comparar(base, reglas)}
    print(json.dumps(informe, indent=1, ensure_ascii=False))
    if not all(r["iguales"] for r in informe["reglas"].values()):
        sys.exit("El binario y medir.py no dan las mismas alertas.")


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    main(sys.argv[1], sys.argv[2:] or POR_DEFECTO)
