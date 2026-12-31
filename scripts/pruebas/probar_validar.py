"""Prueba de punta a punta de `validar.py sellar` y `abrir` con el sustituto del binario. Sin red.

Uso: python -I -X utf8 scripts/pruebas/probar_validar.py   (necesita el paquete duckdb)
"""
import csv, json, os, shutil, subprocess, sys, tempfile
from pathlib import Path

AQUI = Path(__file__).resolve().parent
VALIDAR = AQUI.parent / "validar.py"
EXCLUIR = ["ocds-prueba-3", "ocds-prueba-11"]

try:
    import duckdb  # noqa: F401  (lo usa el sustituto del binario y la comprobación de la mitad)
except ImportError:
    sys.exit("Esta prueba necesita el paquete duckdb: python -m pip install duckdb==2.0.1")


def correr(home, *args):
    env = {**os.environ, "CORRUP_HOME": str(home), "CORRUP_EXE": f'"{sys.executable}" -I "{AQUI / "corrup_falso.py"}"'}
    return subprocess.run([sys.executable, "-I", "-X", "utf8", str(VALIDAR), *args], capture_output=True, text=True,
                          encoding="utf-8", env=env)


def comprobar(cond, msg):
    if not cond:
        sys.exit(f"FALLA: {msg}")
    print(f"ok: {msg}")


with tempfile.TemporaryDirectory() as t:
    a, b = Path(t) / "a", Path(t) / "b"
    for home in (a, b):
        r = correr(home, "sellar", "monto-crece", "prueba-1", "30", "--excluir=" + ",".join(EXCLUIR))
        comprobar(r.returncode == 0, f"sella en {home.name}: {r.stderr.strip()[-200:]}")
    da, db = a / "muestras/monto-crece-prueba-1", b / "muestras/monto-crece-prueba-1"
    sa, sb = (json.loads((d / "sello.json").read_text(encoding="utf-8")) for d in (da, db))
    comprobar(sa["sha256_hoja"] == sb["sha256_hoja"] and sa["sha256_llave"] == sb["sha256_llave"], "la misma semilla da la misma muestra")
    llave = json.loads((da / "llave.json").read_text(encoding="utf-8"))["casos"]
    ocids = [c["ocid"] for c in llave.values()]
    comprobar(len(ocids) == 30 == len(set(ocids)), "30 casos distintos")
    comprobar(not set(ocids) & set(EXCLUIR), "ningún OCID excluido entra")
    prueba = duckdb.sql("SELECT ocid FROM (SELECT unnest(?) AS ocid) WHERE substr(md5('corrup-particion|' || ocid), 1, 1) >= '8'",
                        params=[ocids]).fetchall()
    comprobar(len(prueba) == 30, "todos vienen de la mitad de prueba")
    hoja = (da / "hoja.md").read_text(encoding="utf-8")
    comprobar("no disponible" in hoja and "adicional" in hoja, "la hoja muestra pasajes y declara lo que no pudo leer")
    r = correr(a, "sellar", "monto-crece", "prueba-1", "30")
    comprobar(r.returncode != 0, "no deja rehacer una muestra sellada")
    otra = correr(Path(t) / "c", "sellar", "monto-crece", "prueba-2", "30")
    sc = json.loads((Path(t) / "c/muestras/monto-crece-prueba-2/sello.json").read_text(encoding="utf-8"))
    comprobar(otra.returncode == 0 and sc["sha256_llave"] != sa["sha256_llave"], "otra semilla da otra muestra")
    # Revisión inventada: 24 en pie, 2 inocentes, 2 mal aplicadas, 2 no verificables.
    cajas = [4] * 24 + [3] * 2 + [2] * 2 + [5] * 2
    with open(da / "revision.csv", "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        w.writerow(["caso", "caja", "nota"])
        w.writerows([c, k, "prueba"] for c, k in zip(sorted(llave), cajas))
    r = correr(a, "abrir", str(da))
    res = json.loads((da / "resultado.json").read_text(encoding="utf-8"))
    comprobar(r.returncode == 0 and res["afirmacion_sostenida"][:2] == [26, 28] and res["cota_pesimista"][:2] == [26, 30],
              f"abre y calcula 26/28 sobre lo verificable y 26/30 pesimista: {r.stdout.strip()}")
    lo, hi = res["afirmacion_sostenida"][2:]
    comprobar(0.76 < lo < 0.78 and 0.99 < hi < 1.0, f"intervalo exacto 26/28 ≈ 76,5–99,1 %: {lo}–{hi}")
    (da / "llave.json").write_text((da / "llave.json").read_text(encoding="utf-8").replace("C001", "C999"), encoding="utf-8")
    r = correr(a, "abrir", str(da))
    comprobar(r.returncode != 0 and "no coincide" in (r.stdout + r.stderr), "rechaza una llave alterada")
print("validar.py: sellar y abrir funcionan de punta a punta")
