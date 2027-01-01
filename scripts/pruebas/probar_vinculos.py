"""Prueba de `vinculos.py` (SPEC-0005) con datos inventados, sin red: grafo, celdas, sello, apertura y regla de decisión.

Uso: python -I -X utf8 scripts/pruebas/probar_vinculos.py   (necesita el paquete duckdb)
"""
import csv, datetime, hashlib, json, os, sys, tempfile
from pathlib import Path

AQUI = Path(__file__).resolve().parent
t = tempfile.TemporaryDirectory()
os.environ["CORRUP_MEDIR"] = t.name
os.environ["CORRUP_MEMORIA"] = "300MB"
sys.path.insert(0, str(AQUI.parent))
import duckdb  # noqa: E402
import vinculos  # noqa: E402


def comprobar(cond, msg):
    if not cond:
        sys.exit(f"FALLA: {msg}")
    print(f"ok: {msg}")


DATOS = Path(t.name)
(DATOS / "ordenes").mkdir()
# Una entidad cuyo mes cae en la submuestra de la línea base, para que la base tenga algo que encontrar.
entidad = next(f"2{i:010}" for i in range(10 ** 6)
               if hashlib.md5(f"corrup-vinculos-base|2{i:010}|03/2024".encode()).hexdigest()[0] == "0")
TIPO = "Contrataciones hasta 8 UIT (No incluye las derivadas de contrataciones por catálogo electrónico)"
filas, n = [], 0


def orden(ruc, descripcion, monto, dia=10):
    global n
    n += 1
    filas.append(("2024-03", entidad, "ENTIDAD DE PRUEBA", "LIMA", f"O-{n}", descripcion, "BIENES", "Emitida", TIPO, monto,
                  "Nuevos Soles", ruc, f"PROVEEDOR {ruc}", datetime.date(2024, 3, dia)))


# Tope de 2024: 8 × 5 150 = 41 200.
orden("20000000001", "ADQUISICION DE CEMENTO PORTLAND TIPO I", 15000)   # vinculadas A y B: celda nueva
orden("20000000001", "ADQUISICION DE CEMENTO PORTLAND TIPO I", 14000)
orden("20000000002", "ADQUISICION DE CEMENTO PORTLAND", 15000)
for _ in range(3):                                                        # A sola ya alerta en la v2: no es nueva
    orden("20000000001", "ADQUISICION DE PINTURA LATEX", 15000)
orden("20000000002", "ADQUISICION DE PINTURA LATEX", 9000)
orden("20000000003", "ADQUISICION DE FIERRO CORRUGADO", 15000)          # sin vínculo: línea base
orden("20000000003", "ADQUISICION DE FIERRO CORRUGADO", 15000)
orden("20000000004", "ADQUISICION DE FIERRO CORRUGADO", 15000)
orden("20000000006", "ADQUISICION DE LADRILLO KING", 15000)             # vínculo posterior al mes: ni una ni otra
orden("20000000006", "ADQUISICION DE LADRILLO KING", 15000)
orden("20000000007", "ADQUISICION DE LADRILLO KING", 15000)
orden("10123456781", "ADQUISICION DE ARENA GRUESA", 15000)              # persona natural dueña de E
orden("20000000005", "ADQUISICION DE ARENA GRUESA", 15000)
orden("20000000005", "ADQUISICION DE ARENA GRUESA", 15000)
c = duckdb.connect()
c.execute(vinculos.medir.ESQUEMA)
c.executemany("INSERT INTO orden VALUES (" + ", ".join("?" * 14) + ")", filas)
c.execute(f"COPY orden TO '{DATOS / 'ordenes' / '2024-03.parquet'}'")
pid = lambda tipo, doc: hashlib.md5(f"corrup|{tipo}|{doc}".encode()).hexdigest()[:16]
socios = [("20000000001", pid(vinculos.DNI, "11111111"), "SOCIO_ACCIONISTA_TITULAR", datetime.date(2020, 1, 1)),
          ("20000000002", pid(vinculos.DNI, "11111111"), "REPRESENTANTE_LEGAL", datetime.date(2021, 1, 1)),
          ("20000000005", pid(vinculos.DNI, "12345678"), "SOCIO_ACCIONISTA_TITULAR", datetime.date(2019, 1, 1)),
          ("20000000006", pid(vinculos.DNI, "22222222"), "SOCIO_ACCIONISTA_TITULAR", datetime.date(2020, 1, 1)),
          ("20000000007", pid(vinculos.DNI, "22222222"), "REPRESENTANTE_LEGAL", datetime.date(2024, 6, 1))]
c.execute("CREATE TABLE s (ruc VARCHAR, persona_id VARCHAR, rol VARCHAR, desde DATE)")
c.executemany("INSERT INTO s VALUES (?, ?, ?, ?)", socios)
c.execute(f"COPY s TO '{vinculos.SOCIOS}'")
c.close()

vinculos.grupos()
vinculos.celdas()
db = duckdb.connect(str(DATOS / "medir.duckdb"), read_only=True)
nuevas = {(r, tuple(rucs)) for r, rucs in db.execute("SELECT rama, rucs FROM celda_nueva").fetchall()}
db.close()
comprobar(("vinculada", ("20000000001", "20000000002")) in nuevas, "ve la compra repartida entre dos empresas con la misma persona")
comprobar(("vinculada", ("10123456781", "20000000005")) in nuevas, "une a la persona natural con su empresa por el DNI")
comprobar(("base", ("20000000003", "20000000004")) in nuevas, "la línea base toma proveedores sin persona en común")
comprobar(not any("20000000006" in rucs for _, rucs in nuevas), "un vínculo que consta después del mes no cuenta, ni como base")
comprobar(len(nuevas) == 3, "lo que la v2 ya ve (pintura) no es nuevo")

vinculos.sellar("prueba-1", 5)
carpeta = DATOS / "muestras" / "vinculos-prueba-1"
hoja = (carpeta / "hoja.md").read_text(encoding="utf-8")
comprobar("PROVEEDOR 2" not in hoja and "Proveedor A" in hoja, "la hoja no muestra nombres de proveedores")
comprobar("vinculada" not in hoja and "rama" not in hoja, "la hoja no dice de qué rama es cada celda")
llave = json.loads((carpeta / "llave.json").read_text(encoding="utf-8"))["casos"]
with open(carpeta / "revision.csv", "w", encoding="utf-8", newline="") as f:
    w = csv.writer(f)
    w.writerow(["caso", "caja", "nota"])
    w.writerows([k, 4 if d["rama"] == "vinculada" else 2, "prueba"] for k, d in llave.items())
vinculos.abrir(carpeta)
res = json.loads((carpeta / "resultado.json").read_text(encoding="utf-8"))
comprobar(res["ramas"]["vinculada"]["pregunta_en_pie"][:2] == [2, 2] and res["ramas"]["base"]["pregunta_en_pie"][:2] == [0, 1],
          "abre la llave y cuenta por rama")
comprobar(res["veredicto"].startswith("descartada: no aporta volumen"), "con 2 celdas, la regla la descarta por volumen")

# La confirmación: solo celdas de 2 proveedores y nada de lo ya revisado.
vinculos.sellar("prueba-2", 5, empresas="2", excluir=[str(carpeta / "resultado.json")])
sello2 = json.loads((DATOS / "muestras" / "vinculos-prueba-2" / "sello.json").read_text(encoding="utf-8"))
comprobar(sello2["excluidas_por_revisadas"] == 3 and sello2["casos"] == 0, "no vuelve a sacar celdas ya revisadas")
vinculos.sellar("prueba-3", 5, empresas="2")
llave3 = json.loads((DATOS / "muestras" / "vinculos-prueba-3" / "llave.json").read_text(encoding="utf-8"))["casos"]
comprobar(len(llave3) == 3 and all(d["empresas"] == 2 for d in llave3.values()), "con --empresas=2, las dos ramas solo traen celdas de 2")

# La regla de decisión, tal como la fija la spec.
comprobar(vinculos.decidir(307, 24, 30, 10, 30)[0] == "candidata experimental", "24/30 frente a 10/30 pasa")
comprobar(vinculos.decidir(307, 23, 30, 5, 30)[0].startswith("descartada: la pregunta"), "23/30 no llega al 80 %")
comprobar(vinculos.decidir(307, 25, 30, 21, 30)[0].startswith("descartada como análisis"), "25/30 frente a 21/30 no supera a la base")
comprobar(vinculos.decidir(99, 30, 30, 0, 30)[0].startswith("descartada: no aporta"), "menos de 100 celdas no basta")
comprobar(abs(vinculos.fisher_una_cola(3, 3, 0, 3) - 1 / 20) < 1e-12, "Fisher: 3 de 3 frente a 0 de 3 da 1/C(6,3)")
t.cleanup()
print("todo bien")
