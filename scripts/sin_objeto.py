"""SPEC-0021: mide qué quita la lista `sin_objeto` unificada en las tres reglas que la usan, sin el binario ni el OECE.

Uso (con `python -I -X utf8`, `CORRUP_MEDIR` apuntando a los datos de `medir.py`):

  sin_objeto.py contar <regla>                           cuenta lo que la vigente emite y la candidata no, y al revés
  sin_objeto.py sellar <semilla> <n> <n_vigentes> [--excluir=llave.json,...]
                                                         por regla, n celdas quitadas y n_vigentes que siguen, de su mitad
                                                         de ajuste, barajadas en una sola hoja ciega
  sin_objeto.py abrir <carpeta de la muestra>            junta la revisión con la llave y aplica la regla de SPEC-0021

<regla> es repartido, corte o rcorte. Cada regla se calcula en su propia conexión, una tras otra: con 500 MB no caben
las tres a la vez. La hoja lleva nombres de entidades y descripciones y no sale del equipo; se publican el sello y el
resultado.
"""
import csv, datetime, hashlib, json, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import corte_mes  # noqa: E402
import medir  # noqa: E402
import repartida  # noqa: E402
import repartida_corte  # noqa: E402

DATOS = medir.DATOS
CAJAS = repartida.CAJAS
CANDIDATAS = medir.RAIZ / "docs" / "candidatas"
# Cada regla: su identificador, la carpeta de la candidata con la lista unida y la partición de su mitad de ajuste.
REGLAS = {
    "repartido": ("fraccionamiento-repartido", "fraccionamiento-repartido-v8", repartida.MITAD),
    "corte": ("fraccionamiento-corte-de-mes", "fraccionamiento-corte-de-mes-v3", corte_mes.MITAD),
    "rcorte": ("fraccionamiento-repartido-corte-de-mes", "fraccionamiento-repartido-corte-de-mes-v2", repartida_corte.MITAD),
}
COLUMNAS = "clave, entidad_ruc, proveedor_ruc, objeto, tema, periodo, entidad, tope, n, s, proveedores, desde, hasta, ordenes"


def tabla(c, regla, carpeta, nombre):
    """Las celdas de una versión de la regla, con las mismas columnas para las tres, en la tabla `nombre`."""
    if regla == "repartido":
        repartida.celdas(c, carpeta, "so_tmp")
        c.execute(f"""CREATE OR REPLACE TEMP TABLE {nombre} AS SELECT clave, entidad_ruc, NULL::VARCHAR AS proveedor_ruc, objeto, tema,
            periodo, entidad, tope, n, s, proveedores, list_min([o.emision FOR o IN ordenes]) AS desde,
            list_max([o.emision FOR o IN ordenes]) AS hasta,
            [{{'ruc': o.ruc, 'numero': o.numero, 'emision': o.emision, 'monto': o.monto}} FOR o IN ordenes] AS ordenes FROM so_tmp;
            DROP TABLE so_tmp""")
    elif regla == "corte":
        corte_mes.ventanas(c, carpeta)
        # Un solo proveedor: todas sus órdenes llevan su RUC.
        c.execute(f"""CREATE OR REPLACE TEMP TABLE {nombre} AS SELECT clave, entidad_ruc, proveedor_ruc, objeto, tema, periodo,
            entidad, tope, n, s, 1 AS proveedores, desde, hasta,
            [{{'ruc': proveedor_ruc, 'numero': NULL::VARCHAR, 'emision': o.emision, 'monto': o.monto, 'descripcion': o.descripcion}}
             FOR o IN ordenes] AS ordenes FROM corte_celda; DROP TABLE corte_celda""")
    else:
        repartida_corte.ventanas(c, carpeta)
        c.execute(f"""CREATE OR REPLACE TEMP TABLE {nombre} AS SELECT clave, entidad_ruc, NULL::VARCHAR AS proveedor_ruc, objeto, tema,
            periodo, entidad, tope, n, s, proveedores, desde, hasta, ordenes FROM rc_celda; DROP TABLE rc_celda""")


def conectar():
    c = repartida_corte.conectar()
    repartida.vista(c)
    return c


def comparar(c, regla, vigente, candidata):
    """Deja en `so_vieja` y `so_nueva` las celdas de la vigente y de la candidata."""
    tabla(c, regla, vigente, "so_vieja")
    tabla(c, regla, candidata, "so_nueva")


def contar(regla, vigente=medir.RAIZ / "reglas", candidata=None):
    ident, carpeta, mitad = REGLAS[regla]
    c = conectar()
    comparar(c, regla, vigente, candidata or CANDIDATAS / carpeta)
    q = lambda s: c.execute(s).fetchone()[0]  # noqa: E731
    quita = "FROM so_vieja WHERE clave NOT IN (SELECT clave FROM so_nueva)"
    r = {"regla": ident, "vigente": q("SELECT count(*) FROM so_vieja"), "candidata": q("SELECT count(*) FROM so_nueva"),
         "quita": q(f"SELECT count(*) {quita}"), "quita_en_ajuste": q(f"SELECT count(*) {quita} AND {mitad}"),
         "añade": q("SELECT count(*) FROM so_nueva WHERE clave NOT IN (SELECT clave FROM so_vieja)"),
         "temas_quitados": c.execute(f"SELECT tema, count(*) {quita} GROUP BY 1 ORDER BY 2 DESC, 1 LIMIT 15").fetchall()}
    print(json.dumps(r, ensure_ascii=False, default=str))
    return r


def _elegir(regla, semilla, n, n_vigentes, vistas, vigente, candidata):
    """Las celdas de una regla que entran en la muestra, con sus órdenes y descripciones."""
    ident, carpeta, mitad = REGLAS[regla]
    c = conectar()
    comparar(c, regla, vigente, candidata or CANDIDATAS / carpeta)
    c.execute("CREATE OR REPLACE TEMP TABLE vista (clave VARCHAR)")
    if vistas:
        c.executemany("INSERT INTO vista VALUES (?)", [[k] for k in vistas])
    filtro = f"{mitad} AND clave NOT IN (SELECT clave FROM vista)"
    ramas = {"quitada": ("so_vieja", "AND clave NOT IN (SELECT clave FROM so_nueva)", n),
             "vigente": ("so_nueva", "AND clave IN (SELECT clave FROM so_vieja)", n_vigentes)}
    casos, poblacion = {}, {}
    for rama, (t, extra, cuantos) in ramas.items():
        poblacion[rama], = c.execute(f"SELECT count(*) FROM {t} WHERE {filtro} {extra}").fetchone()
        for f in c.execute(f"SELECT {COLUMNAS} FROM {t} WHERE {filtro} {extra} ORDER BY md5(? || '|' || clave) LIMIT ?",
                           [f"{semilla}|{regla}", cuantos]).fetchall():
            casos[f"{regla}|{f[0]}"] = {"regla": regla, "rama": rama, **dict(zip(COLUMNAS.split(", "), f))}
    # Las descripciones, solo de las órdenes que entran (la de `corte` ya viene en la ventana).
    pedidas = {(o["ruc"], o["numero"]) for d in casos.values() for o in d["ordenes"] if o["numero"] is not None}
    c.execute("CREATE OR REPLACE TEMP TABLE pedidas (ruc VARCHAR, numero VARCHAR)")
    if pedidas:
        c.executemany("INSERT INTO pedidas VALUES (?, ?)", [list(p) for p in pedidas])
    texto = {(r, num): d for r, num, d in c.execute(
        "SELECT o.proveedor_ruc, o.numero, min(o.descripcion) FROM orden o SEMI JOIN pedidas p ON o.proveedor_ruc = p.ruc "
        "AND o.numero = p.numero GROUP BY 1, 2").fetchall()}
    for d in casos.values():
        for o in d["ordenes"]:
            o.setdefault("descripcion", None)
            if o["numero"] is not None:
                o["descripcion"] = texto.get((o["ruc"], o["numero"]))
    totales = {"vigente": c.execute("SELECT count(*) FROM so_vieja").fetchone()[0],
               "candidata": c.execute("SELECT count(*) FROM so_nueva").fetchone()[0]}
    c.close()
    return casos, poblacion, totales


def sellar(semilla, n, n_vigentes, excluir=(), vigente=medir.RAIZ / "reglas", candidata=None, reglas=tuple(REGLAS)):
    destino = DATOS / "muestras" / f"sin-objeto-{semilla}"
    if destino.exists():
        sys.exit(f"{destino} ya existe: una muestra sellada no se rehace.")
    vistas = sorted({d["clave"] for r in excluir for d in json.loads(Path(r).read_text(encoding="utf-8"))["casos"].values()})
    casos, poblacion, totales = {}, {}, {}
    for regla in reglas:
        k, poblacion[regla], totales[regla] = _elegir(regla, semilla, n, n_vigentes, vistas, vigente,
                                                      candidata and Path(candidata) / REGLAS[regla][1])
        casos.update(k)
    orden = sorted(casos, key=lambda k: hashlib.md5(f"{semilla}|hoja|{k}".encode()).hexdigest())
    numero = {k: f"S{i + 1:03}" for i, k in enumerate(orden)}
    hoja = [f"# Hoja ciega: SPEC-0021, semilla «{semilla}»", "",
            "No dice de qué regla ni de qué rama es cada caso. Anota en `revision.csv` (caso,caja,nota) una caja por caso:", ""]
    hoja += [f"{k}. **{v}**" for k, v in CAJAS.items()]
    hoja += ["", "Criterio en docs/specs/SPEC-0021-sin-objeto-unificada.md (el de la confirmación de SPEC-0005 y la regla 9 de",
             "SPEC-0013). Sin nombres en la nota.", ""]
    for k in orden:
        d = casos[k]
        letras = {r: chr(ord("A") + i) for i, r in enumerate(sorted({o["ruc"] for o in d["ordenes"]}))}
        quien = "un mismo proveedor" if d["proveedores"] == 1 else f"{d['proveedores']} proveedores"
        hoja += ["---", f"## {numero[k]}", f"Entidad: {d['entidad']} · {d['objeto']} · del {d['desde']:%d/%m/%Y} al {d['hasta']:%d/%m/%Y}",
                 f"{d['n']} órdenes de {quien} sobre «{d['tema'].lower()}» suman S/ {d['s']:,.2f}; el límite por contrato "
                 f"menor es S/ {d['tope']:,.0f}.", ""]
        for o in sorted(d["ordenes"], key=lambda o: (o["emision"], letras[o["ruc"]]))[:16]:
            hoja.append(f"- Proveedor {letras[o['ruc']]} · {o['emision']} · S/ {o['monto']:,.2f} · "
                        f"{' '.join((o['descripcion'] or '').split())[:240]}")
        if len(d["ordenes"]) > 16:
            hoja.append(f"- … y {len(d['ordenes']) - 16} órdenes más.")
        hoja.append("")
    destino.mkdir(parents=True)
    (destino / "hoja.md").write_text("\n".join(hoja), encoding="utf-8")
    llave = {"casos": {numero[k]: {"clave": casos[k]["clave"], "regla": REGLAS[casos[k]["regla"]][0], "rama": casos[k]["rama"],
                                   "objeto": casos[k]["objeto"], "proveedores": casos[k]["proveedores"]} for k in orden}}
    (destino / "llave.json").write_text(json.dumps(llave, indent=1, ensure_ascii=False), encoding="utf-8")
    with open(destino / "revision.csv", "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        w.writerow(["caso", "caja", "nota"])
        w.writerows([numero[k], "", ""] for k in orden)
    meses = sorted(p.stem for p in (DATOS / "ordenes").glob("*.parquet"))
    cand = Path(candidata) if candidata else CANDIDATAS
    sello = {"spec": "SPEC-0021", "semilla": semilla, "n_quitadas_por_regla": n, "n_vigentes_por_regla": n_vigentes,
             "excluidas": len(vistas), "casos": len(orden), "meses": f"{meses[0]} a {meses[-1]} ({len(meses)})",
             "reglas": {REGLAS[r][0]: {"mitad": f"ajuste: {REGLAS[r][2]}", "alertas": totales[r],
                                       "poblacion_mitad_de_ajuste": poblacion[r],
                                       "vigente_sha256": medir.huella_regla(REGLAS[r][0], vigente),
                                       "candidata_sha256": medir.huella_regla(REGLAS[r][0], cand / REGLAS[r][1])} for r in reglas},
             "sin_objeto_py_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
             "sha256_hoja": hashlib.sha256((destino / "hoja.md").read_bytes()).hexdigest(),
             "sha256_llave": hashlib.sha256((destino / "llave.json").read_bytes()).hexdigest(),
             "sellado": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")}
    (destino / "sello.json").write_text(json.dumps(sello, indent=1, ensure_ascii=False), encoding="utf-8")
    print(json.dumps(sello, indent=1, ensure_ascii=False))
    print(f"\nHoja: {destino / 'hoja.md'}. No abras llave.json hasta terminar la revisión.")
    return destino


def decidir(k, n):
    """La regla de SPEC-0021, fijada antes de sellar: la lista unida entra en las tres reglas si, entre las quitadas,
    la pregunta está en pie en a lo sumo el 40 %."""
    return ("la lista unida reemplaza a las tres" if n and k <= 0.40 * n else "las listas vigentes siguen"), {"en_pie_max": int(0.40 * n)}


def abrir(carpeta):
    carpeta = Path(carpeta)
    sello = json.loads((carpeta / "sello.json").read_text(encoding="utf-8"))
    if hashlib.sha256((carpeta / "llave.json").read_bytes()).hexdigest() != sello["sha256_llave"]:
        sys.exit("La llave no coincide con el sello: la muestra no vale.")
    llave = json.loads((carpeta / "llave.json").read_text(encoding="utf-8"))["casos"]
    with open(carpeta / "revision.csv", encoding="utf-8", newline="") as f:
        revision = {r["caso"].strip(): r for r in csv.DictReader(f)}
    if set(revision) != set(llave) or any(not (r["caja"] or "").strip() or int(r["caja"]) not in CAJAS for r in revision.values()):
        sys.exit("Faltan casos, sobran o hay cajas no válidas.")

    def medida(filtro):
        cajas = [int(revision[c]["caja"]) for c, d in llave.items() if filtro(d)]
        k = cajas.count(4)
        return {"n": len(cajas), "cajas": {CAJAS[x]: cajas.count(x) for x in CAJAS},
                "pregunta_en_pie": [k, len(cajas), *[round(x, 3) for x in medir.clopper_pearson(k, len(cajas))]] if cajas else [0, 0, 0, 1]}
    resultado = {"sello": sello, "ramas": {r: medida(lambda d, r=r: d["rama"] == r) for r in ("quitada", "vigente")},
                 "por_regla": {f"{g} · {r}": medida(lambda d, g=g, r=r: d["regla"] == g and d["rama"] == r)
                               for g in sorted({d["regla"] for d in llave.values()}) for r in ("quitada", "vigente")}}
    k, n = resultado["ramas"]["quitada"]["pregunta_en_pie"][:2]
    resultado["veredicto"], resultado["criterios"] = decidir(k, n)
    resultado["casos"] = [{"caso": c, **llave[c], "caja": int(revision[c]["caja"]), "nota": revision[c]["nota"].strip()} for c in sorted(llave)]
    (carpeta / "resultado.json").write_text(json.dumps(resultado, indent=1, ensure_ascii=False), encoding="utf-8")
    for nombre, r in [*resultado["ramas"].items(), *resultado["por_regla"].items()]:
        kk, nn, lo, hi = r["pregunta_en_pie"]
        print(f"{nombre}: pregunta en pie {kk}/{nn} (IC95 {lo:.0%}–{hi:.0%}); {r['cajas']}")
    print(f"veredicto: {resultado['veredicto']} · {resultado['criterios']}")
    print(f"\nResultado sin nombres: {carpeta / 'resultado.json'}")
    return resultado


if __name__ == "__main__":
    a = sys.argv[1:]
    op = dict(x[2:].split("=", 1) for x in a if x.startswith("--"))
    a = [x for x in a if not x.startswith("--")]
    if a[:1] == ["contar"] and len(a) == 2 and a[1] in REGLAS:
        contar(a[1])
    elif a[:1] == ["sellar"] and len(a) == 4:
        sellar(a[1], int(a[2]), int(a[3]), [x for x in op.get("excluir", "").split(",") if x])
    elif a[:1] == ["abrir"] and len(a) == 2:
        abrir(a[1])
    else:
        sys.exit(__doc__)
