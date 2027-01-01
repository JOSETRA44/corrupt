"""SPEC-0022: ¿cubren las otras reglas de fraccionamiento las celdas que `fraccionamiento` no ve?

Uso (con `python -I -X utf8`, `CORRUP_MEDIR` apuntando a los datos de `medir.py`):

  familia.py cubrir [resultado.json]     por defecto, el de la fase 2 de SPEC-0002 (semilla spec0002-fraccionamiento-ca3-1)

Lee las celdas de control de ese resultado y sus cajas, ya revisadas, y dice cuántas incluye alguna alerta de las
reglas vigentes. Una celda está cubierta si alguna alerta incluye al menos una de sus órdenes: misma entidad, proveedor
y objeto, emitida ese mes. Cada regla se calcula en su propia conexión, una tras otra. Imprime solo claves, cajas y
conteos: nada de nombres.
"""
import json, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import medir  # noqa: E402
import repartida  # noqa: E402
import sin_objeto  # noqa: E402

FASE2 = medir.RAIZ / "docs" / "muestras" / "fraccionamiento-spec0002-fraccionamiento-ca3-1.resultado.json"
REGLAS = ("repartido", "corte", "rcorte", "persona")
NOMBRE = {**{k: v[0] for k, v in sin_objeto.REGLAS.items()}, "persona": "fraccionamiento-persona"}
# Las cifras de la fase 2 de SPEC-0002, para la sensibilidad de la familia: V = 9 546 × 0,95 y E = 23 344 × 14/40.
VISTAS, ESCAPES = round(9546 * 0.95), round(23344 * 14 / 40)


def celdas(c, claves):
    """Las celdas de la fase 2: el filtro `candidato` de `fraccionamiento` y la misma clave con que se sellaron."""
    _, sql = medir.leer_regla("fraccionamiento", medir.RAIZ / "reglas")
    c.execute("CREATE OR REPLACE TEMP TABLE pedida (clave VARCHAR)")
    c.executemany("INSERT INTO pedida VALUES (?)", [[k] for k in claves])
    c.execute(f"""CREATE OR REPLACE TEMP TABLE control AS SELECT * FROM ({medir.hasta_candidato(sql)})
        SELECT DISTINCT entidad_ruc, proveedor_ruc, objeto, periodo,
               left(md5(concat_ws('|', entidad_ruc, proveedor_ruc, objeto, strftime(periodo, '%Y-%m'))), 10) AS clave
        FROM candidato) WHERE clave IN (SELECT clave FROM pedida)""")
    return c.execute("SELECT clave, entidad_ruc, proveedor_ruc, objeto, periodo FROM control").fetchall()


def cubiertas(regla, control):
    """Por cada celda cubierta por `regla`: cuántas de sus órdenes entran en alguna alerta."""
    c = sin_objeto.conectar()
    c.execute("CREATE OR REPLACE TEMP TABLE control (clave VARCHAR, entidad_ruc VARCHAR, proveedor_ruc VARCHAR, objeto VARCHAR, periodo DATE)")
    c.executemany("INSERT INTO control VALUES (?, ?, ?, ?, ?)", [list(f) for f in control])
    if regla == "persona":
        _, tabla = medir.alertas(c, NOMBRE[regla], medir.RAIZ / "reglas")
        filas = c.execute(f"""SELECT k.clave, count(*) FROM control k JOIN {tabla} a
            ON a.entidad_id = 'PE-RUC-' || k.entidad_ruc AND a.sujeto_id = 'PE-RUC-' || k.proveedor_ruc
               AND date_trunc('month', a.fecha::DATE)::DATE = k.periodo AND k.objeto = 'SERVICIOS' GROUP BY 1""").fetchall()
    else:
        sin_objeto.tabla(c, regla, medir.RAIZ / "reglas", "alerta_t")
        filas = c.execute("""SELECT k.clave, count(DISTINCT (a.emision, a.monto, a.numero)), list(DISTINCT a.alerta) FROM control k
            JOIN (SELECT alerta, entidad_ruc, objeto, o.ruc AS ruc, o.emision AS emision, o.monto AS monto, o.numero AS numero
                  FROM (SELECT clave AS alerta, entidad_ruc, objeto, unnest(ordenes) AS o FROM alerta_t)) a
              ON a.entidad_ruc = k.entidad_ruc AND a.objeto = k.objeto AND a.ruc = k.proveedor_ruc
                 AND date_trunc('month', a.emision)::DATE = k.periodo
            GROUP BY 1""").fetchall()
    c.close()
    # Las claves de las alertas que la cubren, para saber si alguna ya se revisó en una muestra de esa regla.
    return {f[0]: (f[1], set(f[2]) if len(f) > 2 else set()) for f in filas}


def revisadas(regla):
    """Las claves de todas las muestras selladas de una regla que hay en este equipo."""
    ident = NOMBRE[regla]
    return {d["clave"] for p in (medir.DATOS / "muestras").glob(f"{ident}-spec*/llave.json")
            for d in json.loads(p.read_text(encoding="utf-8"))["casos"].values()}


def cubrir(resultado=FASE2):
    casos = [x for x in json.loads(Path(resultado).read_text(encoding="utf-8"))["casos"] if x["tipo"] == "control"]
    c = sin_objeto.conectar()
    control = celdas(c, [x["clave"] for x in casos])
    c.close()
    halladas = {f[0] for f in control}
    if halladas != {x["clave"] for x in casos}:
        sys.exit(f"No se hallaron {len({x['clave'] for x in casos} - halladas)} celdas de la muestra.")
    por_regla = {NOMBRE[r]: cubiertas(r, control) for r in REGLAS}
    vistas = {NOMBRE[r]: revisadas(r) for r in REGLAS}
    filas = []
    for x in sorted(casos, key=lambda x: x["caso"]):
        reglas = {r: d[x["clave"]][0] for r, d in por_regla.items() if x["clave"] in d}
        ya = sorted(r for r, d in por_regla.items() if x["clave"] in d and d[x["clave"]][1] & vistas[r])
        filas.append({"caso": x["caso"], "clave": x["clave"], "caja": x["caja"], "cubierta_por": reglas,
                      "por_alerta_ya_revisada": ya})
    con = [f for f in filas if f["caja"] == 4]
    k, n = sum(1 for f in con if f["cubierta_por"]), len(con)
    lo, hi = medir.clopper_pearson(k, n)
    sens = lambda p: (VISTAS + ESCAPES * p) / (VISTAS + ESCAPES)  # noqa: E731
    r = {"resultado_de": Path(resultado).name, "controles": len(filas),
         "con_pregunta": {"n": n, "cubiertas": k, "ic95": [round(lo, 3), round(hi, 3)]},
         "sin_pregunta": {"n": sum(1 for f in filas if f["caja"] != 4),
                          "cubiertas": sum(1 for f in filas if f["caja"] != 4 and f["cubierta_por"])},
         "por_regla": {g: {"con_pregunta": sum(1 for f in con if g in f["cubierta_por"]),
                           "sin_pregunta": sum(1 for f in filas if f["caja"] != 4 and g in f["cubierta_por"])} for g in por_regla},
         "por_alerta_ya_revisada": sum(1 for f in filas if f["por_alerta_ya_revisada"]),
         "sensibilidad_familia": [round(sens(k / n), 3), round(sens(lo), 3), round(sens(hi), 3)] if n else None,
         "vistas": VISTAS, "escapes": ESCAPES, "casos": filas}
    print(json.dumps(r, indent=1, ensure_ascii=False, default=str))
    return r


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[:1] == ["cubrir"] and len(a) <= 2:
        cubrir(a[1] if len(a) == 2 else FASE2)
    else:
        sys.exit(__doc__)
