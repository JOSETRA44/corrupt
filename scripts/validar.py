"""Muestras al azar para medir reglas. Uso (con `python -I -X utf8`):

  validar.py regla <id> [n]   casos al azar de una regla, con los pasajes que ayudan a decidir
  validar.py ofertas [n]      postores según el OECE frente al reporte de ofertas del SEACE
  --solo-local                no descarga nada: usa solo documentos ya guardados

Va de uno en uno a propósito. El límite de ritmo vive en cada proceso de corrup: lanzar varios
a la vez lo anula y hace que el SEACE rechace al programa (docs/incidentes/2026-12-30).
"""
import hashlib, json, os, re, subprocess, sys
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
EXE = RAIZ / "target/release/corrup.exe"
DATOS = Path(os.environ.get("CORRUP_HOME") or Path(os.environ["LOCALAPPDATA"]) / "corrup")
SOLO_LOCAL = "--solo-local" in sys.argv
COMPETITIVO = "^(Licitación|Concurso|Subasta|Adjudicación Simplificada)"
BUSCAR = {
    "postor-unico": r"(única? oferta|una \(0?1\) oferta|presentaron|postores)",
    "monto-crece": r"(adenda|adicional|complementari|monto (total )?del contrato)",
    "fraccionamiento": r"(orden de (compra|servicio)|requerimiento|cantidad)",
}


def corrup(*args):
    r = subprocess.run([EXE, *args, "-q", "-f", "json"], capture_output=True, timeout=300)
    d = json.loads(r.stdout.decode("utf-8"))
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
    # Cambia la semilla para una muestra nueva; anótala en docs/validacion.md.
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
    casos = sql(f"""SELECT d.ocid, p.ofertas, arg_max(d.url, d.publicado) AS url FROM documento d JOIN proceso p USING (ocid)
        WHERE d.titulo = 'Documentos de Presentación de Propuestas' AND regexp_matches(p.metodo, '{COMPETITIVO}')
          AND p.ofertas BETWEEN 1 AND 8 AND EXISTS (SELECT 1 FROM adjudicacion a WHERE a.ocid = p.ocid)
        GROUP BY d.ocid, p.ofertas ORDER BY md5('of1' || d.ocid) LIMIT {100000 if SOLO_LOCAL else n}""")
    for c in casos:
        doc = leer(c["url"])
        if not doc or not doc.get("paginas"):
            cuenta["no disponible"] += 1
            continue
        texto = "\n".join(p["texto"] for p in doc["paginas"])
        # El texto sale pegado («18:20486751151»): el RUC no siempre tiene un espacio delante.
        rucs = set(re.findall(r"(?<!\d)((?:10|15|17|20)\d{9})(?!\d)", texto))
        k = "igual" if len(rucs) == c["ofertas"] else "menos en el reporte" if len(rucs) < c["ofertas"] else "más en el reporte"
        cuenta[k] += 1
        una_sola += len(rucs) == 1 < c["ofertas"]
        print(f"{c['ocid']}: OECE {c['ofertas']}, reporte {len(rucs)}")
        if sum(cuenta.values()) - cuenta["no disponible"] >= n:
            break
    print(cuenta, "| una sola oferta que la regla no ve:", una_sola)


if __name__ == "__main__":
    a = [x for x in sys.argv[1:] if not x.startswith("--")]
    if a[:1] == ["regla"] and len(a) > 1:
        regla(a[1], int(a[2]) if len(a) > 2 else 8)
    elif a[:1] == ["ofertas"]:
        ofertas(int(a[1]) if len(a) > 1 else 20)
    else:
        sys.exit(__doc__)
