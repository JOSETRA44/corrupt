"""SPEC-0017: fija la muestra de `directa-inusual` v2 y la muestra para revisar (la de la v1, en el commit 2b73edb). No publica nombres.
Uso: python -I -X utf8 scripts/muestra_casos.py sellar|ver"""
import hashlib, json, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from ejecutar_regla import RAIZ, consulta, sql

SELLO = RAIZ / "docs/muestras/casos-spec0017-v2.sello.json"


def huella(ident):
    return hashlib.sha256(b"".join((RAIZ / f"reglas/{ident}.{e}").read_bytes().replace(b"\r\n", b"\n") for e in ("toml", "sql"))).hexdigest()


def directa(vistas):
    filtro = " AND ".join(f"ocid NOT IN ({', '.join(repr(o) for o in v)})" for v in vistas if v)
    return [f["ocid"] for f in sql(f"SELECT ocid FROM ({consulta('directa-inusual')}) WHERE {filtro} ORDER BY md5('spec0017-directa-2' || ocid) LIMIT 50")]


if sys.argv[1] == "sellar":
    vistas = json.loads(Path(sys.argv[2]).read_text(encoding="utf-8"))
    d = directa([vistas])
    SELLO.write_text(json.dumps({
        "spec": "SPEC-0017", "reglas": {i: huella(i) for i in ("directa-inusual",)},
        "directa-inusual": {"semilla": "spec0017-directa-2", "excluidas_por_vistas": len(vistas), "casos": d},
    }, ensure_ascii=False, indent=1) + "\n", encoding="utf-8", newline="\n")
    print(len(d))
else:
    s = json.loads(SELLO.read_text(encoding="utf-8"))
    assert all(huella(i) == v for i, v in s["reglas"].items()), "las reglas cambiaron después del sello"
    limpio = lambda t, n: " ".join(str(t).split())[:n]
    ocids = s["directa-inusual"]["casos"]
    filas = {f["ocid"]: f for f in sql(f"""SELECT p.ocid, p.entidad, p.descripcion, p.monto_pen::BIGINT AS m, a.sujeto, a.detalle,
        (SELECT string_agg(DISTINCT i.descripcion, ' / ') FROM item i WHERE i.ocid = p.ocid) AS items
        FROM proceso p JOIN ({consulta('directa-inusual')}) a USING (ocid) WHERE p.ocid IN ({', '.join(map(repr, ocids))})""")}
    for n, o in enumerate(ocids, 1):
        f = filas[o]
        print(f"D{n} {o[-9:]} S/{f['m']} | {limpio(f['entidad'], 45)} | {limpio(f['descripcion'], 260)} | IT: {limpio(f['items'], 90)} | {limpio(f['sujeto'], 40)}")
