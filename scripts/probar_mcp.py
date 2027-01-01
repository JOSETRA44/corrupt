"""Prueba de punta a punta del servidor MCP con los datos locales. Sin red. Uso: python -I -X utf8 scripts/probar_mcp.py"""
import json, subprocess, sys
from pathlib import Path

EXE = Path(__file__).resolve().parent.parent / "target/release/corrup.exe"
p = subprocess.Popen([EXE, "mcp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
n, fallos = 0, []


def rpc(metodo, params=None, aviso=False):
    global n
    d = {"jsonrpc": "2.0", "method": metodo, "params": params or {}}
    if not aviso:
        n += 1
        d["id"] = n
    p.stdin.write((json.dumps(d) + "\n").encode())
    p.stdin.flush()
    while not aviso:
        r = json.loads(p.stdout.readline())
        if r.get("id") == n:
            return r


def llamar(nombre, debe_fallar=False, **args):
    r = rpc("tools/call", {"name": nombre, "arguments": args})
    res = r.get("result", {})
    fallo = "error" in r or bool(res.get("isError"))
    bien = fallo == debe_fallar
    if not bien:
        fallos.append((nombre, args, str(r)[:200]))
    print("bien " if bien else "FALLA", nombre, "(rechazado, como debe)" if debe_fallar and bien else "")
    return res.get("structuredContent") or {}


rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "prueba", "version": "0"}})
rpc("notifications/initialized", aviso=True)
nombres = {t["name"] for t in rpc("tools/list")["result"]["tools"]}
llamar("corrup_estado")
ocid = next(c["ocid"] for c in llamar("corrup_alertas", limite=20)["casos"] if c["ocid"])
exp = llamar("corrup_expediente", ocid=ocid)
ruc = next((a["proveedor_id"][7:] for a in exp["adjudicaciones"] if a["proveedor_id"][7:].isdigit() and len(a["proveedor_id"]) == 18), "20100027021")
llamar("corrup_proveedor", ruc=ruc)
llamar("corrup_buscar", texto="puente")
llamar("corrup_reglas")
llamar("corrup_regiones")
entidad = llamar("corrup_entidades", limite=1)["entidades"][0]
llamar("corrup_entidad", ruc=entidad["ruc"])
llamar("corrup_proveedores", limite=3)
de_orden = next((c for c in llamar("corrup_alertas", regla="fraccionamiento", limite=1)["casos"]), None)
if de_orden:  # sin órdenes cargadas no hay caso que mostrar
    llamar("corrup_caso", clave=de_orden["clave"])
llamar("corrup_informe", ocid=ocid)
if llamar("corrup_solicitud", ocid=ocid, documentos=["Actas"]).get("enviada") is not False:
    fallos.append("corrup_solicitud debe declarar que no envía nada")
llamar("corrup_sql", consulta="SELECT count(*) n FROM proceso")
for q in ["DROP TABLE proceso", "SELECT * FROM read_csv('C:/Windows/win.ini')", "COPY proceso TO 'x.csv'", "SET enable_external_access=true"]:
    llamar("corrup_sql", debe_fallar=True, consulta=q)
llamar("corrup_proveedor", debe_fallar=True, ruc="123")
p.stdin.close()
p.wait(10)
print(f"{len(nombres)} herramientas; corrup_documento no se prueba aquí porque puede usar la red")
sys.exit(f"FALLOS: {fallos}" if fallos else 0)
