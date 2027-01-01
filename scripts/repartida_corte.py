"""SPEC-0017: mide `fraccionamiento-repartido-corte-de-mes` con una muestra sellada, sin el binario ni el OECE.

Uso (con `python -I -X utf8`, `CORRUP_MEDIR` apuntando a los datos de `medir.py`):

  repartida_corte.py alertas [carpeta]                  cuenta las alertas de la candidata en todos los meses cargados
  repartida_corte.py sellar <semilla> <n> [carpeta]     n alertas de la mitad de ajuste de `corrup-vinculos`, en una hoja ciega
  repartida_corte.py abrir <carpeta de la muestra>      junta la revisión con la llave y aplica la regla de SPEC-0017

La hoja lleva nombres de entidades y descripciones y no sale del equipo; se publican el sello y el resultado.
"""
import csv, datetime, hashlib, json, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import medir  # noqa: E402
import repartida  # noqa: E402

DATOS = medir.DATOS
IDENT = "fraccionamiento-repartido-corte-de-mes"
CANDIDATA = medir.RAIZ / "docs" / "candidatas" / IDENT
CAJAS = repartida.CAJAS


def _mitad(mes):
    return (f"substr(md5('corrup-vinculos|' || entidad_ruc || '|' || objeto || '|' || tema || '|' || strftime({mes}, '%m/%Y')), 1, 1) < '8'")


# La partición de SPEC-0005, la de `fraccionamiento-repartido`: la ventana entra solo si sus dos meses caen en la mitad de ajuste.
MITAD = f"{_mitad('periodo')} AND {_mitad('periodo + INTERVAL 1 MONTH')}"


def conectar():
    c = medir.conectar()
    # Con 500 MB y dos hilos, la ventana agota la memoria; con uno, no.
    c.execute("SET threads=1")
    return c


def ventanas(c, carpeta):
    """Cada alerta con sus órdenes, del mismo SQL de la regla: se corta antes de su SELECT final."""
    ficha, sql = medir.leer_regla(IDENT, carpeta)
    repartida.vista(c)
    previo = sql.split(repartida.CORTE)[0]
    c.execute(f"""CREATE OR REPLACE TEMP TABLE rc_celda AS {previo}
        SELECT entidad_ruc, objeto, tema, periodo, min(entidad) AS entidad, any_value(tope) AS tope, count(*) AS n,
               count(DISTINCT proveedor_ruc) AS proveedores, sum(monto) AS s, min(emision) AS desde, max(emision) AS hasta,
               list(DISTINCT 'PE-RUC-' || proveedor_ruc ORDER BY 'PE-RUC-' || proveedor_ruc) AS ids,
               list({{'ruc': proveedor_ruc, 'numero': numero, 'emision': emision, 'monto': monto}} ORDER BY proveedor_ruc, emision, numero) AS ordenes
        FROM en_ventana GROUP BY entidad_ruc, objeto, tema, periodo, inicio""")
    c.execute("""ALTER TABLE rc_celda ADD COLUMN clave VARCHAR;
        UPDATE rc_celda SET clave = left(md5(concat_ws('|', entidad_ruc, objeto, tema, strftime(periodo, '%Y-%m'), array_to_string(ids, ','))), 10)""")
    return ficha


def alertas(carpeta=CANDIDATA):
    c = conectar()
    ficha, tabla = medir.alertas(c, IDENT, carpeta)
    ventanas(c, carpeta)
    total, distintos = c.execute(f"SELECT count(*), count(DISTINCT id) FROM {tabla}").fetchone()
    celdas, mitad = c.execute(f"SELECT count(*), count(*) FILTER ({MITAD}) FROM rc_celda").fetchone()
    r = {"version": ficha["version"], "alertas": total, "ids_distintos": distintos, "celdas": celdas, "mitad_de_ajuste": mitad,
         "por_objeto": dict(c.execute("SELECT objeto, count(*) FROM rc_celda GROUP BY 1 ORDER BY 1").fetchall())}
    print(json.dumps(r, indent=1, ensure_ascii=False))
    return r


def sellar(semilla, n, carpeta=CANDIDATA):
    destino = DATOS / "muestras" / f"{IDENT}-{semilla}"
    if destino.exists():
        sys.exit(f"{destino} ya existe: una muestra sellada no se rehace.")
    c = conectar()
    ficha = ventanas(c, carpeta)
    poblacion, = c.execute(f"SELECT count(*) FROM rc_celda WHERE {MITAD}").fetchone()
    casos = {f[0]: f[1:] for f in c.execute(
        f"""SELECT clave, entidad, objeto, tema, strftime(periodo, '%m/%Y'), strftime(periodo + INTERVAL 1 MONTH, '%m/%Y'),
                   desde, hasta, tope, n, proveedores, s, ordenes
            FROM rc_celda WHERE {MITAD} ORDER BY md5(? || '|' || clave) LIMIT ?""", [semilla, n]).fetchall()}
    # Las descripciones, solo de las órdenes de la muestra.
    todas = [(k, o['ruc'], o['numero']) for k in casos for o in casos[k][11]]
    c.execute("CREATE OR REPLACE TEMP TABLE pedidas (ruc VARCHAR, numero VARCHAR)")
    c.executemany("INSERT INTO pedidas VALUES (?, ?)", [[r, num] for _, r, num in todas])
    texto = {(r, num): d for r, num, d in c.execute(
        "SELECT o.proveedor_ruc, o.numero, min(o.descripcion) FROM orden o SEMI JOIN pedidas p ON o.proveedor_ruc = p.ruc AND o.numero = p.numero GROUP BY 1, 2").fetchall()}
    orden = sorted(casos, key=lambda k: hashlib.md5(f"{semilla}|hoja|{k}".encode()).hexdigest())
    numero = {k: f"V{i + 1:03}" for i, k in enumerate(orden)}
    hoja = [f"# Hoja ciega: SPEC-0017, semilla «{semilla}»", "",
            "Cada caso son órdenes de varios proveedores en 30 días, a los dos lados de un cambio de mes. Anota en",
            "`revision.csv` (caso,caja,nota) una caja por caso:", ""]
    hoja += [f"{k}. **{v}**" for k, v in CAJAS.items()]
    hoja += ["", "Criterio en docs/specs/SPEC-0017-repartida-corte-de-mes.md (el de la confirmación de SPEC-0005 y la regla 9 de SPEC-0013).",
             "Sin nombres en la nota.", ""]
    for k in orden:
        entidad, objeto, tema, mes1, mes2, desde, hasta, tope, cuantas, proveedores, total, ordenes = casos[k]
        letras = {r: chr(ord("A") + i) for i, r in enumerate(sorted({o["ruc"] for o in ordenes}))}
        hoja += ["---", f"## {numero[k]}", f"Entidad: {entidad} · {objeto} · del {desde:%d/%m/%Y} al {hasta:%d/%m/%Y}",
                 f"{cuantas} órdenes de {proveedores} proveedores sobre «{tema.lower()}», entre {mes1} y {mes2}, suman S/ {total:,.2f}; "
                 f"el límite por contrato menor es S/ {tope:,.0f}.", ""]
        for o in ordenes[:16]:
            d = ' '.join((texto.get((o['ruc'], o['numero'])) or '').split())[:240]
            hoja.append(f"- Proveedor {letras[o['ruc']]} · {o['emision']} · S/ {o['monto']:,.2f} · {d}")
        if len(ordenes) > 16:
            hoja.append(f"- … y {len(ordenes) - 16} órdenes más.")
        hoja.append("")
    destino.mkdir(parents=True)
    (destino / "hoja.md").write_text("\n".join(hoja), encoding="utf-8")
    llave = {"casos": {numero[k]: {"clave": k, "rama": "candidata", "objeto": casos[k][1], "proveedores": casos[k][9]} for k in orden}}
    (destino / "llave.json").write_text(json.dumps(llave, indent=1, ensure_ascii=False), encoding="utf-8")
    with open(destino / "revision.csv", "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        w.writerow(["caso", "caja", "nota"])
        w.writerows([numero[k], "", ""] for k in orden)
    total, = c.execute("SELECT count(*) FROM rc_celda").fetchone()
    meses = sorted(p.stem for p in (DATOS / "ordenes").glob("*.parquet"))
    sello = {"spec": "SPEC-0017", "regla": IDENT, "version": ficha["version"], "semilla": semilla, "n": n, "casos": len(orden),
             "mitad": f"ajuste, los dos meses: {MITAD}", "meses": f"{meses[0]} a {meses[-1]} ({len(meses)})",
             "alertas_totales": total, "poblacion_mitad_de_ajuste": poblacion, "regla_sha256": medir.huella_regla(IDENT, carpeta),
             "repartida_corte_py_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
             "sha256_hoja": hashlib.sha256((destino / "hoja.md").read_bytes()).hexdigest(),
             "sha256_llave": hashlib.sha256((destino / "llave.json").read_bytes()).hexdigest(),
             "sellado": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")}
    (destino / "sello.json").write_text(json.dumps(sello, indent=1, ensure_ascii=False), encoding="utf-8")
    print(json.dumps(sello, indent=1, ensure_ascii=False))
    print(f"\nHoja: {destino / 'hoja.md'}. No abras llave.json hasta terminar la revisión.")


def abrir(carpeta):
    """La regla de SPEC-0017 es la de SPEC-0006 (`repartida.decidir`), sin control."""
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
                 "casos": [{"caso": c, **llave[c], "caja": int(revision[c]["caja"]), "nota": revision[c]["nota"].strip()} for c in sorted(llave)]}
    (carpeta / "resultado.json").write_text(json.dumps(resultado, indent=1, ensure_ascii=False), encoding="utf-8")
    _, _, lo, hi = resultado["pregunta_en_pie"]
    print(f"pregunta en pie {k}/{n} = {k / n:.0%} (IC95 {lo:.0%}–{hi:.0%}); {resultado['cajas']}")
    print(f"veredicto: {veredicto} · {criterios}")
    print(f"\nResultado sin nombres: {carpeta / 'resultado.json'}")


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[:1] == ["alertas"] and len(a) <= 2:
        alertas(a[1] if len(a) == 2 else CANDIDATA)
    elif a[:1] == ["sellar"] and 3 <= len(a) <= 4:
        sellar(a[1], int(a[2]), a[3] if len(a) == 4 else CANDIDATA)
    else:
        sys.exit(__doc__) if a[:1] != ["abrir"] or len(a) != 2 else abrir(a[1])
