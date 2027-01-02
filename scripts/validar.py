"""Muestras al azar para medir reglas. Uso (con `python -I -X utf8`):

  validar.py regla <id> [n]   casos al azar de una regla, con los pasajes que ayudan a decidir
  validar.py ofertas [n]      postores según el OECE frente al reporte de ofertas del SEACE
  validar.py sellar <id> <semilla> <n> [--excluir=OCID,OCID]
                              muestra sellada de la mitad de prueba: hoja, llave y sello (SPEC-0002, fase 4)
  validar.py abrir <carpeta>  junta revision.csv con la llave y calcula la precisión con su intervalo
  --solo-local                no descarga nada: usa solo documentos ya guardados

CORRUP_EXE cambia el programa que se llama (por defecto target/release/corrup.exe) y CORRUP_HOME, la carpeta de datos.

Va de uno en uno a propósito. El límite de ritmo vive en cada proceso de corrup: lanzar varios
a la vez lo anula y hace que el SEACE rechace al programa (docs/incidentes/2026-12-30).
"""
import csv, datetime, hashlib, json, math, os, re, shlex, subprocess, sys
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
# En Windows, shlex no debe tratar «\\» como escape: se separa sin modo POSIX y se quitan las comillas.
EXE = ([x.strip('"') for x in shlex.split(os.environ["CORRUP_EXE"], posix=os.name != "nt")] if os.environ.get("CORRUP_EXE")
       else [str(RAIZ / "target/release/corrup.exe")])
DATOS = Path(os.environ.get("CORRUP_HOME") or Path(os.environ.get("LOCALAPPDATA") or Path.home() / ".local/share") / "corrup")
SOLO_LOCAL = "--solo-local" in sys.argv
COMPETITIVO = "^(Licitación|Concurso|Subasta|Adjudicación Simplificada)"
BUSCAR = {
    "postor-unico": r"(única? oferta|una \(0?1\) oferta|presentaron|postores)",
    "monto-crece": r"(adenda|adicional|complementari|monto (total )?del contrato)",
    "fraccionamiento": r"(orden de (compra|servicio)|requerimiento|cantidad)",
}


def corrup(*args):
    r = subprocess.run([*EXE, *args, "-q", "-f", "json"], capture_output=True, timeout=300)
    try:
        d = json.loads(r.stdout.decode("utf-8"))
    except json.JSONDecodeError:
        error = r.stderr.decode("utf-8", "replace").strip().splitlines()
        sys.exit(f"ERROR: {' '.join(EXE)} no devolvió JSON (código {r.returncode}). "
                 f"Última línea de su error: {error[-1] if error else '(vacía)'}")
    if not d["ok"]:
        if d["error"]["code"] in ("auth", "quota"):
            sys.exit(f"DETENIDO: {d['error']['message']}\nNo insistas: espera o usa --solo-local.")
        # Un documento caído se informa; cualquier otro error (p. ej. SQL mal escrito) debe verse.
        if args[0] == "documento":
            return []
        sys.exit(f"ERROR: {d['error']['message']}")
    return d["rows"] or ([d["data"]] if d["data"] else [])


def sql(q):
    return corrup("sql", q, "--max", "100000")


def leer(url):
    ficha = DATOS / "documentos" / (hashlib.sha256(url.encode()).hexdigest()[:24] + ".json")
    if SOLO_LOCAL and not ficha.exists():
        return None
    r = corrup("documento", url)
    return r[0] if r else None


def regla(ident, n):
    assert re.fullmatch(r"[a-z-]+", ident), "id de regla no válido"
    # Cambia la semilla para una muestra nueva; anótala en docs/validacion.md. Desde DT-012 el id incluye el
    # detalle: este orden ya no reproduce las muestras «muestra1» del 2026-12-28 (validacion.md lo dice).
    for c in sql(f"SELECT ocid, detalle FROM alerta WHERE regla='{ident}' ORDER BY md5('muestra1'||id) LIMIT {n}"):
        print(f"\n== {c['ocid']} | {c['detalle']}")
        for d in sql(f"SELECT titulo, url FROM documento WHERE ocid='{c['ocid']}' AND tipo IN "
                     "('evaluationReports','awardNotice','contractSigned','contractAnnexe') ORDER BY publicado DESC LIMIT 4"):
            doc = leer(d["url"])
            if not doc:
                print(f"  [{d['titulo']}] no disponible")
                continue
            print(f"  [{d['titulo']}] {doc['estado']}, {doc['total_paginas']} pág")
            for p in doc["paginas"][:60]:
                t = " ".join(p["texto"].split())
                m = re.search("(?i)" + BUSCAR.get(ident, r"(oferta|monto|postor)"), t)
                if m:
                    print(f"    p{p['pagina']}: …{t[max(0, m.start() - 90):m.end() + 130]}…")


def ofertas(n):
    cuenta = {"igual": 0, "menos en el reporte": 0, "más en el reporte": 0, "no disponible": 0}
    una_sola = 0
    # Con --solo-local se recorre toda la lista hasta reunir n: casi nada está guardado.
    casos = sql(f"""SELECT d.ocid, p.postores_oece, arg_max(d.url, d.publicado) AS url FROM documento d JOIN proceso p USING (ocid)
        WHERE d.titulo = 'Documentos de Presentación de Propuestas' AND regexp_matches(p.metodo, '{COMPETITIVO}')
          AND p.postores_oece BETWEEN 1 AND 8 AND EXISTS (SELECT 1 FROM adjudicacion a WHERE a.ocid = p.ocid)
        GROUP BY d.ocid, p.postores_oece ORDER BY md5('of1' || d.ocid) LIMIT {100000 if SOLO_LOCAL else n}""")
    for c in casos:
        doc = leer(c["url"])
        if not doc or not doc.get("paginas"):
            cuenta["no disponible"] += 1
            continue
        texto = "\n".join(p["texto"] for p in doc["paginas"])
        # El texto sale pegado («18:20486751151»): el RUC no siempre tiene un espacio delante.
        rucs = set(re.findall(r"(?<!\d)((?:10|15|17|20)\d{9})(?!\d)", texto))
        k = "igual" if len(rucs) == c["postores_oece"] else "menos en el reporte" if len(rucs) < c["postores_oece"] else "más en el reporte"
        cuenta[k] += 1
        una_sola += len(rucs) == 1 < c["postores_oece"]
        print(f"{c['ocid']}: OECE {c['postores_oece']}, reporte {len(rucs)}")
        if sum(cuenta.values()) - cuenta["no disponible"] >= n:
            break
    print(cuenta, "| una sola oferta que la regla no ve:", una_sola)


# ---------------------------------------------------------------- muestras selladas (SPEC-0002, fase 4)

# Misma mitad para siempre: se mide en la de prueba; una corrección se ajusta solo en la de ajuste.
PRUEBA = "substr(md5('corrup-particion|' || ocid), 1, 1) >= '8'"
CAJAS = {1: "dato incorrecto", 2: "regla mal aplicada", 3: "explicación inocente", 4: "pregunta en pie", 5: "no verificable"}


def pasajes(ident, ocid):
    """Los documentos del caso y las líneas que ayudan a decidir. Lo que no se pudo leer se declara."""
    lineas = []
    for d in sql(f"SELECT titulo, url FROM documento WHERE ocid='{ocid}' AND tipo IN "
                 "('evaluationReports','awardNotice','contractSigned','contractAnnexe') ORDER BY publicado DESC LIMIT 4"):
        doc = leer(d["url"])
        if not doc:
            lineas.append(f"  [{d['titulo']}] no disponible")
            continue
        lineas.append(f"  [{d['titulo']}] {doc['estado']}, {doc['total_paginas']} pág · {d['url']}")
        for pg in doc["paginas"][:60]:
            t = " ".join(pg["texto"].split())
            m = re.search("(?i)" + BUSCAR.get(ident, r"(oferta|monto|postor)"), t)
            if m:
                lineas.append(f"    p{pg['pagina']}: …{t[max(0, m.start() - 90):m.end() + 130]}…")
    return lineas or ["  sin documentos enlazados"]


def sellar(ident, semilla, n, excluir):
    """Saca n alertas al azar de la mitad de prueba y escribe hoja, llave y sello antes de revisar."""
    assert re.fullmatch(r"[a-z-]+", ident) and re.fullmatch(r"[a-z0-9-]+", semilla), "regla o semilla no válidas"
    assert all(re.fullmatch(r"[A-Za-z0-9-]+", x) for x in excluir), "OCID no válido"
    destino = DATOS / "muestras" / f"{ident}-{semilla}"
    if destino.exists():
        sys.exit(f"{destino} ya existe: una muestra sellada no se rehace. Usa otra semilla.")
    fuera = "(" + ",".join(f"'{x}'" for x in excluir) + ")" if excluir else "('')"
    (total, prueba, version), = [(f["total"], f["prueba"], f["version"]) for f in sql(
        f"SELECT count(*) AS total, count(*) FILTER ({PRUEBA}) AS prueba, max(version) AS version FROM alerta WHERE regla='{ident}'")]
    casos = sql(f"""SELECT ocid, detalle, left(md5(ocid || '|' || detalle), 10) AS clave FROM alerta
        WHERE regla='{ident}' AND ocid IS NOT NULL AND {PRUEBA} AND ocid NOT IN {fuera}
        ORDER BY md5('{semilla}|' || ocid || '|' || detalle) LIMIT {int(n)}""")
    if len(casos) < n:
        sys.exit(f"Solo hay {len(casos)} alertas en la mitad de prueba: no se sella.")
    hoja = [f"# Hoja de revisión: {ident}, semilla «{semilla}»", "",
            "Anota en `revision.csv` (caso,caja,nota) una caja por caso; la nota no lleva nombres:", ""]
    hoja += [f"{k}. **{v}**" for k, v in CAJAS.items()]
    hoja += ["", "Criterios en docs/specs/SPEC-0002-validar-reglas.md (fase 4).", ""]
    llave = {"casos": {}}
    for i, c in enumerate(casos):
        caso = f"C{i + 1:03}"
        hoja += ["---", f"## {caso} · {c['ocid']}", f"La regla afirma: {c['detalle']}", "", *pasajes(ident, c["ocid"]), ""]
        llave["casos"][caso] = {"clave": c["clave"], "ocid": c["ocid"], "versiones": [f"v{version}"], "celda_en": []}
    destino.mkdir(parents=True)
    (destino / "hoja.md").write_text("\n".join(hoja), encoding="utf-8")
    (destino / "llave.json").write_text(json.dumps(llave, indent=1, ensure_ascii=False), encoding="utf-8")
    sello = {"regla": ident, "version": version, "semilla": semilla, "n": n, "alertas": total, "alertas_mitad_prueba": prueba,
             "mitad": f"prueba: {PRUEBA}", "excluidos": sorted(excluir),
             "sha256_hoja": hashlib.sha256((destino / "hoja.md").read_bytes()).hexdigest(),
             "sha256_llave": hashlib.sha256((destino / "llave.json").read_bytes()).hexdigest(),
             "sellado": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")}
    (destino / "sello.json").write_text(json.dumps(sello, indent=1, ensure_ascii=False), encoding="utf-8")
    print(json.dumps(sello, indent=1, ensure_ascii=False))
    print(f"\nHoja: {destino / 'hoja.md'}. Publica sello.json antes de revisar.")


def clopper_pearson(k, n, alfa=0.05):
    """Intervalo exacto: 8 de 8 → al menos 63 %."""
    if n == 0:
        return 0.0, 1.0
    cola = lambda p, desde: sum(math.comb(n, i) * p ** i * (1 - p) ** (n - i) for i in range(desde, n + 1))
    def biseccion(f):
        a, b = 0.0, 1.0
        for _ in range(60):
            m = (a + b) / 2
            a, b = (m, b) if f(m) else (a, m)
        return (a + b) / 2
    return (0.0 if k == 0 else biseccion(lambda p: cola(p, k) < alfa / 2),
            1.0 if k == n else biseccion(lambda p: 1 - cola(p, k + 1) > alfa / 2))


def abrir(carpeta):
    """Comprueba el sello, junta la revisión y calcula la afirmación sostenida sobre lo verificable y una cota pesimista."""
    carpeta = Path(carpeta)
    sello = json.loads((carpeta / "sello.json").read_text(encoding="utf-8"))
    if hashlib.sha256((carpeta / "llave.json").read_bytes()).hexdigest() != sello["sha256_llave"]:
        sys.exit("La llave no coincide con el sello: la muestra no vale.")
    llave = json.loads((carpeta / "llave.json").read_text(encoding="utf-8"))["casos"]
    with open(carpeta / "revision.csv", encoding="utf-8", newline="") as f:
        revision = {r["caso"].strip(): r for r in csv.DictReader(f)}
    if set(revision) != set(llave) or any(int(r["caja"]) not in CAJAS for r in revision.values()):
        sys.exit("Faltan casos, sobran o hay cajas no válidas.")
    cajas = [int(revision[c]["caja"]) for c in sorted(llave)]
    n, verificables, cierto = len(cajas), len(cajas) - cajas.count(5), cajas.count(3) + cajas.count(4)
    ic = lambda k, m: [k, m, *[round(x, 3) for x in clopper_pearson(k, m)]]
    resultado = {"sello": sello, "cajas": {CAJAS[k]: cajas.count(k) for k in CAJAS},
                 "afirmacion_sostenida": ic(cierto, verificables), "cota_pesimista": ic(cierto, n),
                 "valida": cajas.count(5) <= n // 3,
                 "casos": [{"caso": c, "clave": llave[c]["clave"], "ocid": llave[c]["ocid"], "caja": int(revision[c]["caja"]),
                            "nota": revision[c]["nota"].strip()} for c in sorted(llave)]}
    (carpeta / "resultado.json").write_text(json.dumps(resultado, indent=1, ensure_ascii=False), encoding="utf-8")
    k, m, lo, hi = resultado["afirmacion_sostenida"]
    print(f"{sello['regla']} v{sello['version']}: afirmación sostenida {k}/{m} (IC95 {lo:.0%}–{hi:.0%}); "
          f"cota pesimista {cierto}/{n}; {resultado['cajas']}" + ("" if resultado["valida"] else "; NO VALE: demasiados no verificables"))


if __name__ == "__main__":
    a = [x for x in sys.argv[1:] if not x.startswith("--")]
    if a[:1] == ["regla"] and len(a) > 1:
        regla(a[1], int(a[2]) if len(a) > 2 else 8)
    elif a[:1] == ["ofertas"]:
        ofertas(int(a[1]) if len(a) > 1 else 20)
    elif a[:1] == ["sellar"] and len(a) == 4:
        excl = next((x.split("=", 1)[1] for x in sys.argv if x.startswith("--excluir=")), "")
        sellar(a[1], a[2], int(a[3]), [x for x in excl.split(",") if x])
    elif a[:1] == ["abrir"] and len(a) == 2:
        abrir(a[1])
    else:
        sys.exit(__doc__)
