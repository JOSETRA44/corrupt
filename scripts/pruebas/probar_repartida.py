"""Prueba de `repartida.py` y de la candidata `fraccionamiento-repartido` (SPEC-0006) con datos inventados, sin red.

Uso: python -I -X utf8 scripts/pruebas/probar_repartida.py   (necesita el paquete duckdb)
"""
import csv, datetime, hashlib, json, os, sys, tempfile
from pathlib import Path

AQUI = Path(__file__).resolve().parent
t = tempfile.TemporaryDirectory()
os.environ["CORRUP_MEDIR"] = t.name
os.environ["CORRUP_MEMORIA"] = "300MB"
sys.path.insert(0, str(AQUI.parent))
import duckdb  # noqa: E402
import repartida  # noqa: E402


def comprobar(cond, msg):
    if not cond:
        sys.exit(f"FALLA: {msg}")
    print(f"ok: {msg}")


DATOS = Path(t.name)
(DATOS / "ordenes").mkdir()
TIPO = "Contrataciones hasta 8 UIT (No incluye las derivadas de contrataciones por catálogo electrónico)"
filas, n = [], 0
# Entidades cuyo tema y mes caen en la mitad de ajuste, donde se mide.
def en_ajuste(tema):
    return next(f"2{i:010}" for i in range(10 ** 6)
                if hashlib.md5(f"corrup-vinculos|2{i:010}|BIENES|{tema}|03/2024".encode()).hexdigest()[0] < "8")


def orden(entidad, ruc, descripcion, monto, objeto="BIENES"):
    global n
    n += 1
    filas.append(("2024-03", entidad, "ENTIDAD DE PRUEBA", "LIMA", f"O-{n}", descripcion, objeto, "Emitida", TIPO, monto,
                  "Nuevos Soles", ruc, f"PROVEEDOR {ruc}", datetime.date(2024, 3, 10)))


e1, e2 = en_ajuste("CEMENTO PORTLAND"), en_ajuste("INSUMOS")
# Tope de 2024: 8 × 5 150 = 41 200.
orden(e1, "20000000001", "ADQUISICION DE CEMENTO PORTLAND TIPO I", 15000)        # alerta: 2 proveedores, 3 órdenes
orden(e1, "20000000001", "ADQUISICION DE CEMENTO PORTLAND", 15000)
orden(e1, "20000000002", "ADQUISICION DE CEMENTO PORTLAND", 15000)
for _ in range(3):                                                                # la v2 ya la ve: fuera
    orden(e1, "20000000003", "ADQUISICION DE PINTURA LATEX", 15000)
orden(e1, "20000000004", "ADQUISICION DE PINTURA LATEX", 9000)
for r in ("20000000005", "20000000006", "20000000007", "20000000008", "20000000015", "20000000016", "20000000017"):
    orden(e1, r, "ADQUISICION DE FIERRO CORRUGADO", 7000)                        # 7 proveedores: fuera
orden(e2, "20000000009", "ADQUISICION DE INSUMOS", 15000)                         # tema sin objeto: solo en el control
orden(e2, "20000000009", "ADQUISICION DE INSUMOS", 15000)
orden(e2, "20000000010", "ADQUISICION DE INSUMOS", 15000)
orden(e2, "20000000011", "ADQUISICION DE ARENA GRUESA CORRESPONDIENTE AL MES DE ENERO", 15000)  # ya servido: fuera
orden(e2, "20000000011", "ADQUISICION DE ARENA GRUESA CORRESPONDIENTE AL MES DE ENERO", 15000)
orden(e2, "20000000012", "ADQUISICION DE ARENA GRUESA CORRESPONDIENTE AL MES DE ENERO", 15000)
# SPEC-0015: un tema hecho solo de trámite («plan trabajo»); la v5 lo emite y la v6 no.
e4 = en_ajuste("PLAN TRABAJO")
orden(e4, "20000000041", "PLAN DE TRABAJO DE LA GERENCIA", 15000)
orden(e4, "20000000041", "PLAN DE TRABAJO DE LA GERENCIA", 15000)
orden(e4, "20000000042", "PLAN DE TRABAJO DE LA GERENCIA", 15000)
orden(e2, "20000000013", "SERVICIO DE MANTENIMIENTO DE LOCAL", 15000, "SERVICIOS")  # mantenimiento (servicio): fuera
orden(e2, "20000000013", "SERVICIO DE MANTENIMIENTO DE LOCAL", 15000, "SERVICIOS")
orden(e2, "20000000014", "SERVICIO DE MANTENIMIENTO DE LOCAL", 15000, "SERVICIOS")
# SPEC-0009: mantenimiento de vehículos (v3, candidata o vigente). Una orden de impresora del mismo tema no entra.
e3 = next(f"2{i:010}" for i in range(10 ** 6)
          if hashlib.md5(f"corrup-vinculos|2{i:010}|SERVICIOS|MANTENIMIENTO CORRECTIVO|03/2024".encode()).hexdigest()[0] < "8")
orden(e3, "20000000021", "SERVICIO DE MANTENIMIENTO CORRECTIVO DE CAMIONETA PLACA EGA-101", 15000, "SERVICIOS")
orden(e3, "20000000021", "SERVICIO DE MANTENIMIENTO CORRECTIVO DE VOLQUETE", 15000, "SERVICIOS")
orden(e3, "20000000022", "MANTENIMIENTO CORRECTIVO DE CAMION COMPACTADOR", 15000, "SERVICIOS")
orden(e3, "20000000022", "MANTENIMIENTO CORRECTIVO DE IMPRESORA HP", 9000, "SERVICIOS")
orden(e3, "20000000023", "MANTENIMIENTO CORRECTIVO DE ASCENSOR", 30000, "SERVICIOS")
c = duckdb.connect()
c.execute(repartida.medir.ESQUEMA)
c.executemany("INSERT INTO orden VALUES (" + ", ".join("?" * 14) + ")", filas)
c.execute(f"COPY orden TO '{DATOS / 'ordenes' / '2024-03.parquet'}'")
c.close()

r = repartida.alertas()
comprobar(r["alertas"] == 2 and r["ids_distintos"] == 2, "dos alertas: el cemento y el mantenimiento de vehículos, repartidos entre dos proveedores; «plan trabajo» ya no (v6)")
db = duckdb.connect(str(DATOS / "medir.duckdb"), read_only=True)
sujeto, detalle = db.execute(f"SELECT sujeto_id, detalle FROM alerta_fraccionamiento_repartido_v{r['version']} WHERE detalle LIKE '%cemento%'").fetchone()
mant, = db.execute(f"SELECT detalle FROM alerta_fraccionamiento_repartido_v{r['version']} WHERE detalle LIKE '%mantenimiento%'").fetchone()
db.close()
comprobar(sujeto == "PE-RUC-20000000001+PE-RUC-20000000002", "el sujeto son los dos proveedores, ordenados")
comprobar(detalle.startswith("3 órdenes de 2 proveedores sobre «cemento portland» en 03/2024 suman S/ 45000.00"), "el detalle da las cifras exactas")
comprobar(mant.startswith("3 órdenes de 2 proveedores sobre «mantenimiento correctivo» (servicios) en 03/2024 suman S/ 45000.00") and len(mant.split("Órdenes: ")[1].split(", ")) == 3,
          "el mantenimiento suma y lista solo las tres órdenes de vehículos")

repartida.sellar("prueba-1", 5, 5)
carpeta = DATOS / "muestras" / "fraccionamiento-repartido-prueba-1"
hoja = (carpeta / "hoja.md").read_text(encoding="utf-8")
comprobar("PROVEEDOR 2" not in hoja and "Proveedor A" in hoja, "la hoja no muestra nombres de proveedores")
comprobar("candidata" not in hoja and "control" not in hoja, "la hoja no dice de qué rama es cada celda")
llave = json.loads((carpeta / "llave.json").read_text(encoding="utf-8"))["casos"]
comprobar([d["rama"] for d in llave.values()].count("control") == 2 and {d["rama"] for d in llave.values()} == {"candidata", "control"}, "el control es lo que quitan los filtros (insumos y, desde la v6, «plan trabajo»)")
with open(carpeta / "revision.csv", "w", encoding="utf-8", newline="") as f:
    w = csv.writer(f)
    w.writerow(["caso", "caja", "nota"])
    w.writerows([k, 4 if d["rama"] == "candidata" else 2, "prueba"] for k, d in llave.items())
repartida.abrir(carpeta)
res = json.loads((carpeta / "resultado.json").read_text(encoding="utf-8"))
comprobar(res["veredicto"] == "no nace: no aporta volumen", "con 2 alertas, la regla no nace por volumen")

v3 = next(d for d in (AQUI.parent.parent / "docs" / "candidatas" / "fraccionamiento-repartido-v3", repartida.CANDIDATA)
          if (d / "fraccionamiento-repartido.sql").exists() and "AS vehiculo" in (d / "fraccionamiento-repartido.sql").read_text(encoding="utf-8"))
repartida.sellar("prueba-v3", 5, 0, v3, "SERVICIOS", "MANTENIMIENTO")
hoja3 = (DATOS / "muestras" / "fraccionamiento-repartido-prueba-v3" / "hoja.md").read_text(encoding="utf-8")
comprobar("3 órdenes de 2 proveedores" in hoja3 and "CAMIONETA" in hoja3, "la v3 ve el mantenimiento de vehículos repartido")
comprobar("IMPRESORA" not in hoja3 and "ASCENSOR" not in hoja3, "la hoja solo muestra las órdenes que la regla suma (SPEC-0009)")

# La v5, reconstruida: la ficha vigente sin las 15 palabras de trámite que añadió la v6 y la v7 conserva (SPEC-0015).
# Las nueve que sumó la v8 (SPEC-0021) siguen en ella: no cambian lo que esta prueba mira.
V5 = DATOS / "v5"
V5.mkdir()
(V5 / "fraccionamiento-repartido.sql").write_text((repartida.CANDIDATA / "fraccionamiento-repartido.sql").read_text(encoding="utf-8"), encoding="utf-8")
ficha = (repartida.CANDIDATA / "fraccionamiento-repartido.toml").read_text(encoding="utf-8")
nuevas = "|CARQ|SOLICIT[A-Z]*|EXPTE|SINAD|SMCMN|PLAN(ES)?|TRABAJOS?|GERENCIA|SUBGERENCIA|GESTION|EDUCATIVOS?|NIVEL|ACCESORIOS|LLAMKASUN"
comprobar(nuevas in ficha and "version = 8" in ficha, "la ficha vigente es la v8 (SPEC-0015, SPEC-0016 y SPEC-0021)")
(V5 / "fraccionamiento-repartido.toml").write_text(ficha.replace(nuevas, "").replace("version = 8", "version = 5"), encoding="utf-8")
comprobar(repartida.alertas(V5)["alertas"] == 3, "la v5 sí emitía el tema de trámite «plan trabajo»")
repartida.sellar("prueba-v6", 5, 5, repartida.CANDIDATA, control_de=V5)
llave6 = json.loads((DATOS / "muestras" / "fraccionamiento-repartido-prueba-v6" / "llave.json").read_text(encoding="utf-8"))["casos"]
hoja6 = (DATOS / "muestras" / "fraccionamiento-repartido-prueba-v6" / "hoja.md").read_text(encoding="utf-8")
comprobar([d["rama"] for d in llave6.values()].count("control") == 1 and "PLAN DE TRABAJO" in hoja6 and "INSUMOS" not in hoja6,
          "--control-de: el control es lo que la v5 emite y la v6 no (SPEC-0015), no lo que quitan los filtros de SPEC-0006")
comprobar(repartida.decidir(500, 40, 50)[0] == "nace como experimental", "40 de 50 con 500 alertas: nace")
comprobar(repartida.decidir(500, 39, 50)[0].startswith("no nace: la pregunta"), "39 de 50 no llega al 80 %")
comprobar(repartida.decidir(99, 50, 50)[0] == "no nace: no aporta volumen", "menos de 100 alertas no basta")
comprobar(abs(repartida.fisher_una_cola(3, 3, 0, 3) - 1 / 20) < 1e-12, "Fisher: 3 de 3 frente a 0 de 3 da 1/C(6,3)")
t.cleanup()
print("todo bien")
