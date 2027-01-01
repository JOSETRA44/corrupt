"""Prueba de `corte_mes.py` y de la candidata `fraccionamiento-corte-de-mes` (SPEC-0013) con datos inventados, sin red.

Uso: python -I -X utf8 scripts/pruebas/probar_corte_mes.py   (necesita el paquete duckdb)
"""
import csv, datetime, hashlib, json, os, sys, tempfile
from pathlib import Path

AQUI = Path(__file__).resolve().parent
t = tempfile.TemporaryDirectory()
os.environ["CORRUP_MEDIR"] = t.name
os.environ["CORRUP_MEMORIA"] = "300MB"
sys.path.insert(0, str(AQUI.parent))
import duckdb  # noqa: E402
import corte_mes  # noqa: E402


def comprobar(cond, msg):
    if not cond:
        sys.exit(f"FALLA: {msg}")
    print(f"ok: {msg}")


DATOS = Path(t.name)
(DATOS / "ordenes").mkdir()
TIPO = "Contrataciones hasta 8 UIT (No incluye las derivadas de contrataciones por catálogo electrónico)"
filas, n = [], 0


def en_ajuste(ruc_proveedor, *meses):
    """Una entidad cuyas celdas con ese proveedor caen en la mitad de ajuste en todos esos meses."""
    return next(f"2{i:010}" for i in range(10 ** 6) if all(
        hashlib.md5(f"corrup-particion|PE-RUC-2{i:010}|PE-RUC-{ruc_proveedor}|{m}".encode()).hexdigest()[0] < "8" for m in meses))


def orden(entidad, ruc, descripcion, monto, fecha, objeto="BIENES"):
    global n
    n += 1
    d = datetime.date.fromisoformat(fecha)
    filas.append((fecha[:7], entidad, f"ENTIDAD {entidad}", "LIMA", f"O-{n}", descripcion, objeto, "Emitida", TIPO, monto,
                  "Nuevos Soles", ruc, f"PROVEEDOR {ruc}", d))


P = "20000000001"
e1 = en_ajuste(P, "03/2024", "04/2024")
# Tope de 2024: 41 200. Dos órdenes a fin de marzo y una a comienzos de abril: alerta.
orden(e1, P, "ADQUISICION DE CEMENTO PORTLAND TIPO I", 15000, "2024-03-25")
orden(e1, P, "ADQUISICION DE CEMENTO PORTLAND", 15000, "2024-03-28")
orden(e1, P, "ADQUISICION DE CEMENTO PORTLAND", 15000, "2024-04-05")
# Lo mismo en un solo mes: lo ve `fraccionamiento`; aquí no.
for d in ("2024-03-03", "2024-03-10", "2024-03-17"):
    orden(e1, P, "ADQUISICION DE PINTURA LATEX", 15000, d)
orden(e1, P, "ADQUISICION DE PINTURA LATEX", 15000, "2024-04-02")
# Diciembre y enero son años fiscales distintos: no.
orden(e1, P, "ADQUISICION DE FIERRO CORRUGADO", 15000, "2024-12-20")
orden(e1, P, "ADQUISICION DE FIERRO CORRUGADO", 15000, "2024-12-28")
orden(e1, P, "ADQUISICION DE FIERRO CORRUGADO", 15000, "2025-01-05")
# Más de 30 días entre la primera y la última: no.
orden(e1, P, "ADQUISICION DE ARENA GRUESA", 15000, "2024-03-01")
orden(e1, P, "ADQUISICION DE ARENA GRUESA", 15000, "2024-03-05")
orden(e1, P, "ADQUISICION DE ARENA GRUESA", 15000, "2024-04-15")
# Temas distintos no se suman.
orden(e1, P, "ADQUISICION DE LADRILLO KING KONG", 15000, "2024-03-26")
orden(e1, P, "ADQUISICION DE TUBERIA PVC", 15000, "2024-03-27")
orden(e1, P, "ADQUISICION DE CALAMINA GALVANIZADA", 15000, "2024-04-03")
# Dos órdenes el mismo día de inicio no cuentan doble: 2 × 12 000 + 12 000 = 36 000 no llega al tope.
orden(e1, P, "ADQUISICION DE YESO BOLSA", 12000, "2024-03-29")
orden(e1, P, "ADQUISICION DE YESO BOLSA", 12000, "2024-03-29")
orden(e1, P, "ADQUISICION DE YESO BOLSA", 12000, "2024-04-02")
# SPEC-0014: un tema sin objeto y servicios que no son sobre bienes; la v1 los ve, la v2 no.
orden(e1, P, "ADQUISICION DE MEDICAMENTOS PARA FARMACIA", 15000, "2024-03-25")
orden(e1, P, "ADQUISICION DE MEDICAMENTOS PARA FARMACIA", 15000, "2024-03-29")
orden(e1, P, "ADQUISICION DE MEDICAMENTOS PARA FARMACIA", 15000, "2024-04-04")
c = duckdb.connect()
c.execute(corte_mes.medir.ESQUEMA)
c.executemany("INSERT INTO orden VALUES (" + ", ".join("?" * 14) + ")", filas)
for mes in sorted({f[0] for f in filas}):
    c.execute(f"COPY (SELECT * FROM orden WHERE mes = '{mes}') TO '{(DATOS / 'ordenes' / f'{mes}.parquet').as_posix()}'")
c.close()

r = corte_mes.alertas()
comprobar(r["alertas"] == 2 and r["celdas"] == 2 and r["mitad_de_ajuste"] == 2,
          "v1: el cemento y los medicamentos partidos entre marzo y abril; ni lo que ve fraccionamiento, ni diciembre-enero, ni más de 30 días")
db = duckdb.connect(str(DATOS / "medir.duckdb"), read_only=True)
detalle, valor = db.execute("SELECT detalle, valor FROM alerta_fraccionamiento_corte_de_mes_v1 WHERE detalle LIKE '%cemento%'").fetchone()
db.close()
comprobar(detalle.startswith("3 órdenes sobre «cemento portland» del 25/03 al 05/04/2024 suman S/ 45000.00") and valor == 45000,
          "el detalle da la ventana y la suma exactas")

corte_mes.sellar("prueba-1", 5)
carpeta = DATOS / "muestras" / "fraccionamiento-corte-de-mes-prueba-1"
hoja = (carpeta / "hoja.md").read_text(encoding="utf-8")
comprobar("PROVEEDOR 2" not in hoja and "2024-03-25" in hoja and "2024-04-05" in hoja and "PINTURA" not in hoja,
          "la hoja no muestra el proveedor y solo trae las órdenes de la ventana")
sello = json.loads((carpeta / "sello.json").read_text(encoding="utf-8"))
comprobar(sello["alertas_totales"] == 2 and sello["poblacion_mitad_de_ajuste"] == 2 and len(sello["regla_sha256"]) == 64, "el sello anota totales y huellas")
try:
    corte_mes.abrir(carpeta)
    comprobar(False, "no abre una revisión vacía")
except SystemExit:
    comprobar(True, "no abre una revisión vacía")
llave = json.loads((carpeta / "llave.json").read_text(encoding="utf-8"))["casos"]
with open(carpeta / "revision.csv", "w", encoding="utf-8", newline="") as f:
    w = csv.writer(f)
    w.writerow(["caso", "caja", "nota"])
    w.writerows([k, 4, "prueba"] for k in llave)
corte_mes.abrir(carpeta)
res = json.loads((carpeta / "resultado.json").read_text(encoding="utf-8"))
comprobar(res["veredicto"] == "no nace: no aporta volumen" and res["pregunta_en_pie"][:2] == [2, 2], "con 2 alertas no nace por volumen")
excl = DATOS / "llave_vieja.json"
excl.write_text(json.dumps({"casos": {"X": {"clave": next(iter(llave.values()))["clave"]}}}), encoding="utf-8")
corte_mes.sellar("prueba-2", 5, corte_mes.CANDIDATA, [str(excl)])
comprobar(json.loads((DATOS / "muestras" / "fraccionamiento-corte-de-mes-prueba-2" / "sello.json").read_text(encoding="utf-8"))["casos"] == 1,
          "--excluir deja fuera las celdas ya vistas")
V2 = corte_mes.medir.RAIZ / "docs" / "candidatas" / "fraccionamiento-corte-de-mes-v2"
r2 = corte_mes.alertas(V2)
db = duckdb.connect(str(DATOS / "medir.duckdb"), read_only=True)
d2, = db.execute("SELECT detalle FROM alerta_fraccionamiento_corte_de_mes_v2").fetchone()
db.close()
comprobar(r2["version"] == 2 and r2["alertas"] == 1 and "cemento" in d2, "v2 (SPEC-0014): queda el cemento; el tema sin objeto («medicamentos») sale")
t.cleanup()
print("todo bien")
