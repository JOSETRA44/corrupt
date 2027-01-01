"""Prueba de `familia.py` (SPEC-0022), sin red.

Uso: python -I -X utf8 scripts/pruebas/probar_familia.py   (necesita el paquete duckdb)
"""
import datetime, hashlib, json, os, sys, tempfile
from pathlib import Path

AQUI = Path(__file__).resolve().parent
t = tempfile.TemporaryDirectory()
os.environ["CORRUP_MEDIR"] = t.name
os.environ["CORRUP_MEMORIA"] = "300MB"
sys.path.insert(0, str(AQUI.parent))
import duckdb  # noqa: E402
import familia  # noqa: E402


def comprobar(cond, msg):
    if not cond:
        sys.exit(f"FALLA: {msg}")
    print(f"ok: {msg}")


DATOS = Path(t.name)
(DATOS / "ordenes").mkdir()
TIPO = "Contrataciones hasta 8 UIT (No incluye las derivadas de contrataciones por catálogo electrónico)"
filas, n = [], 0


def orden(entidad, ruc, descripcion, fecha, monto=15000):
    global n
    n += 1
    filas.append((fecha[:7], entidad, f"ENTIDAD {entidad}", "LIMA", f"O-{n}", descripcion, "BIENES", "Emitida", TIPO, monto,
                  "Nuevos Soles", ruc, f"PROVEEDOR {ruc}", datetime.date.fromisoformat(fecha)))


def clave(entidad, ruc, mes):
    return hashlib.md5(f"{entidad}|{ruc}|BIENES|{mes}".encode()).hexdigest()[:10]


# Tope de 2025: 42 800. Tres celdas candidatas (3 órdenes que superan el tope) sin alerta de `fraccionamiento`,
# porque sus órdenes son de temas distintos.
# 1. La madera de mayo sigue en junio: la cubre `fraccionamiento-corte-de-mes`, con dos de sus órdenes.
orden("20100000001", "20000000001", "ADQUISICION DE MADERA TORNILLO", "2025-05-26")
orden("20100000001", "20000000001", "ADQUISICION DE CLAVOS DE ACERO", "2025-05-28")
orden("20100000001", "20000000001", "ADQUISICION DE MADERA TORNILLO", "2025-05-29")
orden("20100000001", "20000000001", "ADQUISICION DE MADERA TORNILLO", "2025-06-04")
# 2. Tres bienes distintos, nada más: ninguna regla la cubre.
for d, f in (("ADQUISICION DE CEMENTO PORTLAND", "2025-03-05"), ("ADQUISICION DE PINTURA LATEX", "2025-03-12"),
             ("ADQUISICION DE ARENA GRUESA", "2025-03-19")):
    orden("20100000002", "20000000002", d, f)
# 3. El tóner de abril lo reparten dos proveedores: la cubre `fraccionamiento-repartido`, con dos de sus órdenes.
orden("20100000003", "20000000003", "ADQUISICION DE TONER PARA IMPRESORA", "2025-04-03")
orden("20100000003", "20000000003", "ADQUISICION DE TONER PARA IMPRESORA", "2025-04-10")
orden("20100000003", "20000000003", "ADQUISICION DE PAPEL BOND", "2025-04-11")
orden("20100000003", "20000000004", "ADQUISICION DE TONER PARA IMPRESORA", "2025-04-17")
c = duckdb.connect()
c.execute(familia.medir.ESQUEMA)
c.executemany("INSERT INTO orden VALUES (" + ", ".join("?" * 14) + ")", filas)
for mes in sorted({f[0] for f in filas}):
    c.execute(f"COPY (SELECT * FROM orden WHERE mes = '{mes}') TO '{(DATOS / 'ordenes' / f'{mes}.parquet').as_posix()}'")
c.close()

resultado = DATOS / "resultado.json"
resultado.write_text(json.dumps({"casos": [
    {"caso": "K001", "clave": clave("20100000001", "20000000001", "2025-05"), "tipo": "control", "caja": 4},
    {"caso": "K002", "clave": clave("20100000002", "20000000002", "2025-03"), "tipo": "control", "caja": 4},
    {"caso": "K003", "clave": clave("20100000003", "20000000003", "2025-04"), "tipo": "control", "caja": 2},
    {"caso": "K004", "clave": "0000000000", "tipo": "señuelo", "caja": 4}]}), encoding="utf-8")
r = familia.cubrir(resultado)
casos = {f["caso"]: f["cubierta_por"] for f in r["casos"]}
comprobar(set(casos) == {"K001", "K002", "K003"}, "solo cuenta los controles, no los señuelos")
comprobar(casos["K001"] == {"fraccionamiento-corte-de-mes": 2}, "la madera de mayo la cubre el corte de mes, con dos órdenes")
comprobar(casos["K002"] == {}, "tres bienes distintos: ninguna regla la cubre")
comprobar(casos["K003"] == {"fraccionamiento-repartido": 2}, "el tóner repartido lo cubre fraccionamiento-repartido, con dos órdenes")
comprobar(r["con_pregunta"]["n"] == 2 and r["con_pregunta"]["cubiertas"] == 1 and r["sin_pregunta"] == {"n": 1, "cubiertas": 1},
          "cuenta por separado las celdas con pregunta y las que no")
comprobar(r["sensibilidad_familia"][0] == round((familia.VISTAS + familia.ESCAPES * 0.5) / (familia.VISTAS + familia.ESCAPES), 3),
          "la sensibilidad de la familia sale de la fórmula de la fase 2")
comprobar(r["por_alerta_ya_revisada"] == 0, "sin muestras anteriores, ninguna alerta ya revisada")
comprobar("PROVEEDOR" not in json.dumps(r) and "ENTIDAD" not in json.dumps(r), "la salida no lleva nombres")
t.cleanup()
print("todo bien")
