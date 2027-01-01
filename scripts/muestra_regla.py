"""Muestras selladas de una regla o candidata sobre la base local (SPEC-0018). Solo lee.
  sellar <regla> <semilla> <salida.sello.json> [vistas.json] [filtro SQL]   fija 50 alertas antes de revisarlas
  ver <salida.sello.json>                                                   las muestra, si nada cambió desde el sello
Las alertas de órdenes no tienen OCID y nombran a personas: se sella la huella de la lista, nunca los nombres."""
import hashlib, json, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from ejecutar_regla import consulta, ficha, sql

N = 50


def huella_regla(nombre):
    return hashlib.sha256(b"".join(ficha(nombre).with_suffix(e).read_bytes().replace(b"\r\n", b"\n") for e in (".toml", ".sql"))).hexdigest()


def clave(a):
    return a["ocid"] or hashlib.sha256(json.dumps([a["entidad_id"], a["sujeto_id"], a["detalle"]], ensure_ascii=False).encode()).hexdigest()


def elegir(regla, semilla, vistas, filtro):
    filas = sql(f"SELECT ocid, entidad_id, entidad, sujeto_id, sujeto, detalle, fecha FROM ({consulta(regla)}) WHERE {filtro}")
    filas = [f for f in filas if clave(f) not in vistas]
    return sorted(filas, key=lambda f: hashlib.sha256((semilla + clave(f)).encode()).hexdigest())[:N], len(filas)


def huella_lista(filas):
    return hashlib.sha256("\n".join(map(clave, filas)).encode()).hexdigest()


def corto(t, n):
    return " ".join(str(t).split())[:n]


if sys.argv[1] == "sellar":
    regla, semilla, salida = sys.argv[2:5]
    vistas = json.loads(Path(sys.argv[5]).read_text(encoding="utf-8")) if len(sys.argv) > 5 else []
    filtro = sys.argv[6] if len(sys.argv) > 6 else "true"
    filas, marco = elegir(regla, semilla, set(vistas), filtro)
    # Las vistas de órdenes van como huella de la lista y se guardan aparte: su clave se podría revertir a un RUC.
    Path(salida).write_text(json.dumps({"regla": regla, "huella_regla": huella_regla(regla), "semilla": semilla, "filtro": filtro,
        "marco": marco, "excluidas": len(vistas), "casos": len(filas), "huella_lista": huella_lista(filas),
        "ocid": [f["ocid"] for f in filas if f["ocid"]]}, ensure_ascii=False, indent=1) + "\n", encoding="utf-8", newline="\n")
    print(f"{len(filas)} de {marco}")
else:
    s = json.loads(Path(sys.argv[2]).read_text(encoding="utf-8"))
    vistas = set(json.loads(Path(sys.argv[3]).read_text(encoding="utf-8"))) if len(sys.argv) > 3 else set()
    assert huella_regla(s["regla"]) == s["huella_regla"], "la regla cambió después del sello"
    filas, _ = elegir(s["regla"], s["semilla"], vistas, s["filtro"])
    assert huella_lista(filas) == s["huella_lista"], "la lista cambió después del sello (¿faltan las vistas?)"
    for n, f in enumerate(filas, 1):
        if f["ocid"]:
            d = sql(f"SELECT descripcion AS x FROM proceso WHERE ocid = '{f['ocid']}' LIMIT 1")
        elif ". Procesos: " in f["detalle"]:
            lista = ", ".join(f"'{o}'" for o in f["detalle"].split(". Procesos: ")[-1].rstrip(".").split(", ") if "'" not in o)
            d = sql(f"SELECT concat(publicado, ' ', descripcion) AS x FROM proceso WHERE ocid IN ({lista}) ORDER BY publicado, ocid")
        else:
            # Una alerta anual («entre el… y el…») cita órdenes de todo el año; las demás, del mes y sus vecinos.
            mes, anual = f["fecha"][:7], "» entre el " in f["detalle"]
            fin = f"DATE '{mes}-01'"
            rango = (f"strftime(emision, '%Y') = '{mes[:4]}'" if anual else
                     f"mes BETWEEN strftime({fin} - INTERVAL 1 MONTH, '%Y-%m') AND strftime({fin} + INTERVAL 1 MONTH, '%Y-%m') AND strftime(emision, '%Y-%m') = '{mes}'")
            numeros = f["detalle"].split("Órdenes: ")[-1].rstrip(".").replace("'", "''")
            d = sql(f"""SELECT x FROM (SELECT DISTINCT emision, numero, concat(strftime(emision, '%d/%m'), ' ', monto::INT, ' ', descripcion) AS x FROM orden WHERE {rango}
                AND entidad_ruc = '{f['entidad_id'][7:]}' AND proveedor_ruc = '{f['sujeto_id'][7:]}'
                AND list_contains(string_split('{numeros}', ', '), numero)) ORDER BY emision, x""")
        print(f"{n}. {corto(f['entidad'], 45)} | {corto(f['detalle'], 75)}")
        for x in d:
            print("     ", corto(x["x"], 175))
