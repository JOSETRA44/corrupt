"""Prueba de `sin_objeto.py` (SPEC-0021), sin red.

Uso: python -I -X utf8 scripts/pruebas/probar_sin_objeto.py   (necesita el paquete duckdb)

La versión «vigente» de la prueba son las candidatas con una lista `sin_objeto` mínima (solo INSUMOS), para que la
prueba no dependa de qué lista esté en `reglas/`: así ve qué quita la lista unida aunque ya se haya adoptado.
"""
import csv, datetime, hashlib, json, os, re, shutil, sys, tempfile
from pathlib import Path

AQUI = Path(__file__).resolve().parent
t = tempfile.TemporaryDirectory()
os.environ["CORRUP_MEDIR"] = t.name
os.environ["CORRUP_MEMORIA"] = "300MB"
sys.path.insert(0, str(AQUI.parent))
import duckdb  # noqa: E402
import sin_objeto as so  # noqa: E402


def comprobar(cond, msg):
    if not cond:
        sys.exit(f"FALLA: {msg}")
    print(f"ok: {msg}")


DATOS = Path(t.name)
(DATOS / "ordenes").mkdir()
TIPO = "Contrataciones hasta 8 UIT (No incluye las derivadas de contrataciones por catálogo electrónico)"
filas, n, usadas = [], 0, set()


def entidad(ok):
    """Un RUC de entidad nuevo que cae en la mitad de ajuste según `ok(ruc)`."""
    ruc = next(f"2{i:010}" for i in range(10 ** 6) if f"2{i:010}" not in usadas and ok(f"2{i:010}"))
    usadas.add(ruc)
    return ruc


def vinculos(tema, *meses):
    return lambda e: all(hashlib.md5(f"corrup-vinculos|{e}|BIENES|{tema}|{m}".encode()).hexdigest()[0] < "8" for m in meses)


def particion(proveedor, *meses):
    return lambda e: all(hashlib.md5(f"corrup-particion|PE-RUC-{e}|PE-RUC-{proveedor}|{m}".encode()).hexdigest()[0] < "8"
                         for m in meses)


def orden(ent, ruc, descripcion, monto, fecha):
    global n
    n += 1
    filas.append((fecha[:7], ent, f"ENTIDAD {ent}", "LIMA", f"O-{n}", descripcion, "BIENES", "Emitida", TIPO, monto,
                  "Nuevos Soles", ruc, f"PROVEEDOR {ruc}", datetime.date.fromisoformat(fecha)))


# Tope de 2024: 41 200. `fraccionamiento-repartido`: dos proveedores en marzo; quita «consumibles», deja la pintura.
for tema, desc in (("CONSUMIBLES", "ADQUISICION DE CONSUMIBLES"), ("PINTURA LATEX", "ADQUISICION DE PINTURA LATEX")):
    e = entidad(vinculos(tema, "03/2024"))
    for r, d in (("20000000001", "2024-03-03"), ("20000000002", "2024-03-10"), ("20000000001", "2024-03-17")):
        orden(e, r, desc, 15000, d)
# `fraccionamiento-corte-de-mes`: un proveedor entre marzo y abril; quita «accesorios», deja el fierro.
for desc in ("ADQUISICION DE ACCESORIOS", "ADQUISICION DE FIERRO CORRUGADO"):
    e = entidad(particion("20000000003", "03/2024", "04/2024"))
    for d in ("2024-03-25", "2024-03-28", "2024-04-05"):
        orden(e, "20000000003", desc, 15000, d)
# `fraccionamiento-repartido-corte-de-mes`: dos proveedores entre marzo y abril; quita «suministros», deja el cemento.
for tema, desc in (("SUMINISTROS", "ADQUISICION DE SUMINISTROS"), ("CEMENTO PORTLAND", "ADQUISICION DE CEMENTO PORTLAND")):
    e = entidad(vinculos(tema, "03/2024", "04/2024"))
    for r, d in (("20000000004", "2024-03-25"), ("20000000005", "2024-03-28"), ("20000000004", "2024-04-05")):
        orden(e, r, desc, 15000, d)
c = duckdb.connect()
c.execute(so.medir.ESQUEMA)
c.executemany("INSERT INTO orden VALUES (" + ", ".join("?" * 14) + ")", filas)
for mes in sorted({f[0] for f in filas}):
    c.execute(f"COPY (SELECT * FROM orden WHERE mes = '{mes}') TO '{(DATOS / 'ordenes' / f'{mes}.parquet').as_posix()}'")
c.close()

# La «vigente»: cada candidata con `sin_objeto` reducida a INSUMOS.
vigente = DATOS / "vigente"
vigente.mkdir()
for ident, carpeta, _ in so.REGLAS.values():
    for e in (".sql", ".toml"):
        shutil.copy(so.CANDIDATAS / carpeta / f"{ident}{e}", vigente / f"{ident}{e}")
    ficha = vigente / f"{ident}.toml"
    texto, cambios = re.subn(r'(?m)^sin_objeto = ".*"$', 'sin_objeto = "^(INSUMOS?)$"', ficha.read_text(encoding="utf-8"))
    comprobar(cambios == 1, f"{ident}: la vigente de prueba tiene su lista mínima")
    ficha.write_text(texto, encoding="utf-8")

for regla in so.REGLAS:
    r = so.contar(regla, vigente)
    comprobar(r["vigente"] == 2 and r["candidata"] == 1 and r["quita"] == 1 and r["quita_en_ajuste"] == 1 and r["añade"] == 0,
              f"{regla}: la lista unida quita una celda, deja la otra y no añade ninguna")
comprobar([list(x) for x in so.contar("corte", vigente)["temas_quitados"]] == [["ACCESORIOS", 1]], "corte: lo que quita es «accesorios»")

carpeta = so.sellar("prueba-1", 5, 5, vigente=vigente)
hoja = (carpeta / "hoja.md").read_text(encoding="utf-8")
llave = json.loads((carpeta / "llave.json").read_text(encoding="utf-8"))["casos"]
sello = json.loads((carpeta / "sello.json").read_text(encoding="utf-8"))
comprobar(len(llave) == 6 and sorted(d["rama"] for d in llave.values()) == ["quitada"] * 3 + ["vigente"] * 3,
          "la muestra tiene las tres quitadas y las tres que siguen")
comprobar("PROVEEDOR 2" not in hoja and "Proveedor A" in hoja and "Proveedor B" in hoja and "quitada" not in hoja
          and "vigente" not in hoja and "fraccionamiento-" not in hoja and "SUMINISTROS" in hoja and "FIERRO" in hoja,
          "la hoja muestra proveedores como letras y no dice la regla ni la rama")
comprobar(all(s["poblacion_mitad_de_ajuste"] == {"quitada": 1, "vigente": 1} for s in sello["reglas"].values()),
          "el sello da la población de cada rama en cada regla")


def revisar(carpeta, cajas):
    llave = json.loads((carpeta / "llave.json").read_text(encoding="utf-8"))["casos"]
    with open(carpeta / "revision.csv", "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        w.writerow(["caso", "caja", "nota"])
        w.writerows([k, cajas[d["rama"]], "prueba"] for k, d in llave.items())
    return so.abrir(carpeta)


res = revisar(carpeta, {"quitada": 2, "vigente": 4})
comprobar(res["veredicto"] == "la lista unida reemplaza a las tres" and res["ramas"]["quitada"]["pregunta_en_pie"][:2] == [0, 3]
          and res["ramas"]["vigente"]["pregunta_en_pie"][:2] == [3, 3], "si lo quitado no tiene pregunta en pie, la lista unida entra")
comprobar(res["por_regla"]["fraccionamiento-corte-de-mes · quitada"]["n"] == 1, "el resultado se desglosa por regla")
res = revisar(carpeta, {"quitada": 4, "vigente": 4})
comprobar(res["veredicto"] == "las listas vigentes siguen", "si lo quitado tiene la pregunta en pie, las listas vigentes siguen")
otra = so.sellar("prueba-2", 5, 5, [str(carpeta / "llave.json")], vigente=vigente)
comprobar(json.loads((otra / "llave.json").read_text(encoding="utf-8"))["casos"] == {},
          "las celdas de una muestra anterior no vuelven a entrar")
t.cleanup()
print("todo bien")
