"""Prueba, con el binario real y órdenes inventadas, que `corrup analizar` y `medir.py` dan las mismas alertas.

Uso: python -I -X utf8 scripts/pruebas/probar_binario.py <binario corrup>   (necesita el paquete duckdb)

Corre en CI tras compilar el binario de Linux. Si el SQL de una regla, sus parámetros o el cálculo del `id` se
separan entre `crates/infra` y `scripts/medir.py`, falla: las cifras medidas con `medir.py` dejarían de ser las del
programa.
"""
import datetime, os, subprocess, sys, tempfile
from pathlib import Path

AQUI = Path(__file__).resolve().parent
t = tempfile.TemporaryDirectory()
os.environ["CORRUP_MEDIR"] = t.name
os.environ["CORRUP_MEMORIA"] = "300MB"
sys.path.insert(0, str(AQUI.parent))
import duckdb  # noqa: E402
import comparar_binario  # noqa: E402
import medir  # noqa: E402


def comprobar(cond, msg):
    if not cond:
        sys.exit(f"FALLA: {msg}")
    print(f"ok: {msg}")


if len(sys.argv) != 2:
    sys.exit(__doc__)
BINARIO = Path(sys.argv[1]).resolve()
DATOS = Path(t.name)
(DATOS / "ordenes").mkdir()
TIPO = "Contrataciones hasta 8 UIT (No incluye las derivadas de contrataciones por catálogo electrónico)"
filas, n = [], 0


def orden(mes, entidad, ruc, descripcion, monto, dia=10, objeto="BIENES"):
    global n
    n += 1
    filas.append((mes, entidad, f"ENTIDAD {entidad}", "LIMA", f"O-{n}", descripcion, objeto, "Emitida", TIPO, monto,
                  "Nuevos Soles", ruc, f"PROVEEDOR {ruc}", datetime.date(int(mes[:4]), int(mes[5:]), dia)))


for mes in ("2024-03", "2025-06"):
    # fraccionamiento: un proveedor, tres órdenes del mismo tema sobre el tope.
    for d in (3, 10, 17):
        orden(mes, "20100000001", "20000000003", "ADQUISICION DE PINTURA LATEX", 15000, d)
    # fraccionamiento-repartido: la misma compra entre dos proveedores, ninguno sobre el tope.
    orden(mes, "20100000002", "20000000001", "ADQUISICION DE CEMENTO PORTLAND TIPO I", 15000)
    orden(mes, "20100000002", "20000000001", "ADQUISICION DE CEMENTO PORTLAND", 15000, 12)
    orden(mes, "20100000002", "20000000002", "ADQUISICION DE CEMENTO PORTLAND", 15000, 14)
    # Servicios sobre vehículos, repartidos (v2 a v5), y un tema sin objeto que no alerta.
    orden(mes, "20100000003", "20000000021", "SERVICIO DE ALQUILER DE CAMIONETA PARA SUPERVISION", 15000, 5, "SERVICIOS")
    orden(mes, "20100000003", "20000000021", "SERVICIO DE ALQUILER DE CAMIONETA", 15000, 6, "SERVICIOS")
    orden(mes, "20100000003", "20000000022", "SERVICIO DE ALQUILER DE CAMIONETA", 15000, 7, "SERVICIOS")
    for r in ("20000000009", "20000000009", "20000000010"):
        orden(mes, "20100000004", r, "ADQUISICION DE INSUMOS", 15000)
    # fraccionamiento-persona: el mismo alquiler a una persona (RUC 10), en tres órdenes.
    for d in (4, 11, 18):
        orden(mes, "20100000006", "10000000041", "SERVICIO DE ALQUILER DE EQUIPO DE SONIDO", 15000, d, "SERVICIOS")
# fraccionamiento-corte-de-mes: dos órdenes a fin de mayo y una a comienzos de junio de 2025 (tope 42 800).
orden("2025-05", "20100000005", "20000000031", "ADQUISICION DE MADERA TORNILLO", 15000, 26)
orden("2025-05", "20100000005", "20000000031", "ADQUISICION DE MADERA TORNILLO", 15000, 29)
orden("2025-06", "20100000005", "20000000031", "ADQUISICION DE MADERA TORNILLO", 15000, 4)
# fraccionamiento-repartido-corte-de-mes: dos proveedores, a fin de mayo y a comienzos de junio de 2025.
orden("2025-05", "20100000007", "20000000032", "ADQUISICION DE FIERRO CORRUGADO", 15000, 27)
orden("2025-05", "20100000007", "20000000033", "ADQUISICION DE FIERRO CORRUGADO", 15000, 30)
orden("2025-06", "20100000007", "20000000032", "ADQUISICION DE FIERRO CORRUGADO", 15000, 5)
# fraccionamiento-anual: tres órdenes en 2025 que juntas pasan el tope, pero no en un mes ni en 30 días.
orden("2025-05", "20100000008", "20000000034", "ADQUISICION DE ARENA GRUESA", 20000, 1)
orden("2025-05", "20100000008", "20000000034", "ADQUISICION DE ARENA GRUESA", 20000, 25)
orden("2025-06", "20100000008", "20000000034", "ADQUISICION DE ARENA GRUESA", 20000, 20)
c = duckdb.connect()
c.execute(medir.ESQUEMA)
c.executemany("INSERT INTO orden VALUES (" + ", ".join("?" * 14) + ")", filas)
for mes in sorted({f[0] for f in filas}):
    c.execute(f"COPY (SELECT * FROM orden WHERE mes = '{mes}') TO '{(DATOS / 'ordenes' / f'{mes}.parquet').as_posix()}'")
c.close()

home = DATOS / "binario"
base, meses, ordenes = comparar_binario.base_desde_parquet(home)
comprobar(meses == 3 and ordenes == len(filas), "la base del binario tiene las mismas órdenes que el Parquet")
analizadas, _ = comparar_binario.analizar(BINARIO, home)
comprobar(analizadas.get("fraccionamiento") == 2, "el binario da 2 alertas de fraccionamiento")
comprobar(analizadas.get("fraccionamiento-repartido") == 4, "el binario da 4 de fraccionamiento-repartido (cemento y camioneta, dos meses)")
comprobar(analizadas.get("fraccionamiento-corte-de-mes") == 1, "el binario da 1 de fraccionamiento-corte-de-mes (la madera, entre mayo y junio)")
comprobar(analizadas.get("fraccionamiento-persona") == 2, "el binario da 2 de fraccionamiento-persona (el sonido, dos meses)")
comprobar(analizadas.get("fraccionamiento-repartido-corte-de-mes") == 1, "el binario da 1 de fraccionamiento-repartido-corte-de-mes (el fierro, dos proveedores entre mayo y junio)")
comprobar(analizadas.get("fraccionamiento-anual") == 1, "el binario da 1 de fraccionamiento-anual (la arena, entre mayo y junio)")
comprobar(len(analizadas) == 15 and all(str(v).startswith("no disponible") for k, v in analizadas.items()
                                        if k not in comparar_binario.POR_DEFECTO), "las otras nueve reglas dicen que falta su fuente (el OECE o la buena pro de CONOSCE)")
informe = comparar_binario.comparar(base, comparar_binario.POR_DEFECTO)
for regla, r in informe.items():
    comprobar(r["iguales"] and r["binario"] == analizadas[regla] and r["version_binario"] == [r["version"]],
              f"{regla}: mismas alertas, id, detalle y fecha, y montos a una millonésima, en el binario y en medir.py ({r['binario']})")

mal = subprocess.run([str(BINARIO), "estado", "-f", "json"], capture_output=True, text=True,
                     env={**os.environ, "CORRUP_HOME": str(home), "CORRUP_MEMORIA": "1GB'; DROP TABLE orden; --"})
comprobar(mal.returncode == 2 and "CORRUP_MEMORIA" in mal.stdout + mal.stderr, "un CORRUP_MEMORIA que no es una cantidad se rechaza")
t.cleanup()
print("todo bien")
