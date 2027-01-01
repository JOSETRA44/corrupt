"""SPEC-0018: ¿ven las reglas los casos ya documentados? Solo lee la base local; tarda medio minuto.
Uso: python -I -X utf8 scripts/casos.py [carpeta de docs/candidatas/ …]   (añade candidatas a las reglas vigentes)"""
import json, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from ejecutar_regla import RAIZ, consulta, sql

casos = json.loads((RAIZ / "casos/casos.json").read_text(encoding="utf-8"))
buscables = [c for c in casos if c.get("donde")]
reglas = sorted(p.stem for p in (RAIZ / "reglas").glob("*.toml"))
vistos, sin_correr = {c["id"]: {} for c in casos}, {}
for regla in reglas + sys.argv[1:]:
    columnas = ", ".join(f"count(*) FILTER ({c['donde']}) AS c{i}" for i, c in enumerate(buscables))
    try:
        fila = sql(f"SELECT {columnas} FROM ({consulta(regla)})")[0]
    except RuntimeError as e:
        sin_correr[regla] = str(e).splitlines()[0][:110]
        continue
    for i, c in enumerate(buscables):
        if fila[f"c{i}"]:
            vistos[c["id"]][regla] = fila[f"c{i}"]
for c in casos:
    v = vistos[c["id"]]
    estado = "DETECTADO" if v else {"no": "no visible", "si": "SE ESCAPA", "parcial": "SE ESCAPA (en parte)"}[c["visible"]]
    print(f"{estado:<21} {c['uso']:<7} {c['id']:<29} {', '.join(f'{k} ({n})' for k, n in v.items())}")
# Una regla no acierta a ciegas el caso que la inspiró.
ciegos = [c for c in casos if c["uso"] == "ciego"]
visibles = [c for c in ciegos if c["visible"] != "no"]
print(f"\nCasos ciegos: {len(ciegos)}; visibles en los datos: {len(visibles)}; detectados a ciegas: {sum(bool(set(vistos[c['id']]) - set(c.get('inspiro', []))) for c in visibles)}")
for r, e in sin_correr.items():
    print(f"SIN CORRER {r}: {e}")
