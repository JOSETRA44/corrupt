"""SPEC-0033 a SPEC-0035: mide `ganadores-se-turnan` u `oferta-de-resguardo` (según la carpeta) con CONOSCE, sin el OECE.

Uso (con `python -I -X utf8`, `CORRUP_MEDIR` apuntando a los datos; antes, `referencial.py cargar <carpeta>`):

  turnos.py alertas [carpeta]                cuenta las alertas de la candidata
  turnos.py sellar <semilla> <n> [carpeta] [--excluir=llave.json,...]
                                             n alertas al azar en una hoja ciega (empresas como A y B), sin las ya vistas
  turnos.py abrir <carpeta de la muestra>    junta la revisión con la llave y aplica la regla de SPEC-0033

La hoja lleva el nombre de la entidad y las descripciones, y no sale del equipo: se publican el sello y el resultado.
"""
import csv, datetime, hashlib, json, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import medir  # noqa: E402
import referencial  # noqa: E402
import repartida  # noqa: E402

DATOS = medir.DATOS
IDENT = "ganadores-se-turnan"
CANDIDATA = medir.RAIZ / "docs" / "candidatas" / IDENT
CAJAS = repartida.CAJAS


CRITERIO = {"ganadores-se-turnan": "SPEC-0034-ganadores-se-turnan-v2.md", "oferta-de-resguardo": "SPEC-0035-oferta-de-resguardo.md"}


def regla_de(carpeta):
    """El id de la regla que hay en la carpeta (su único .toml)."""
    return next(Path(carpeta).glob("*.toml")).stem


def tabla_alertas(c, carpeta):
    ficha, sql = medir.leer_regla(regla_de(carpeta), carpeta)
    c.execute(f"CREATE OR REPLACE TEMP TABLE alerta AS SELECT *, left(md5(entidad_id || '|' || sujeto_id), 10) AS clave FROM ({sql})")
    return ficha


def alertas(carpeta=CANDIDATA):
    c = referencial.conectar()
    ficha = tabla_alertas(c, carpeta)
    total, distintos, entidades = c.execute("SELECT count(*), count(DISTINCT clave), count(DISTINCT entidad_id) FROM alerta").fetchone()
    r = {"version": ficha["version"], "alertas": total, "claves_distintas": distintos, "entidades": entidades}
    print(json.dumps(r, ensure_ascii=False))
    return r


def concursos(c, entidad_id, a, b):
    """Cada concurso de la entidad en que ofertaron las dos, con quién ganó."""
    return c.execute("""
        WITH postula AS (SELECT DISTINCT convocatoria, item, proveedor_id FROM oferta),
             juntas AS (SELECT convocatoria, item FROM postula WHERE proveedor_id = ? INTERSECT SELECT convocatoria, item FROM postula WHERE proveedor_id = ?)
        SELECT j.convocatoria, j.item, min(g.fecha), any_value(g.tipo), any_value(g.objeto), any_value(g.descripcion_item),
               (SELECT count(DISTINCT p.proveedor_id) FROM postula p WHERE p.convocatoria = j.convocatoria AND p.item = j.item),
               list(DISTINCT g.proveedor_id), sum(g.adjudicado), sum(g.referencial)
        FROM juntas j JOIN buena_pro g ON g.convocatoria = j.convocatoria AND g.item = j.item
        WHERE g.entidad_id = ? AND g.estado IN ('Contratado', 'Consentido', 'Adjudicado')
        GROUP BY j.convocatoria, j.item ORDER BY min(g.fecha), j.convocatoria, j.item""", [a, b, entidad_id]).fetchall()


def sellar(semilla, n, carpeta=CANDIDATA, excluir=()):
    ident = regla_de(carpeta)
    destino = DATOS / "muestras" / f"{ident}-{semilla}"
    if destino.exists():
        sys.exit(f"{destino} ya existe: una muestra sellada no se rehace.")
    c = referencial.conectar()
    ficha = tabla_alertas(c, carpeta)
    total, = c.execute("SELECT count(*) FROM alerta").fetchone()
    vistas = sorted({d["clave"] for r in excluir for d in json.loads(Path(r).read_text(encoding="utf-8"))["casos"].values()})
    c.execute("CREATE OR REPLACE TEMP TABLE vista (clave VARCHAR)")
    if vistas:
        c.executemany("INSERT INTO vista VALUES (?)", [[k] for k in vistas])
    poblacion, = c.execute("SELECT count(*) FROM alerta WHERE clave NOT IN (SELECT clave FROM vista)").fetchone()
    elegidas = c.execute("""SELECT clave, entidad_id, entidad, sujeto_id, detalle FROM alerta WHERE clave NOT IN (SELECT clave FROM vista)
                            ORDER BY md5(? || '|' || clave) LIMIT ?""", [semilla, n]).fetchall()
    orden = sorted(elegidas, key=lambda f: hashlib.md5(f"{semilla}|hoja|{f[0]}".encode()).hexdigest())
    spec = CRITERIO.get(ident, "SPEC-0033-ganadores-que-se-turnan.md")[:9] if excluir or ident != IDENT else "SPEC-0033"
    hoja = [f"# Hoja ciega: {spec}, semilla «{semilla}»", "",
            "Cada caso son dos empresas (A y B) y los concursos de una entidad en que ofertaron las dos.",
            "Anota en `revision.csv` (caso,caja,nota) una caja por caso:", ""]
    hoja += [f"{k}. **{v}**" for k, v in CAJAS.items()]
    criterio = CRITERIO[ident] if excluir or ident != IDENT else "SPEC-0033-ganadores-que-se-turnan.md"
    hoja += ["", f"Criterio en docs/specs/{criterio}. Sin nombres en la nota.", ""]
    llave = {}
    for i, (clave, entidad_id, entidad, sujeto_id, detalle) in enumerate(orden):
        caso = f"T{i + 1:03}"
        a, b = sujeto_id.split("+")
        letra = {a: "A", b: "B"}
        filas = concursos(c, entidad_id, a, b)
        hoja += ["---", f"## {caso}", f"Entidad: {entidad}", f"Resumen de la regla: {detalle.replace('una ganó', 'A ganó').replace('la otra', 'B')}", "",
                 "| Buena pro | Tipo | Objeto | Postores | Ganó | Adjudicado | Valor referencial | Qué se compró |", "|---|---|---|---|---|---|---|---|"]
        for _, _, fecha, tipo, objeto, desc, postores, ganadores, adjudicado, ref in filas:
            gano = ",".join(sorted(letra.get(g, "otra") for g in ganadores))
            hoja.append(f"| {fecha or ''} | {tipo or ''} | {objeto or ''} | {postores} | {gano} | {adjudicado or 0:,.2f} | {ref or 0:,.2f} | "
                        f"{' '.join((desc or '').split())[:160].replace('|', '/')} |")
        hoja.append("")
        llave[caso] = {"clave": clave, "concursos": len(filas)}
    destino.mkdir(parents=True)
    (destino / "hoja.md").write_text("\n".join(hoja), encoding="utf-8")
    (destino / "llave.json").write_text(json.dumps({"casos": llave}, indent=1), encoding="utf-8")
    with open(destino / "revision.csv", "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        w.writerow(["caso", "caja", "nota"])
        w.writerows([k, "", ""] for k in llave)
    huellas = DATOS / "referencial" / "huellas.json"
    sello = {"spec": spec, "regla": ident, "version": ficha["version"], "semilla": semilla, "n": n, "casos": len(llave),
             "alertas_totales": total, "excluidas": len(vistas), "poblacion_sin_vistas": poblacion, "regla_sha256": medir.huella_regla(ident, carpeta),
             "turnos_py_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
             "archivos_sha256": json.loads(huellas.read_text(encoding="utf-8")) if huellas.exists() else {},
             "sha256_hoja": hashlib.sha256((destino / "hoja.md").read_bytes()).hexdigest(),
             "sha256_llave": hashlib.sha256((destino / "llave.json").read_bytes()).hexdigest(),
             "sellado": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")}
    (destino / "sello.json").write_text(json.dumps(sello, indent=1, ensure_ascii=False), encoding="utf-8")
    print(json.dumps(sello, indent=1, ensure_ascii=False))
    return destino


abrir = referencial.abrir

if __name__ == "__main__":
    a = sys.argv[1:]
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
