"""SPEC-0036: mide `consorcio-y-oferta-propia` con los archivos de CONOSCE, sin el OECE ni el binario.

Uso (con `python -I -X utf8`, `CORRUP_MEDIR` apuntando a los datos; antes, `referencial.py cargar <carpeta>` y la tabla
de consorcios en `$CORRUP_MEDIR/referencial/consorcio.parquet`, con `PE-RUC-` como en `corrup`):

  consorcio_doble.py alertas                  cuenta las alertas de la candidata
  consorcio_doble.py sellar <semilla> <n>     n alertas al azar en una hoja ciega
  consorcio_doble.py abrir <carpeta>          junta la revisión con la llave y aplica la regla de SPEC-0036

La hoja lleva el nombre de la entidad y la descripción del ítem, y no sale del equipo: se publican el sello y el resultado.
"""
import csv, datetime, hashlib, json, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import medir  # noqa: E402
import referencial  # noqa: E402

DATOS = medir.DATOS
IDENT = "consorcio-y-oferta-propia"
CANDIDATA = medir.RAIZ / "docs" / "candidatas" / IDENT
CAJAS = referencial.CAJAS


def conectar():
    c = referencial.conectar()
    ruta = DATOS / "referencial" / "consorcio.parquet"
    c.execute(f"CREATE OR REPLACE VIEW consorcio AS SELECT * FROM read_parquet('{ruta.as_posix()}')")
    return c


def tabla_alertas(c):
    ficha, sql = medir.leer_regla(IDENT, CANDIDATA)
    c.execute(f"CREATE OR REPLACE TEMP TABLE alerta AS SELECT *, left(md5(ocid || '|' || detalle || '|' || sujeto_id), 10) AS clave FROM ({sql})")
    return ficha


def alertas():
    c = conectar()
    ficha = tabla_alertas(c)
    total, convocatorias, entidades = c.execute("SELECT count(*), count(DISTINCT ocid), count(DISTINCT entidad_id) FROM alerta").fetchone()
    r = {"version": ficha["version"], "alertas": total, "convocatorias": convocatorias, "entidades": entidades}
    print(json.dumps(r, ensure_ascii=False))
    return r


def sellar(semilla, n):
    destino = DATOS / "muestras" / f"{IDENT}-{semilla}"
    if destino.exists():
        sys.exit(f"{destino} ya existe: una muestra sellada no se rehace.")
    c = conectar()
    ficha = tabla_alertas(c)
    total, = c.execute("SELECT count(*) FROM alerta").fetchone()
    elegidas = c.execute("SELECT clave, ocid, entidad, sujeto_id, detalle FROM alerta ORDER BY md5(? || '|' || clave) LIMIT ?", [semilla, n]).fetchall()
    orden = sorted(elegidas, key=lambda f: hashlib.md5(f"{semilla}|hoja|{f[0]}".encode()).hexdigest())
    hoja = [f"# Hoja ciega: SPEC-0036, semilla «{semilla}»", "",
            "Cada caso es un ítem que ganó un consorcio (C), en el que una de sus integrantes (M) figura además como postora.",
            "Anota en `revision.csv` (caso,caja,nota) una caja por caso:", ""]
    hoja += [f"{k}. **{v}**" for k, v in CAJAS.items()]
    hoja += ["", "Criterio en docs/specs/SPEC-0036-consorcio-y-oferta-propia.md. Sin nombres en la nota.", ""]
    llave = {}
    for i, (clave, ocid, entidad, integrante, detalle) in enumerate(orden):
        caso = f"K{i + 1:03}"
        item = detalle.split("ítem ", 1)[1].split(" ", 1)[0]
        b = c.execute("""SELECT any_value(tipo), any_value(objeto), any_value(descripcion_item), any_value(proveedor_id), min(fecha), sum(adjudicado), sum(referencial)
                         FROM buena_pro WHERE convocatoria = ? AND item = ?""", [ocid, item]).fetchone()
        tipo, objeto, desc, ganador, fecha, adjudicado, ref = b
        integrantes = [r[0] for r in c.execute("SELECT DISTINCT integrante_id FROM consorcio WHERE consorcio_id = ? ORDER BY 1", [ganador]).fetchall()]
        postores = [r[0] for r in c.execute("SELECT DISTINCT proveedor_id FROM oferta WHERE convocatoria = ? AND item = ? ORDER BY 1", [ocid, item]).fetchall()]
        otros = [p for p in postores if p not in (ganador, integrante)]
        letra = {ganador: "C", integrante: "M", **{p: f"P{j + 1}" for j, p in enumerate(otros)}}
        socios = [("M" if x == integrante else "otra integrante" + (" (también postora)" if x in postores else "")) for x in integrantes]
        hoja += ["---", f"## {caso}", f"Entidad: {entidad} · convocatoria {ocid}, ítem {item} · {tipo} · {objeto} · buena pro {fecha}",
                 f"- Qué se contrató: {' '.join((desc or '').split())[:300]}",
                 f"- Adjudicado S/ {adjudicado or 0:,.2f}; valor referencial S/ {ref or 0:,.2f}.",
                 f"- Ganó el consorcio C, integrado por: {', '.join(socios)}.",
                 f"- Postores del ítem según CONOSCE: {', '.join(letra[p] for p in postores)}. "
                 f"¿Figura el propio consorcio C como postor? {'sí' if ganador in postores else 'no'}.", ""]
        llave[caso] = {"clave": clave, "ocid": ocid, "item": item}
    destino.mkdir(parents=True)
    (destino / "hoja.md").write_text("\n".join(hoja), encoding="utf-8")
    (destino / "llave.json").write_text(json.dumps({"casos": llave}, indent=1), encoding="utf-8")
    with open(destino / "revision.csv", "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        w.writerow(["caso", "caja", "nota"])
        w.writerows([k, "", ""] for k in llave)
    huellas = DATOS / "referencial" / "huellas.json"
    sello = {"spec": "SPEC-0036", "regla": IDENT, "version": ficha["version"], "semilla": semilla, "n": n, "casos": len(llave),
             "alertas_totales": total, "regla_sha256": medir.huella_regla(IDENT, CANDIDATA),
             "consorcio_doble_py_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
             "archivos_sha256": json.loads(huellas.read_text(encoding="utf-8")) if huellas.exists() else {},
             "consorcio_parquet_sha256": hashlib.sha256((DATOS / "referencial" / "consorcio.parquet").read_bytes()).hexdigest(),
             "sha256_hoja": hashlib.sha256((destino / "hoja.md").read_bytes()).hexdigest(),
             "sha256_llave": hashlib.sha256((destino / "llave.json").read_bytes()).hexdigest(),
             "sellado": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")}
    (destino / "sello.json").write_text(json.dumps(sello, indent=1, ensure_ascii=False), encoding="utf-8")
    print(json.dumps(sello, indent=1, ensure_ascii=False))
    return destino


abrir = referencial.abrir

if __name__ == "__main__":
    a = sys.argv[1:]
    if a == ["alertas"]:
        alertas()
    elif a[:1] == ["sellar"] and len(a) == 3:
        sellar(a[1], int(a[2]))
    elif a[:1] == ["abrir"] and len(a) == 2:
        abrir(a[1])
    else:
        sys.exit(__doc__)
