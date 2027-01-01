"""SPEC-0013: mide `fraccionamiento-corte-de-mes` con una muestra sellada, sin el binario ni el OECE.

Uso (con `python -I -X utf8`, `CORRUP_MEDIR` apuntando a los datos de `medir.py`):

  corte_mes.py alertas [carpeta]                     cuenta las alertas de la candidata en todos los meses cargados
  corte_mes.py sellar <semilla> <n> [carpeta] [--excluir=llave.json,...]
                                                     n alertas de la mitad de ajuste de `corrup-particion`, en una hoja ciega
  corte_mes.py abrir <carpeta de la muestra>         junta la revisión con la llave y aplica la regla de SPEC-0013

La hoja lleva nombres de entidades y descripciones y no sale del equipo; se publican el sello y el resultado.
"""
import csv, datetime, hashlib, json, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import medir  # noqa: E402
import repartida  # noqa: E402

DATOS = medir.DATOS
IDENT = "fraccionamiento-corte-de-mes"
CANDIDATA = medir.RAIZ / "docs" / "candidatas" / IDENT
CAJAS = repartida.CAJAS
# La partición de SPEC-0002 (celda entidad × proveedor × mes). Su mitad de prueba no se reabre: aquí se mide solo en
# la de ajuste, y la ventana entra solo si sus dos meses caen en ella.
def _mitad(mes):
    return (f"substr(md5('corrup-particion|PE-RUC-' || entidad_ruc || '|PE-RUC-' || proveedor_ruc || '|' || "
            f"strftime({mes}, '%m/%Y')), 1, 1) < '8'")


MITAD = f"{_mitad('periodo')} AND {_mitad('periodo + INTERVAL 1 MONTH')}"
CLAVE = "left(md5(concat_ws('|', entidad_ruc, proveedor_ruc, objeto, tema, strftime(periodo, '%Y-%m'))), 10)"


def ventanas(c, carpeta):
    """Cada alerta con sus órdenes, del mismo SQL de la regla: se corta antes de su SELECT final."""
    ficha, sql = medir.leer_regla(IDENT, carpeta)
    vista(c)
    previo = sql.split(repartida.CORTE)[0]
    c.execute(f"""CREATE OR REPLACE TEMP TABLE corte_celda AS {previo}
        SELECT {CLAVE} AS clave, entidad_ruc, proveedor_ruc, objeto, tema, periodo, any_value(entidad) AS entidad,
               any_value(tope) AS tope, count(*) AS n, sum(monto) AS s, min(emision) AS desde, max(emision) AS hasta,
               list({{'emision': emision, 'monto': monto, 'descripcion': descripcion}} ORDER BY emision, monto DESC, numero) AS ordenes
        FROM en_ventana GROUP BY entidad_ruc, proveedor_ruc, objeto, tema, periodo, inicio""")
    return ficha


def vista(c):
    archivos = sorted(str(p) for p in (DATOS / "ordenes").glob("*.parquet"))
    if not archivos:
        sys.exit("No hay órdenes cargadas: ejecuta  medir.py cargar 2024-01 2026-11")
    c.execute("CREATE OR REPLACE VIEW orden AS SELECT * FROM read_parquet([" +
              ", ".join("'" + a.replace("'", "''") + "'" for a in archivos) + "])")


def alertas(carpeta=CANDIDATA):
    c = medir.conectar()
    ficha, tabla = medir.alertas(c, IDENT, carpeta)
    ventanas(c, carpeta)
    total, distintos = c.execute(f"SELECT count(*), count(DISTINCT id) FROM {tabla}").fetchone()
    celdas, mitad = c.execute(f"SELECT count(*), count(*) FILTER ({MITAD}) FROM corte_celda").fetchone()
    r = {"version": ficha["version"], "alertas": total, "ids_distintos": distintos, "celdas": celdas, "mitad_de_ajuste": mitad,
         "por_objeto": dict(c.execute("SELECT objeto, count(*) FROM corte_celda GROUP BY 1 ORDER BY 1").fetchall())}
    print(json.dumps(r, indent=1, ensure_ascii=False))
    return r


def sellar(semilla, n, carpeta=CANDIDATA, excluir=()):
    destino = DATOS / "muestras" / f"{IDENT}-{semilla}"
    if destino.exists():
        sys.exit(f"{destino} ya existe: una muestra sellada no se rehace.")
    c = medir.conectar()
    ficha = ventanas(c, carpeta)
    vistas = sorted({d["clave"] for r in excluir for d in json.loads(Path(r).read_text(encoding="utf-8"))["casos"].values()})
    c.execute("CREATE OR REPLACE TEMP TABLE vista (clave VARCHAR)")
    if vistas:
        c.executemany("INSERT INTO vista VALUES (?)", [[k] for k in vistas])
    filtro = f"{MITAD} AND clave NOT IN (SELECT clave FROM vista)"
    poblacion, = c.execute(f"SELECT count(*) FROM corte_celda WHERE {filtro}").fetchone()
    casos = {f[0]: f[1:] for f in c.execute(
        f"""SELECT clave, entidad, objeto, tema, strftime(periodo, '%m/%Y'), strftime(periodo + INTERVAL 1 MONTH, '%m/%Y'),
                   desde, hasta, tope, n, s, ordenes
            FROM corte_celda WHERE {filtro} ORDER BY md5(? || '|' || clave) LIMIT ?""", [semilla, n]).fetchall()}
    orden = sorted(casos, key=lambda k: hashlib.md5(f"{semilla}|hoja|{k}".encode()).hexdigest())
    numero = {k: f"M{i + 1:03}" for i, k in enumerate(orden)}
    hoja = [f"# Hoja ciega: SPEC-0013, semilla «{semilla}»", "",
            "Cada caso son órdenes de un mismo proveedor en 30 días, a los dos lados de un cambio de mes. Anota en",
            "`revision.csv` (caso,caja,nota) una caja por caso:", ""]
    hoja += [f"{k}. **{v}**" for k, v in CAJAS.items()]
    hoja += ["", "Criterio en docs/specs/SPEC-0013-corte-de-mes.md (el de la confirmación de SPEC-0005, con un solo proveedor).",
             "Sin nombres en la nota.", ""]
    for k in orden:
        entidad, objeto, tema, mes1, mes2, desde, hasta, tope, cuantas, total, ordenes = casos[k]
        hoja += ["---", f"## {numero[k]}", f"Entidad: {entidad} · {objeto} · del {desde:%d/%m/%Y} al {hasta:%d/%m/%Y}",
                 f"{cuantas} órdenes de un mismo proveedor sobre «{tema.lower()}», entre {mes1} y {mes2}, suman S/ {total:,.2f}; "
                 f"el límite por contrato menor es S/ {tope:,.0f}. Ninguno de los dos meses, solo, llega a la alerta de "
                 "`fraccionamiento`.", ""]
        for o in ordenes[:16]:
            hoja.append(f"- {o['emision']} · S/ {o['monto']:,.2f} · {' '.join((o['descripcion'] or '').split())[:240]}")
        if len(ordenes) > 16:
            hoja.append(f"- … y {len(ordenes) - 16} órdenes más.")
        hoja.append("")
    destino.mkdir(parents=True)
    (destino / "hoja.md").write_text("\n".join(hoja), encoding="utf-8")
    llave = {"casos": {numero[k]: {"clave": k, "rama": "candidata", "objeto": casos[k][1], "ordenes": casos[k][8]} for k in orden}}
    (destino / "llave.json").write_text(json.dumps(llave, indent=1, ensure_ascii=False), encoding="utf-8")
    with open(destino / "revision.csv", "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        w.writerow(["caso", "caja", "nota"])
        w.writerows([numero[k], "", ""] for k in orden)
    total, = c.execute("SELECT count(*) FROM corte_celda").fetchone()
    meses = sorted(p.stem for p in (DATOS / "ordenes").glob("*.parquet"))
    sello = {"spec": "SPEC-0013", "regla": IDENT, "version": ficha["version"], "semilla": semilla, "n": n,
             "excluidas": len(vistas), "casos": len(orden), "mitad": f"ajuste, los dos meses: {MITAD}",
             "meses": f"{meses[0]} a {meses[-1]} ({len(meses)})", "alertas_totales": total,
             "poblacion_mitad_de_ajuste": poblacion, "regla_sha256": medir.huella_regla(IDENT, carpeta),
             "corte_mes_py_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
             "sha256_hoja": hashlib.sha256((destino / "hoja.md").read_bytes()).hexdigest(),
             "sha256_llave": hashlib.sha256((destino / "llave.json").read_bytes()).hexdigest(),
             "sellado": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")}
    (destino / "sello.json").write_text(json.dumps(sello, indent=1, ensure_ascii=False), encoding="utf-8")
    print(json.dumps(sello, indent=1, ensure_ascii=False))
    print(f"\nHoja: {destino / 'hoja.md'}. No abras llave.json hasta terminar la revisión.")


def abrir(carpeta):
    """La regla de SPEC-0013 es la de SPEC-0006 (`repartida.decidir`), sin control."""
    carpeta = Path(carpeta)
    sello = json.loads((carpeta / "sello.json").read_text(encoding="utf-8"))
    if hashlib.sha256((carpeta / "llave.json").read_bytes()).hexdigest() != sello["sha256_llave"]:
        sys.exit("La llave no coincide con el sello: la muestra no vale.")
    llave = json.loads((carpeta / "llave.json").read_text(encoding="utf-8"))["casos"]
    with open(carpeta / "revision.csv", encoding="utf-8", newline="") as f:
        revision = {r["caso"].strip(): r for r in csv.DictReader(f)}
    if set(revision) != set(llave) or any(not (r["caja"] or "").strip() or int(r["caja"]) not in CAJAS for r in revision.values()):
        sys.exit("Faltan casos, sobran o hay cajas no válidas.")
    cajas = [int(revision[c]["caja"]) for c in llave]
    k, n = cajas.count(4), len(cajas)
    veredicto, criterios = repartida.decidir(sello["alertas_totales"], k, n)
    resultado = {"sello": sello, "n": n, "cajas": {CAJAS[x]: cajas.count(x) for x in CAJAS},
                 "pregunta_en_pie": [k, n, *[round(x, 3) for x in medir.clopper_pearson(k, n)]],
                 "veredicto": veredicto, "criterios": criterios,
                 "casos": [{"caso": c, **llave[c], "caja": int(revision[c]["caja"]), "nota": revision[c]["nota"].strip()}
                           for c in sorted(llave)]}
    (carpeta / "resultado.json").write_text(json.dumps(resultado, indent=1, ensure_ascii=False), encoding="utf-8")
    _, _, lo, hi = resultado["pregunta_en_pie"]
    print(f"pregunta en pie {k}/{n} = {k / n:.0%} (IC95 {lo:.0%}–{hi:.0%}); {resultado['cajas']}")
    print(f"veredicto: {veredicto} · {criterios}")
    print(f"\nResultado sin nombres: {carpeta / 'resultado.json'}")


if __name__ == "__main__":
    a = sys.argv[1:]
    try:
        if a[:1] == ["alertas"] and len(a) <= 2:
            alertas(a[1] if len(a) == 2 else CANDIDATA)
        elif a[:1] == ["sellar"] and 3 <= len(a) <= 5:
            op = dict(x[2:].split("=", 1) for x in a[3:] if x.startswith("--"))
            resto = [x for x in a[3:] if not x.startswith("--")]
            sellar(a[1], int(a[2]), resto[0] if resto else CANDIDATA, [x for x in op.get("excluir", "").split(",") if x])
        elif a[:1] == ["abrir"] and len(a) == 2:
            abrir(a[1])
        else:
            sys.exit(__doc__)
    except medir.Bloqueo as e:
        sys.exit(f"DETENIDO: {e}")
