"""SPEC-0031: mide `buena-pro-sobre-referencial` con los archivos de CONOSCE, sin el OECE ni el binario.

Uso (con `python -I -X utf8`, `CORRUP_MEDIR` apuntando a los datos de `medir.py`):

  referencial.py cargar <carpeta con ADJ*.xlsx, CON*.xlsx y POS*.xlsx>   los pasa a Parquet en $CORRUP_MEDIR/referencial/
  referencial.py alertas [carpeta]                                      cuenta las alertas de la candidata
  referencial.py sellar <semilla> <n> [carpeta]                         n alertas al azar en una hoja ciega
  referencial.py abrir <carpeta de la muestra>                          junta la revisión con la llave y aplica la regla

ADJ son las adjudicaciones de CONOSCE (buena pro por ítem), CON los contratos y POS quién ofertó. La tabla
`buena_pro` tiene las columnas que tendría en `corrup`. La hoja lleva nombres de entidades y no sale del equipo:
se publican el sello y el resultado.
"""
import csv, datetime, hashlib, json, re, sys, zipfile
from pathlib import Path
from xml.etree.ElementTree import iterparse

sys.path.insert(0, str(Path(__file__).resolve().parent))
import medir  # noqa: E402
import repartida  # noqa: E402

DATOS = medir.DATOS
IDENT = "buena-pro-sobre-referencial"
CANDIDATA = medir.RAIZ / "docs" / "candidatas" / IDENT
CAJAS = repartida.CAJAS
# Prefijo del archivo, tabla, columnas del archivo → columnas de la tabla, y cuáles llevan `PE-RUC-`, son números o días.
ARCHIVOS = {
    "ADJ": ("buena_pro", {"CODIGOCONVOCATORIA": "convocatoria", "N_ITEM": "item", "ENTIDAD_RUC": "entidad_id", "ENTIDAD": "entidad",
                          "OBJETOCONTRACTUAL": "objeto", "TIPOPROCESOSELECCION": "tipo", "DESCRIPCION_ITEM": "descripcion_item",
                          "ESTADO_ITEM": "estado", "MONTO_REFERENCIAL_ITEM_SOLES": "referencial", "MONTO_ADJUDICADO_ITEM_SOLES": "adjudicado",
                          "RUC PROVEEDOR": "proveedor_id", "PROVEEDOR": "proveedor", "FECHA_CONVOCATORIA": "convocada", "FECHA_BUENAPRO": "fecha"}),
    "CON": ("contrato_seace", {"CODIGOCONVOCATORIA": "convocatoria", "N_COD_CONTRATO": "contrato_id", "RUC_CONTRATISTA": "proveedor_id",
                               "MONTO_CONTRATADO_TOTAL": "monto", "MONEDA": "moneda"}),
    "POS": ("oferta", {"CODIGO_CONVOCATORIA": "convocatoria", "N_ITEM": "item", "RUC_CODIGO_POSTOR": "proveedor_id"}),
}
RUC = {"entidad_id", "proveedor_id"}
NUMERO = {"referencial", "adjudicado", "monto"}
DIA = {"convocada", "fecha"}


def leer_xlsx(ruta, columnas):
    """Filas de la primera hoja, solo las columnas pedidas por su nombre en la cabecera, en flujo."""
    with zipfile.ZipFile(ruta) as z:
        textos = []
        with z.open("xl/sharedStrings.xml") as s:
            for _, e in iterparse(s):
                if e.tag == medir.NS + "si":
                    textos.append("".join(x.text or "" for x in e.iter(medir.NS + "t")))
                    e.clear()
        col = None
        with z.open("xl/worksheets/sheet1.xml") as hoja:
            for evento, e in iterparse(hoja, ("start", "end")):
                if evento == "start" or e.tag != medir.NS + "row":
                    continue
                celdas = {re.sub(r"\d", "", c.get("r")): medir.texto_celda(c, textos.__getitem__) for c in e.iter(medir.NS + "c")}
                e.clear()
                if col is None:
                    cabecera = {(v or "").strip(): k for k, v in celdas.items()}
                    faltan = [c for c in columnas if c not in cabecera]
                    if faltan:
                        raise RuntimeError(f"{ruta.name}: faltan las columnas {faltan}")
                    col = [cabecera[c] for c in columnas]
                    continue
                yield [(celdas.get(k) or "").strip() or None for k in col]


def dia(x):
    """Como `dia()` de conosce.rs: `aaaa-mm-dd…` o `dd/mm/aaaa`."""
    if not x:
        return None
    d = x[:10]
    if "/" in d:
        p = d.split("/")
        d = f"{p[2]}-{p[1]}-{p[0]}" if len(p) == 3 else d
    return d if re.fullmatch(r"(19|20|21)\d\d-\d\d-\d\d", d) else None


def cargar(carpeta):
    destino = DATOS / "referencial"
    destino.mkdir(parents=True, exist_ok=True)
    c = medir.duckdb.connect()
    resumen = {}
    for prefijo, (tabla, columnas) in ARCHIVOS.items():
        nombres, n = ["anio", *columnas.values()], 0
        plano = destino / f"{tabla}.csv"
        with open(plano, "w", encoding="utf-8", newline="") as f:
            w = csv.writer(f)
            w.writerow(nombres)
            for ruta in sorted(Path(carpeta).glob(f"{prefijo}20[0-9][0-9].xlsx")):
                for fila in leer_xlsx(ruta, list(columnas)):
                    v = dict(zip(columnas.values(), fila))
                    for k in RUC & v.keys():
                        v[k] = f"PE-RUC-{v[k]}" if v[k] else None
                    for k in DIA & v.keys():
                        v[k] = dia(v[k])
                    w.writerow([ruta.stem[-4:], *v.values()])
                    n += 1
        tipos = ", ".join(f"'{x}': '{'INTEGER' if x == 'anio' else 'DOUBLE' if x in NUMERO else 'DATE' if x in DIA else 'VARCHAR'}'" for x in nombres)
        c.execute(f"""COPY (SELECT * FROM read_csv('{plano.as_posix()}', header = true, columns = {{{tipos}}}))
                      TO '{(destino / f'{tabla}.parquet').as_posix()}'""")
        plano.unlink()
        resumen[tabla] = n
    huellas = {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(Path(carpeta).glob("*.xlsx")) if p.name[:3] in ARCHIVOS}
    (destino / "huellas.json").write_text(json.dumps(huellas, indent=1), encoding="utf-8")
    print(json.dumps(resumen))
    return resumen


def conectar():
    c = medir.conectar(memoria=True)
    for t in ("buena_pro", "contrato_seace", "oferta"):
        ruta = DATOS / "referencial" / f"{t}.parquet"
        if not ruta.exists():
            sys.exit(f"Falta {ruta}: referencial.py cargar <carpeta>")
        c.execute(f"CREATE OR REPLACE VIEW {t} AS SELECT * FROM read_parquet('{ruta.as_posix()}')")
    return c


def tabla_alertas(c, carpeta):
    ficha, sql = medir.leer_regla(IDENT, carpeta)
    c.execute(f"""CREATE OR REPLACE TEMP TABLE alerta AS SELECT DISTINCT *, left(md5(ocid || '|' || detalle), 10) AS clave FROM ({sql})""")
    return ficha


def alertas(carpeta=CANDIDATA):
    c = conectar()
    ficha = tabla_alertas(c, carpeta)
    total, convocatorias, entidades, exceso = c.execute(
        "SELECT count(*), count(DISTINCT ocid), count(DISTINCT entidad_id), median(valor) FROM alerta").fetchone()
    r = {"version": ficha["version"], "alertas": total, "convocatorias": convocatorias, "entidades": entidades,
         "mediana_adjudicado_sobre_referencial": round(exceso or 0, 3),
         "por_objeto": dict(c.execute("SELECT split_part(split_part(detalle, '(', 2), ',', 1), count(*) FROM alerta GROUP BY 1 ORDER BY 1").fetchall())}
    print(json.dumps(r, ensure_ascii=False))
    return r


def sellar(semilla, n, carpeta=CANDIDATA):
    destino = DATOS / "muestras" / f"{IDENT}-{semilla}"
    if destino.exists():
        sys.exit(f"{destino} ya existe: una muestra sellada no se rehace.")
    c = conectar()
    ficha = tabla_alertas(c, carpeta)
    total, = c.execute("SELECT count(*) FROM alerta").fetchone()
    casos = c.execute("""
        SELECT a.clave, a.ocid, a.entidad, a.sujeto_id, a.detalle, a.valor,
               (SELECT any_value(b.tipo) FROM buena_pro b WHERE b.convocatoria = a.ocid),
               (SELECT min(b.convocada) FROM buena_pro b WHERE b.convocatoria = a.ocid),
               (SELECT string_agg(DISTINCT b.descripcion_item, ' | ') FROM buena_pro b WHERE b.convocatoria = a.ocid AND b.proveedor_id = a.sujeto_id),
               (SELECT count(DISTINCT o.proveedor_id) FROM oferta o WHERE o.convocatoria = a.ocid),
               (SELECT list(DISTINCT k.monto ORDER BY k.monto) FROM contrato_seace k WHERE k.convocatoria = a.ocid AND k.proveedor_id = a.sujeto_id),
               (SELECT sum(b.referencial) FROM buena_pro b WHERE b.convocatoria = a.ocid AND b.proveedor_id = a.sujeto_id),
               (SELECT sum(b.adjudicado) FROM buena_pro b WHERE b.convocatoria = a.ocid AND b.proveedor_id = a.sujeto_id),
               (SELECT count(*) FROM buena_pro b WHERE b.convocatoria = a.ocid)
        FROM alerta a ORDER BY md5(? || '|' || a.clave) LIMIT ?""", [semilla, n]).fetchall()
    orden = sorted(casos, key=lambda f: hashlib.md5(f"{semilla}|hoja|{f[0]}".encode()).hexdigest())
    hoja = [f"# Hoja ciega: SPEC-0031, semilla «{semilla}»", "", "Anota en `revision.csv` (caso,caja,nota) una caja por caso:", ""]
    hoja += [f"{k}. **{v}**" for k, v in CAJAS.items()]
    hoja += ["", "Criterio en docs/specs/SPEC-0031-buena-pro-sobre-el-valor-referencial.md. Sin nombres en la nota.", ""]
    llave = {}
    for i, (clave, ocid, entidad, _, detalle, valor, tipo, convocada, desc, postores, contratos, ref_g, adj_g, items) in enumerate(orden):
        caso = f"B{i + 1:03}"
        hoja += ["---", f"## {caso}", f"Entidad: {entidad} · convocatoria {ocid} · {tipo} · convocada el {convocada}",
                 f"- {detalle}", f"- Lo que ganó el mismo proveedor en esta convocatoria: valor referencial S/ {ref_g or 0:,.2f}, adjudicado S/ {adj_g or 0:,.2f}"
                 f" ({items} ítems en la convocatoria).",
                 f"- Postores que ofertaron (CONOSCE): {postores}.",
                 f"- Contratos registrados del ganador en esta convocatoria: {', '.join(f'S/ {m:,.2f}' for m in (contratos or []) if m is not None) or 'ninguno'}.",
                 f"- Qué se contrató: {' '.join((desc or '').split())[:400]}", ""]
        llave[caso] = {"clave": clave, "ocid": ocid, "valor": round(valor, 4)}
    destino.mkdir(parents=True)
    (destino / "hoja.md").write_text("\n".join(hoja), encoding="utf-8")
    (destino / "llave.json").write_text(json.dumps({"casos": llave}, indent=1), encoding="utf-8")
    with open(destino / "revision.csv", "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        w.writerow(["caso", "caja", "nota"])
        w.writerows([k, "", ""] for k in llave)
    huellas = DATOS / "referencial" / "huellas.json"
    sello = {"spec": "SPEC-0031", "regla": IDENT, "version": ficha["version"], "semilla": semilla, "n": n, "casos": len(llave),
             "alertas_totales": total, "regla_sha256": medir.huella_regla(IDENT, carpeta),
             "referencial_py_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
             "archivos_sha256": json.loads(huellas.read_text(encoding="utf-8")) if huellas.exists() else {},
             "sha256_hoja": hashlib.sha256((destino / "hoja.md").read_bytes()).hexdigest(),
             "sha256_llave": hashlib.sha256((destino / "llave.json").read_bytes()).hexdigest(),
             "sellado": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")}
    (destino / "sello.json").write_text(json.dumps(sello, indent=1, ensure_ascii=False), encoding="utf-8")
    print(json.dumps(sello, indent=1, ensure_ascii=False))
    return destino


def abrir(carpeta):
    """La regla de SPEC-0031 es la de SPEC-0006 (`repartida.decidir`)."""
    carpeta = Path(carpeta)
    sello = json.loads((carpeta / "sello.json").read_text(encoding="utf-8"))
    if hashlib.sha256((carpeta / "llave.json").read_bytes()).hexdigest() != sello["sha256_llave"]:
        sys.exit("La llave no coincide con el sello: la muestra no vale.")
    llave = json.loads((carpeta / "llave.json").read_text(encoding="utf-8"))["casos"]
    with open(carpeta / "revision.csv", encoding="utf-8", newline="") as f:
        revision = {r["caso"].strip(): r for r in csv.DictReader(f)}
    if set(revision) != set(llave) or any(not (r["caja"] or "").strip() or int(r["caja"]) not in CAJAS for r in revision.values()):
        sys.exit("Faltan casos, sobran o hay cajas no válidas.")
    cajas = [int(revision[k]["caja"]) for k in llave]
    k, n = cajas.count(4), len(cajas)
    veredicto, criterios = repartida.decidir(sello["alertas_totales"], k, n)
    resultado = {"sello": sello, "n": n, "cajas": {CAJAS[x]: cajas.count(x) for x in CAJAS},
                 "pregunta_en_pie": [k, n, *[round(x, 3) for x in medir.clopper_pearson(k, n)]], "veredicto": veredicto, "criterios": criterios,
                 "casos": [{"caso": c, **llave[c], "caja": int(revision[c]["caja"]), "nota": revision[c]["nota"].strip()} for c in sorted(llave)]}
    (carpeta / "resultado.json").write_text(json.dumps(resultado, indent=1, ensure_ascii=False), encoding="utf-8")
    _, _, lo, hi = resultado["pregunta_en_pie"]
    print(f"pregunta en pie {k}/{n} (IC95 {lo:.0%}–{hi:.0%}); {resultado['cajas']}\nveredicto: {veredicto} · {criterios}")
    return resultado


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[:1] == ["cargar"] and len(a) == 2:
        cargar(a[1])
    elif a[:1] == ["alertas"] and len(a) <= 2:
        alertas(a[1] if len(a) == 2 else CANDIDATA)
    elif a[:1] == ["sellar"] and len(a) in (3, 4):
        sellar(a[1], int(a[2]), a[3] if len(a) == 4 else CANDIDATA)
    elif a[:1] == ["abrir"] and len(a) == 2:
        abrir(a[1])
    else:
        sys.exit(__doc__)
