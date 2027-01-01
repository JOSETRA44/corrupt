"""Prueba de `repetir.py` (SPEC-0007) con muestras inventadas, sin red.

Uso: python -I -X utf8 scripts/pruebas/probar_repetir.py   (necesita el paquete duckdb, que importa medir.py)
"""
import csv, json, os, sys, tempfile
from pathlib import Path

AQUI = Path(__file__).resolve().parent
t = tempfile.TemporaryDirectory()
os.environ["CORRUP_MEDIR"] = t.name
sys.path.insert(0, str(AQUI.parent))
import repetir  # noqa: E402


def comprobar(cond, msg):
    if not cond:
        sys.exit(f"FALLA: {msg}")
    print(f"ok: {msg}")


DATOS, PUB = Path(t.name), Path(t.name) / "publicadas"
PUB.mkdir()
repetir.PUBLICADAS = PUB
# Dos muestras inventadas con el formato de las reales: 25 casos cada una, la mitad «pregunta en pie».
for regla, muestra, _, letra, _ in repetir.REGLAS:
    pref = "C" if letra == "A" else "R"
    casos = [{"caso": f"{pref}{i:03}", "clave": f"k{letra}{i}", "caja": 4 if i % 2 else 2, "nota": "SECRETO-DEL-AGENTE",
              **({"versiones": ["v2"]} if letra == "A" else {"rama": "candidata"})} for i in range(1, 26)]
    casos.append({"caso": f"{pref}099", "clave": "fuera", "caja": 4, "nota": "", "versiones": ["v1"], "rama": "control"})
    (PUB / f"{muestra}.resultado.json").write_text(json.dumps({"casos": casos}), encoding="utf-8")
    (PUB / f"{muestra}.sello.json").write_text("{}", encoding="utf-8")
    (DATOS / "muestras" / muestra).mkdir(parents=True)
    hoja = ["# Hoja", ""] + [x for c in casos for x in ("---", f"## {c['caso']}", f"Entidad: E · texto del caso {c['clave']}", "")]
    (DATOS / "muestras" / muestra / "hoja.md").write_text("\n".join(hoja), encoding="utf-8")

repetir.preparar("prueba-1", 20)
repetir.preparar("prueba-c", 20, ("C",))
llave_c = json.loads((DATOS / "muestras" / "repeticion-prueba-c" / "llave.json").read_text(encoding="utf-8"))["casos"]
comprobar(len(llave_c) == 20 and all(k.startswith("C") for k in llave_c), "--partes=C prepara solo la parte C")
repetir.preparar("prueba-d", 20, ("D",))
llave_d = json.loads((DATOS / "muestras" / "repeticion-prueba-d" / "llave.json").read_text(encoding="utf-8"))["casos"]
comprobar(len(llave_d) == 20 and all(k.startswith("D") and v["regla"] == "fraccionamiento-corte-de-mes" for k, v in llave_d.items()),
          "--partes=D prepara solo la parte D (fraccionamiento-corte-de-mes, SPEC-0014)")
repetir.preparar("prueba-e", 20, ("E",))
llave_e = json.loads((DATOS / "muestras" / "repeticion-prueba-e" / "llave.json").read_text(encoding="utf-8"))["casos"]
comprobar(len(llave_e) == 20 and all(k.startswith("E") and v["regla"] == "fraccionamiento-repartido-corte-de-mes" for k, v in llave_e.items()),
          "--partes=E prepara solo la parte E (fraccionamiento-repartido-corte-de-mes, SPEC-0017)")
carpeta = DATOS / "muestras" / "repeticion-prueba-1"
hoja = (carpeta / "hoja.md").read_text(encoding="utf-8")
llave = json.loads((carpeta / "llave.json").read_text(encoding="utf-8"))["casos"]
comprobar(len(llave) == 40 and sum(k.startswith("A") for k in llave) == 20, "20 casos por regla")
comprobar("SECRETO-DEL-AGENTE" not in hoja and "caja_agente" not in hoja, "la hoja no muestra lo que decidió el agente")
comprobar("kfuera" not in hoja and all(d["clave"] != "fuera" for d in llave.values()), "solo entran los casos de la versión o rama medida")
comprobar(all(f"texto del caso {d['clave']}" in hoja for d in llave.values()), "cada caso lleva el mismo texto que vio el agente")
comprobar(hoja.index("## A01") < hoja.index("# Parte B"), "las dos reglas van en partes separadas, cada una con su criterio")
try:
    repetir.abrir(carpeta)
    comprobar(False, "no abre una revisión vacía")
except SystemExit:
    comprobar(True, "no abre una revisión vacía")

# La persona coincide en todo salvo en 2 casos de la parte A.
cambiar = [k for k in llave if k.startswith("A")][:2]
with open(carpeta / "revision.csv", "w", encoding="utf-8", newline="") as f:
    w = csv.writer(f)
    w.writerow(["caso", "caja", "nota"])
    for k, d in llave.items():
        caja = d["caja_agente"] if k not in cambiar else (2 if d["caja_agente"] == 4 else 4)
        w.writerow([k, caja, "prueba"])
repetir.abrir(carpeta)
res = json.loads((carpeta / "resultado.json").read_text(encoding="utf-8"))
a, b = res["reglas"]["fraccionamiento"], res["reglas"]["fraccionamiento-repartido"]
comprobar(a["acuerdo"][:2] == [18, 20] and a["veredicto"] == "repetida", "18 de 20 coinciden: se da por repetida")
comprobar(b["acuerdo"][:2] == [20, 20] and b["kappa"] == 1.0, "acuerdo total: kappa 1")
comprobar(len(res["desacuerdos"]) == 2 and all("clave" in d for d in res["desacuerdos"]), "lista los desacuerdos por clave, sin nombres")
comprobar(abs(repetir.kappa([(True, True), (False, False), (True, False), (False, True)])) < 1e-12, "kappa 0 cuando el acuerdo es el del azar")
comprobar(repetir.MINIMO_ACUERDO == 0.85, "el mínimo de acuerdo es el fijado en la spec")
t.cleanup()
print("todo bien")
