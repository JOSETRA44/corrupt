"""Ejecuta una regla de reglas/ sobre la base local sin recompilar ni escribir. Uso: python -I -X utf8 scripts/ejecutar_regla.py <id> [n]"""
import json, subprocess, sys, tomllib
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
EXE = RAIZ / "target/release/corrup.exe"


def consulta(ident):
    sql = (RAIZ / f"reglas/{ident}.sql").read_text(encoding="utf-8")
    for k, v in tomllib.loads((RAIZ / f"reglas/{ident}.toml").read_text(encoding="utf-8")).get("parametros", {}).items():
        sql = sql.replace("{{%s}}" % k, "'" + v.replace("'", "''") + "'" if isinstance(v, str) else str(v))
    return sql


def sql(q, tope="100000"):
    r = subprocess.run([EXE, "sql", q, "--max", tope, "-q", "-f", "json"], capture_output=True, timeout=300)
    d = json.loads(r.stdout.decode("utf-8"))
    if not d["ok"]:
        sys.exit(f"ERROR: {d['error']['message']}")
    return d["rows"]


if __name__ == "__main__":
    q, n = consulta(sys.argv[1]), int(sys.argv[2]) if len(sys.argv) > 2 else 8
    print(sql(f"SELECT count(*) AS alertas, count(DISTINCT entidad_id) AS entidades, sum(monto)::BIGINT AS soles FROM ({q})")[0])
    for f in sql(f"SELECT * FROM ({q}) ORDER BY md5(concat('m1', ocid, detalle)) LIMIT {n}"):
        print("==", f["ocid"], "|", f["entidad"], "|", f["detalle"])
