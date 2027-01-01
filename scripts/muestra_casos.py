"""SPEC-0017: fija las muestras de las dos reglas nuevas y las muestra para revisar. No publica nombres.
Uso: python -I -X utf8 scripts/muestra_casos.py sellar|ver"""
import hashlib, json, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from ejecutar_regla import RAIZ, consulta, sql

SELLO = RAIZ / "docs/muestras/casos-spec0017.sello.json"


def huella(ident):
    return hashlib.sha256(b"".join((RAIZ / f"reglas/{ident}.{e}").read_bytes().replace(b"\r\n", b"\n") for e in ("toml", "sql"))).hexdigest()


def directa(vistas):
    filtro = " AND ".join(f"ocid NOT IN ({', '.join(repr(o) for o in v)})" for v in vistas if v)
    return [f["ocid"] for f in sql(f"SELECT ocid FROM ({consulta('directa-inusual')}) WHERE {filtro} ORDER BY md5('spec0017-directa-1' || ocid) LIMIT 50")]


def habitual():
    return sql(f"SELECT entidad, sujeto, detalle, monto FROM ({consulta('sin-proceso-habitual')}) WHERE monto < 1000000 "
               "ORDER BY md5(concat('spec0017-habitual-1', entidad_id, sujeto_id, detalle))")


if sys.argv[1] == "sellar":
    vistas = json.loads(Path(sys.argv[2]).read_text(encoding="utf-8"))
    d, h = directa([vistas]), habitual()
    SELLO.write_text(json.dumps({
        "spec": "SPEC-0017", "reglas": {i: huella(i) for i in ("directa-inusual", "sin-proceso-habitual")},
        "directa-inusual": {"semilla": "spec0017-directa-1", "excluidas_por_vistas": len(vistas), "casos": d},
        # Estas alertas son de órdenes, sin OCID: se sella la huella de la lista, no los nombres.
        "sin-proceso-habitual": {"semilla": "spec0017-habitual-1", "casos": len(h),
                                 "huella": hashlib.sha256(json.dumps(h, ensure_ascii=False, sort_keys=True).encode()).hexdigest()},
    }, ensure_ascii=False, indent=1) + "\n", encoding="utf-8", newline="\n")
    print(len(d), len(h))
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
    h = habitual()
    assert hashlib.sha256(json.dumps(h, ensure_ascii=False, sort_keys=True).encode()).hexdigest() == s["sin-proceso-habitual"]["huella"]
    for n, f in enumerate(h, 1):
        print(f"H{n} {limpio(f['entidad'], 60)} | {limpio(f['sujeto'], 45)} | {limpio(f['detalle'], 230)}")
