"""Prueba de `repartida_corte.py` y de la candidata `fraccionamiento-repartido-corte-de-mes` (SPEC-0017), sin red.

Uso: python -I -X utf8 scripts/pruebas/probar_repartida_corte.py   (necesita el paquete duckdb)
"""
import csv, datetime, hashlib, json, os, sys, tempfile
from pathlib import Path

AQUI = Path(__file__).resolve().parent
t = tempfile.TemporaryDirectory()
os.environ["CORRUP_MEDIR"] = t.name
os.environ["CORRUP_MEMORIA"] = "300MB"
sys.path.insert(0, str(AQUI.parent))
import duckdb  # noqa: E402
import repartida_corte as rc  # noqa: E402


def comprobar(cond, msg):
    if not cond:
        sys.exit(f"FALLA: {msg}")
    print(f"ok: {msg}")


DATOS = Path(t.name)
(DATOS / "ordenes").mkdir()
TIPO = "Contrataciones hasta 8 UIT (No incluye las derivadas de contrataciones por catálogo electrónico)"
filas, n = [], 0


def en_ajuste(tema, *meses):
    return next(f"2{i:010}" for i in range(10 ** 6) if all(
        hashlib.md5(f"corrup-vinculos|2{i:010}|BIENES|{tema}|{m}".encode()).hexdigest()[0] < "8" for m in meses))


def orden(entidad, ruc, descripcion, monto, fecha):
    global n
    n += 1
    filas.append((fecha[:7], entidad, f"ENTIDAD {entidad}", "LIMA", f"O-{n}", descripcion, "BIENES", "Emitida", TIPO, monto,
                  "Nuevos Soles", ruc, f"PROVEEDOR {ruc}", datetime.date.fromisoformat(fecha)))


e1 = en_ajuste("CEMENTO PORTLAND", "03/2024", "04/2024")
# Tope de 2024: 41 200. Dos proveedores, dos órdenes a fin de marzo y una a comienzos de abril: alerta.
orden(e1, "20000000001", "ADQUISICION DE CEMENTO PORTLAND", 15000, "2024-03-25")
orden(e1, "20000000002", "ADQUISICION DE CEMENTO PORTLAND", 15000, "2024-03-28")
orden(e1, "20000000001", "ADQUISICION DE CEMENTO PORTLAND", 15000, "2024-04-05")
# Lo mismo dentro de marzo: lo ve `fraccionamiento-repartido`; aquí no.
for r, d in (("20000000003", "2024-03-03"), ("20000000004", "2024-03-10"), ("20000000003", "2024-03-17")):
    orden(e1, r, "ADQUISICION DE PINTURA LATEX", 15000, d)
orden(e1, "20000000004", "ADQUISICION DE PINTURA LATEX", 15000, "2024-04-02")
# Un solo proveedor: es de `fraccionamiento-corte-de-mes`; aquí no.
for d in ("2024-03-25", "2024-03-28", "2024-04-05"):
    orden(e1, "20000000005", "ADQUISICION DE FIERRO CORRUGADO", 15000, d)
# Diciembre y enero: años distintos.
for r, d in (("20000000006", "2024-12-20"), ("20000000007", "2024-12-28"), ("20000000006", "2025-01-05")):
    orden(e1, r, "ADQUISICION DE ARENA GRUESA", 15000, d)
# Un tema sin objeto (filtros de `fraccionamiento-repartido`): fuera.
for r, d in (("20000000008", "2024-03-25"), ("20000000009", "2024-03-28"), ("20000000008", "2024-04-05")):
    orden(e1, r, "ADQUISICION DE INSUMOS", 15000, d)
c = duckdb.connect()
c.execute(rc.medir.ESQUEMA)
c.executemany("INSERT INTO orden VALUES (" + ", ".join("?" * 14) + ")", filas)
for mes in sorted({f[0] for f in filas}):
    c.execute(f"COPY (SELECT * FROM orden WHERE mes = '{mes}') TO '{(DATOS / 'ordenes' / f'{mes}.parquet').as_posix()}'")
c.close()

r = rc.alertas()
comprobar(r["alertas"] == 1 and r["celdas"] == 1 and r["mitad_de_ajuste"] == 1,
          "una alerta: el cemento de dos proveedores entre marzo y abril; ni lo del mes, ni un proveedor solo, ni diciembre-enero, ni sin objeto")
db = duckdb.connect(str(DATOS / "medir.duckdb"), read_only=True)
sujeto, detalle = db.execute("SELECT sujeto_id, detalle FROM alerta_fraccionamiento_repartido_corte_de_mes_v1").fetchone()
db.close()
comprobar(sujeto == "PE-RUC-20000000001+PE-RUC-20000000002" and detalle.startswith("3 órdenes de 2 proveedores sobre «cemento portland» del 25/03 al 05/04/2024 suman S/ 45000.00"),
          "el sujeto son los dos proveedores y el detalle da la ventana y la suma exactas")
rc.sellar("prueba-1", 5)
carpeta = DATOS / "muestras" / "fraccionamiento-repartido-corte-de-mes-prueba-1"
hoja = (carpeta / "hoja.md").read_text(encoding="utf-8")
comprobar("PROVEEDOR 2" not in hoja and "Proveedor A" in hoja and "Proveedor B" in hoja and "CEMENTO PORTLAND" in hoja and "PINTURA" not in hoja,
          "la hoja muestra los proveedores como letras y solo las órdenes de la ventana")
llave = json.loads((carpeta / "llave.json").read_text(encoding="utf-8"))["casos"]
with open(carpeta / "revision.csv", "w", encoding="utf-8", newline="") as f:
    w = csv.writer(f)
    w.writerow(["caso", "caja", "nota"])
    w.writerows([k, 4, "prueba"] for k in llave)
rc.abrir(carpeta)
res = json.loads((carpeta / "resultado.json").read_text(encoding="utf-8"))
comprobar(res["veredicto"] == "no nace: no aporta volumen" and res["pregunta_en_pie"][:2] == [1, 1], "con 1 alerta no nace por volumen")
t.cleanup()
print("todo bien")
