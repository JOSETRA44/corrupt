"""Ejecuta una regla o una candidata sobre la base local sin recompilar ni escribir nada.
Uso: python -I -X utf8 scripts/ejecutar_regla.py <id de reglas/ | carpeta de docs/candidatas/> [cuántas mostrar]"""
import json, os, subprocess, sys, tomllib
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
EXE = RAIZ / "target/release" / ("corrup.exe" if os.name == "nt" else "corrup")


def ficha(nombre):
    """La ruta del .toml: primero en reglas/ y, si no, la única de docs/candidatas/<nombre>/."""
    ruta = RAIZ / f"reglas/{nombre}.toml"
    return ruta if ruta.exists() else next((RAIZ / "docs/candidatas" / nombre).glob("*.toml"))


def consulta(nombre):
    ruta = ficha(nombre)
    texto = ruta.with_suffix(".sql").read_text(encoding="utf-8")
    for k, v in tomllib.loads(ruta.read_text(encoding="utf-8")).get("parametros", {}).items():
        texto = texto.replace("{{%s}}" % k, "'" + v.replace("'", "''") + "'" if isinstance(v, str) else str(v))
    return texto


def sql(q, tope="100000"):
    r = subprocess.run([EXE, "sql", q, "--max", tope, "-q", "-f", "json"], capture_output=True, timeout=300)
    d = json.loads(r.stdout.decode("utf-8"))
    if not d["ok"]:
        raise RuntimeError(d["error"]["message"])
    return d["rows"]


if __name__ == "__main__":
    q, n = consulta(sys.argv[1]), int(sys.argv[2]) if len(sys.argv) > 2 else 8
    print(sql(f"SELECT count(*) AS alertas, count(DISTINCT entidad_id) AS entidades, sum(monto)::BIGINT AS soles FROM ({q})")[0])
    for f in sql(f"SELECT * FROM ({q}) ORDER BY md5(concat(ocid, detalle)) LIMIT {n}"):
        print("==", f["ocid"], "|", f["entidad"], "|", f["detalle"])
