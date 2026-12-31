"""Sustituto del binario para probar validar.py sin red ni base real. Datos inventados, sin nombres.

Responde como `corrup sql <consulta> ...` y `corrup documento <url> ...` con -f json.
"""
import json, sys

try:
    import duckdb
except ImportError:
    sys.exit("corrup_falso.py necesita el paquete duckdb: python -m pip install duckdb==2.0.1")


def base():
    c = duckdb.connect()
    c.execute("""CREATE TABLE alerta AS SELECT 'monto-crece' AS regla, 2 AS version, 'ocds-prueba-' || i AS ocid,
        'El contrato C-' || i || ' pasó de 100.00 a ' || (130 + i) || '.00 PEN (+' || (30 + i) || ' %).' AS detalle
        FROM range(200) t(i)""")
    c.execute("""CREATE TABLE documento AS SELECT ocid, 'contractAnnexe' AS tipo, 'Archivos del adicional' AS titulo,
        'https://ejemplo.invalid/' || ocid || '.pdf' AS url, DATE '2026-01-01' AS publicado FROM alerta""")
    return c


def main():
    a = [x for x in sys.argv[1:] if x not in ("-q", "-f", "json")]
    if a[0] == "sql":
        filas = base().execute(a[1])
        nombres = [d[0] for d in filas.description]
        print(json.dumps({"ok": True, "rows": [dict(zip(nombres, f)) for f in filas.fetchall()], "data": None}, default=str))
    elif a[0] == "documento":
        # Uno de cada diez documentos no se puede leer: validar.py debe declararlo, no inventarlo.
        if a[1].endswith("7.pdf"):
            print(json.dumps({"ok": False, "error": {"code": "not_found", "message": "documento caído"}}))
        else:
            texto = "Se aprueba el adicional N° 1 por S/ 30.00 y una contratación complementaria."
            print(json.dumps({"ok": True, "rows": [], "data": {"estado": "leido", "total_paginas": 1,
                                                                "paginas": [{"pagina": 1, "texto": texto}]}}))
    else:
        print(json.dumps({"ok": False, "error": {"code": "usage", "message": "orden no simulada"}}))


main()
