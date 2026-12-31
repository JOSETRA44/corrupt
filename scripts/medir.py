"""Mide la precisión de una regla con muestras selladas. Corre en cualquier sistema, sin el binario.

Uso (con `python -I -X utf8`; necesita el paquete `duckdb` 2.0.1, el mismo motor que el programa):

  medir.py cargar 2024-01 2026-11     baja las órdenes de CONOSCE, una a una, y las deja en Parquet
  medir.py alertas <regla> [carpeta]  ejecuta la regla de reglas/ (o de otra carpeta) sobre lo cargado
  medir.py sellar <regla> <semilla> <n> [carpeta]
                                      saca n casos al azar y escribe la hoja ciega y su llave sellada
  medir.py abrir <hoja>               junta la hoja revisada con su llave y calcula la precisión

La hoja ciega no dice qué versión de la regla señaló cada caso ni si es un caso de control.
La llave se guarda aparte y su SHA-256 queda en la hoja: abrirla antes de revisar invalida la muestra.

Solo usa CONOSCE, que no rechaza a programas. Ante un 403, 429 o 503 se detiene y no insiste
(Constitución IV.2). Los datos quedan fuera del repositorio: contienen nombres (SECURITY.md).
"""
import array, csv, datetime, hashlib, json, math, mmap, os, re, shutil, subprocess, sys, time, tomllib, urllib.error, urllib.request, zipfile
from pathlib import Path
from xml.etree.ElementTree import iterparse

import duckdb

RAIZ = Path(__file__).resolve().parent.parent
DATOS = Path(os.environ.get("CORRUP_MEDIR") or Path.home() / ".corrup-medir")
BASE = os.environ.get("CORRUP_CONOSCE", "https://conosce.osce.gob.pe/buscador/assets/67ae6c4a/reportes")
AGENTE = "corrup/0.1 (open-data research tool)"
MESES = ["ENERO", "FEBRERO", "MARZO", "ABRIL", "MAYO", "JUNIO", "JULIO", "AGOSTO", "SEPTIEMBRE", "OCTUBRE",
         "NOVIEMBRE", "DICIEMBRE"]
# Mismas columnas y mismo orden que la tabla `orden` (crates/infra/src/esquema.sql y conosce.rs).
COLUMNAS = ["RUC_ENTIDAD", "ENTIDAD", "DEPARTAMENTO_ENTIDAD", "ORDEN", "DESCRIPCION_ORDEN", "OBJETOCONTRACTUAL",
            "ESTADOCONTRATACION", "TIPODECONTRATACION", "MONTO_TOTAL_ORDEN_ORIGINAL", "MONEDA", "RUC_CONTRATISTA",
            "NOMBRE_RAZON_CONTRATISTA", "FECHA_DE_EMISION"]
ESQUEMA = """CREATE TABLE IF NOT EXISTS orden (
  mes VARCHAR, entidad_ruc VARCHAR, entidad VARCHAR, departamento VARCHAR, numero VARCHAR, descripcion VARCHAR,
  objeto VARCHAR, estado VARCHAR, tipo VARCHAR, monto DOUBLE, moneda VARCHAR,
  proveedor_ruc VARCHAR, proveedor VARCHAR, emision DATE)"""
NS = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"


class Bloqueo(Exception):
    pass


# ---------------------------------------------------------------- carga

def bajar_curl(url, destino):
    """Detrás de algunos proxys, urllib se queda sin respuesta al reanudar y curl no. Misma identidad, mismo ritmo."""
    for intento in range(6):
        r = subprocess.run(["curl", "-sS", "-L", "-f", "-C", "-", "-m", "900", "-A", AGENTE, "-o", str(destino),
                            "-w", "%{http_code}", url], capture_output=True, text=True)
        codigo = r.stdout.strip()[-3:]
        if codigo in ("401", "403", "429", "503"):
            raise Bloqueo(f"{url}: HTTP {codigo}. No se insiste (Constitución IV.2).")
        if r.returncode == 0 or (codigo == "416" and destino.exists()):
            return
        print(f"  corte de red (curl {r.returncode}, HTTP {codigo}); reanudo en {30 * 2 ** min(intento, 2)} s", flush=True)
        time.sleep(30 * 2 ** min(intento, 2))
    raise RuntimeError(f"{url}: no se completó tras 6 intentos")


def bajar(url, destino):
    """Descarga en flujo; reanuda un corte de red, pero se detiene ante un rechazo."""
    if shutil.which("curl"):
        return bajar_curl(url, destino)
    for intento in range(6):
        hecho = destino.stat().st_size if destino.exists() else 0
        pedido = urllib.request.Request(url, headers={"User-Agent": AGENTE, **({"Range": f"bytes={hecho}-"} if hecho else {})})
        try:
            with urllib.request.urlopen(pedido, timeout=120) as r:
                # Si el servidor ignora el rango, empieza de cero: añadir el archivo entero lo corrompería.
                hecho = hecho if r.status == 206 else 0
                f = open(destino, "ab" if hecho else "wb")
                total = hecho + int(r.headers.get("Content-Length", 0))
                with f:
                    while bloque := r.read(1 << 20):
                        f.write(bloque)
            if destino.stat().st_size == total:
                return
        except urllib.error.HTTPError as e:
            if e.code in (401, 403, 429, 503):
                raise Bloqueo(f"{url}: HTTP {e.code}. No se insiste (Constitución IV.2).") from e
            if e.code == 416 and hecho:
                return
            raise
        except (TimeoutError, ConnectionError, urllib.error.URLError) as e:
            print(f"  corte de red ({e}); reanudo en {30 * 2 ** min(intento, 2)} s", flush=True)
        time.sleep(30 * 2 ** min(intento, 2))
    raise RuntimeError(f"{url}: no se completó tras 6 intentos")


def texto_celda(c, compartidos):
    """Igual que `texto()` de conosce.rs: los números enteros salen sin «.0», como en Rust."""
    t, v = c.get("t"), c.find(NS + "v")
    if t == "s":
        return compartidos(int(v.text))
    if t == "inlineStr":
        return "".join(x.text or "" for x in c.iter(NS + "t"))
    if v is None or v.text is None:
        return None
    if t in ("str", "b", "e"):
        return v.text
    f = float(v.text)
    return str(int(f)) if f.is_integer() else repr(f)


def numero(t):
    """Igual que `numero()` de conosce.rs."""
    if t is None:
        return None
    try:
        return float(t.replace(",", "").strip())
    except ValueError:
        return None


def xlsx_a_csv(xlsx, salida, mes):
    """Lee la hoja en flujo. Los textos compartidos van a un archivo con índice: ~1 M de cadenas no caben en memoria."""
    with zipfile.ZipFile(xlsx) as z:
        tabla, indice = salida.with_suffix(".sst"), array.array("q")
        with z.open("xl/sharedStrings.xml") as s, open(tabla, "wb") as t:
            padre = None
            for evento, e in iterparse(s, ("start", "end")):
                if padre is None:
                    padre = e
                elif evento == "end" and e.tag == NS + "si":
                    indice.append(t.tell())
                    t.write("".join(x.text or "" for x in e.iter(NS + "t")).encode())
                    padre.clear()
            indice.append(t.tell())
        with open(tabla, "rb") as t, mmap.mmap(t.fileno(), 0, access=mmap.ACCESS_READ) as m:
            def compartidos(i):
                return m[indice[i]:indice[i + 1]].decode()
            n = 0
            with z.open("xl/worksheets/sheet1.xml") as hoja, open(salida, "w", newline="", encoding="utf-8") as f:
                w, col, filas = csv.writer(f, lineterminator="\n"), None, None
                for evento, e in iterparse(hoja, ("start", "end")):
                    if evento == "start":
                        if e.tag == NS + "sheetData":
                            filas = e
                        continue
                    if e.tag != NS + "row":
                        continue
                    celdas = {re.sub(r"\d", "", c.get("r")): texto_celda(c, compartidos) for c in e.iter(NS + "c")}
                    filas.clear()
                    if col is None:
                        cabecera = {(v or "").strip(): k for k, v in celdas.items()}
                        faltan = [c for c in COLUMNAS if c not in cabecera]
                        if faltan:
                            raise RuntimeError(f"{xlsx.name}: faltan las columnas {faltan}")
                        col = [cabecera[c] for c in COLUMNAS]
                        continue
                    v = [(celdas.get(k) or "").strip() or None for k in col]
                    v[8] = numero(v[8])
                    v[12] = v[12][:10] if v[12] else None
                    w.writerow([mes, *v])
                    n += 1
        tabla.unlink()
    return n


def cargar(desde, hasta):
    (DATOS / "ordenes").mkdir(parents=True, exist_ok=True)
    manifiesto_p = DATOS / "manifiesto.json"
    manifiesto = json.loads(manifiesto_p.read_text()) if manifiesto_p.exists() else {}
    a, m = map(int, desde.split("-"))
    fin = tuple(map(int, hasta.split("-")))
    c = conectar(memoria=True)
    c.execute("SET memory_limit='300MB'; SET threads=1")
    while (a, m) <= fin:
        mes = f"{a}-{m:02}"
        parquet = DATOS / "ordenes" / f"{mes}.parquet"
        if mes in manifiesto and parquet.exists():
            print(f"{mes}: ya cargado ({manifiesto[mes]['filas']} filas)")
        else:
            url = f"{BASE}/ordenes/{a}/ORDENESCOMPRA{MESES[m - 1]}{a}_0.xlsx"
            xlsx, tmp = DATOS / f"{mes}.xlsx", DATOS / f"{mes}.csv"
            t0 = time.time()
            bajar(url, xlsx)
            huella = hashlib.sha256(xlsx.read_bytes()).hexdigest()
            n = xlsx_a_csv(xlsx, tmp, mes)
            c.execute(f"""COPY (SELECT * FROM read_csv(?, header=false, columns={{
                  'mes':'VARCHAR','entidad_ruc':'VARCHAR','entidad':'VARCHAR','departamento':'VARCHAR','numero':'VARCHAR',
                  'descripcion':'VARCHAR','objeto':'VARCHAR','estado':'VARCHAR','tipo':'VARCHAR','monto':'DOUBLE',
                  'moneda':'VARCHAR','proveedor_ruc':'VARCHAR','proveedor':'VARCHAR','emision':'DATE'}},
                  auto_detect=false, delim=',', quote='"', escape='"', new_line='\\n'))
                TO '{parquet}.tmp' (FORMAT parquet)""", [str(tmp)])
            os.replace(f"{parquet}.tmp", parquet)
            manifiesto[mes] = {"url": url, "sha256": huella, "bytes": xlsx.stat().st_size, "filas": n,
                               "obtenido": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")}
            manifiesto_p.write_text(json.dumps(manifiesto, indent=1, sort_keys=True))
            xlsx.unlink()
            tmp.unlink()
            print(f"{mes}: {n} filas en {time.time() - t0:.0f} s", flush=True)
            time.sleep(5)
        a, m = (a + 1, 1) if m == 12 else (a, m + 1)


# ---------------------------------------------------------------- reglas

def conectar(memoria=False):
    """Mismos límites que el programa, pero más bajos: este instrumento debe correr en equipos modestos."""
    (DATOS / "tmp").mkdir(parents=True, exist_ok=True)
    c = duckdb.connect(":memory:" if memoria else str(DATOS / "medir.duckdb"))
    c.execute(f"SET memory_limit='{os.environ.get('CORRUP_MEMORIA', '1GB')}'; SET max_temp_directory_size='4GB';"
              f"SET preserve_insertion_order=false; SET threads=2; SET enable_progress_bar=false; SET temp_directory='{DATOS / 'tmp'}'")
    return c


def parametro_sql(v):
    """Igual que `Parametro::sql` de crates/dominio/src/regla.rs."""
    if isinstance(v, bool):
        raise ValueError("los parámetros no admiten booleanos")
    if isinstance(v, (int, float)):
        return str(v)
    if isinstance(v, list):
        return "(" + ", ".join(parametro_sql(x) for x in v) + ")"
    return "'" + str(v).replace("'", "''") + "'"


def leer_regla(ident, carpeta=None):
    """Lee ficha y consulta como `infra::reglas::cargar`: una carpeta propia tiene prioridad."""
    assert re.fullmatch(r"[a-z-]+", ident), "id de regla no válido"
    base = Path(carpeta) if carpeta and (Path(carpeta) / f"{ident}.toml").exists() else RAIZ / "reglas"
    ficha = tomllib.loads((base / f"{ident}.toml").read_text(encoding="utf-8"))
    sql = (base / f"{ident}.sql").read_text(encoding="utf-8")
    for nombre, valor in ficha.get("parametros", {}).items():
        marca = "{{" + nombre + "}}"
        if marca not in sql:
            raise ValueError(f"el parámetro «{nombre}» no se usa")
        sql = sql.replace(marca, parametro_sql(valor))
    if "{{" in sql:
        raise ValueError("parámetro sin definir")
    return ficha, sql


def alertas(c, ident, carpeta=None):
    """Mismo cálculo de `id` que `AlmacenDuck::evaluar`."""
    ficha, sql = leer_regla(ident, carpeta)
    archivos = sorted(str(p) for p in (DATOS / "ordenes").glob("*.parquet"))
    if not archivos:
        sys.exit("No hay órdenes cargadas: ejecuta  medir.py cargar 2024-01 2026-11")
    lista = "[" + ", ".join("'" + a.replace("'", "''") + "'" for a in archivos) + "]"
    c.execute(f"CREATE OR REPLACE VIEW orden AS SELECT * FROM read_parquet({lista})")
    tabla = "alerta_" + re.sub(r"\W", "_", f"{ident}_v{ficha['version']}")
    c.execute(f"""CREATE OR REPLACE TABLE {tabla} AS
        SELECT left(md5(concat_ws('|', '{ident}', ocid, entidad_id, sujeto_id, fecha)), 12) AS id, '{ident}' AS regla,
               {ficha['version']} AS version, ocid, entidad_id, entidad, sujeto_id, sujeto, valor, referencia, detalle, monto, fecha
        FROM ({sql})""")
    return ficha, tabla


# ---------------------------------------------------------------- muestras selladas

# Mitad de ajuste y mitad de prueba, fijas para siempre: quien ajusta una regla solo mira la de ajuste.
# La unidad es la celda entidad × proveedor × mes, para que una versión que reagrupe no cambie de mitad.
PARTICION = "substr(md5('corrup-particion|' || entidad_id || '|' || sujeto_id || '|' || strftime(periodo, '%m/%Y')), 1, 1)"
CAJAS = {1: "dato incorrecto", 2: "regla mal aplicada", 3: "explicación inocente", 4: "pregunta en pie"}


def huella_regla(ident, carpeta):
    base = Path(carpeta) if (Path(carpeta) / f"{ident}.toml").exists() else RAIZ / "reglas"
    return hashlib.sha256(b"".join((base / f"{ident}{e}").read_bytes() for e in (".toml", ".sql"))).hexdigest()


def grupos_fraccionamiento(c, carpeta, nombre):
    """Cada alerta con todas sus órdenes. Usa el SQL de la regla hasta `con_tema` y agrupa como su SELECT final."""
    ficha, sql = leer_regla("fraccionamiento", carpeta)
    _, tabla = alertas(c, "fraccionamiento", carpeta)
    corte = sql.rindex("\nSELECT NULL::VARCHAR AS ocid")
    minimo = ficha["parametros"]["minimo_ordenes"]
    c.execute(f"CREATE OR REPLACE TABLE grupo_{nombre} AS " + sql[:corte] + f"""
        , miembro AS (SELECT *, count(*) OVER g AS n, sum(monto) OVER g AS total FROM con_tema WHERE tema <> ''
            WINDOW g AS (PARTITION BY entidad_ruc, proveedor_ruc, objeto, tema, periodo)
            QUALIFY n >= {minimo} AND total > tope)
        SELECT 'PE-RUC-' || entidad_ruc AS entidad_id, any_value(entidad) AS entidad, 'PE-RUC-' || proveedor_ruc AS sujeto_id,
               any_value(proveedor) AS sujeto, objeto, tema, periodo, any_value(tope) AS tope, count(*) AS n, sum(monto) AS total,
               list(numero ORDER BY numero) AS numeros,
               list({{'numero': numero, 'emision': emision, 'monto': monto, 'descripcion': descripcion}}
                    ORDER BY emision, numero) AS ordenes
        FROM miembro GROUP BY entidad_ruc, proveedor_ruc, objeto, tema, periodo""")
    c.execute(f"""ALTER TABLE grupo_{nombre} ADD COLUMN clave VARCHAR;
        UPDATE grupo_{nombre} SET clave = left(md5(concat_ws('|', entidad_id, sujeto_id, objeto, strftime(periodo, '%Y-%m'),
                                                              array_to_string(numeros, ','))), 10)""")
    (n_grupos,), (n_alertas,) = c.execute(f"SELECT count(*) FROM grupo_{nombre}").fetchall(), c.execute(f"SELECT count(*) FROM {tabla}").fetchall()
    if n_grupos != n_alertas:
        sys.exit(f"{nombre}: {n_grupos} grupos y {n_alertas} alertas. La reconstrucción no coincide con la regla.")
    return ficha


def sellar(ident, semilla, n, carpetas):
    """Saca n casos al azar de la mitad de prueba de cada versión y escribe la hoja ciega, su llave y el sello."""
    if ident != "fraccionamiento":
        sys.exit("Por ahora la hoja de revisión solo sabe mostrar las órdenes de fraccionamiento.")
    c = conectar()
    destino = DATOS / "muestras" / f"{ident}-{semilla}"
    if destino.exists():
        sys.exit(f"{destino} ya existe: una muestra sellada no se rehace. Usa otra semilla.")
    versiones, casos = {}, {}
    for i, carpeta in enumerate(carpetas):
        ficha = grupos_fraccionamiento(c, carpeta, f"v{i}")
        nombre = f"v{ficha['version']}"
        poblacion = c.execute(f"SELECT count(*) FILTER ({PARTICION} >= '8'), count(*) FROM grupo_v{i}").fetchall()[0]
        filas = c.execute(f"""SELECT clave, entidad, sujeto, objeto, tema, strftime(periodo, '%m/%Y'), tope, n, total, ordenes
            FROM grupo_v{i} WHERE {PARTICION} >= '8' ORDER BY md5(? || '|' || clave) LIMIT ?""", [semilla, n]).fetchall()
        versiones[nombre] = {"carpeta": str(carpeta), "sha256": huella_regla(ident, carpeta), "alertas": poblacion[1],
                             "alertas_mitad_prueba": poblacion[0], "muestra": [f[0] for f in filas]}
        for f in filas:
            casos.setdefault(f[0], f)
    # Para medir lo que una versión deja de ver: ¿la otra alerta en la misma celda entidad × proveedor × mes?
    celda_en = {}
    c.execute("CREATE OR REPLACE TEMP TABLE pedidas (clave VARCHAR)")
    c.executemany("INSERT INTO pedidas VALUES (?)", [[k] for k in casos])
    for i, v in enumerate(versiones):
        for (k,) in c.execute(f"""SELECT DISTINCT p.clave FROM pedidas p JOIN ({' UNION ALL '.join(
                f'SELECT clave, entidad_id, sujeto_id, periodo FROM grupo_v{j}' for j in range(len(carpetas)))}) d USING (clave)
            JOIN grupo_v{i} g ON g.entidad_id = d.entidad_id AND g.sujeto_id = d.sujeto_id AND g.periodo = d.periodo""").fetchall():
            celda_en.setdefault(k, set()).add(v)
    orden = sorted(casos, key=lambda k: hashlib.md5(f"{semilla}|hoja|{k}".encode()).hexdigest())
    numero = {k: f"C{i + 1:03}" for i, k in enumerate(orden)}
    hoja = [f"# Hoja ciega: {ident}, semilla «{semilla}»", "",
            "No dice qué versión señaló cada caso. Anota en `revision.csv` (caso,caja,nota) una caja por caso:", ""]
    hoja += [f"{k}. **{v}**" for k, v in CAJAS.items()]
    hoja += ["", "Criterios en docs/specs/SPEC-0002-validar-reglas.md (Protocolo). La nota no lleva nombres.", ""]
    for k in orden:
        _, entidad, sujeto, objeto, tema, mes, tope, cuantas, total, ordenes = casos[k]
        hoja += ["---", f"## {numero[k]}", f"Entidad: {entidad} · Proveedor: {sujeto} · {objeto} · {mes}",
                 f"La regla afirma: {cuantas} órdenes sobre «{tema.lower()}» suman S/ {total:,.2f}; el límite por contrato menor es S/ {tope:,.0f}.", ""]
        for o in ordenes[:12]:
            hoja.append(f"- {o['emision']} · S/ {o['monto']:,.2f} · {' '.join((o['descripcion'] or '').split())[:250]}")
        if len(ordenes) > 12:
            resto = sorted({' '.join((o['descripcion'] or '').split())[:160] for o in ordenes[12:]})
            hoja.append(f"- … y {len(ordenes) - 12} más. Descripciones distintas entre ellas ({len(resto)}): " + " | ".join(resto[:12]))
        hoja.append("")
    destino.mkdir(parents=True)
    (destino / "hoja.md").write_text("\n".join(hoja), encoding="utf-8")
    llave = {"casos": {numero[k]: {"clave": k, "versiones": sorted(v for v, d in versiones.items() if k in d["muestra"]),
                                   "celda_en": sorted(celda_en.get(k, ()))} for k in orden}}
    (destino / "llave.json").write_text(json.dumps(llave, indent=1, ensure_ascii=False), encoding="utf-8")
    meses = sorted(p.stem for p in (DATOS / "ordenes").glob("*.parquet"))
    sello = {"regla": ident, "semilla": semilla, "n_por_version": n, "casos_distintos": len(orden),
             "mitad": f"prueba: {PARTICION} >= '8'", "meses": f"{meses[0]} a {meses[-1]} ({len(meses)})",
             "versiones": {v: {k: d[k] for k in ("sha256", "alertas", "alertas_mitad_prueba")} for v, d in versiones.items()},
             "sha256_hoja": hashlib.sha256((destino / "hoja.md").read_bytes()).hexdigest(),
             "sha256_llave": hashlib.sha256((destino / "llave.json").read_bytes()).hexdigest(),
             "sellado": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")}
    (destino / "sello.json").write_text(json.dumps(sello, indent=1, ensure_ascii=False), encoding="utf-8")
    print(json.dumps(sello, indent=1, ensure_ascii=False))
    print(f"\nHoja: {destino / 'hoja.md'}. No abras llave.json hasta terminar la revisión.")


def clopper_pearson(k, n, alfa=0.05):
    """Intervalo exacto: el que usa docs/validacion.md (8 de 8 → al menos 63 %)."""
    def cola(p, desde):  # P(X >= desde)
        return sum(math.comb(n, i) * p ** i * (1 - p) ** (n - i) for i in range(desde, n + 1))
    def biseccion(f):
        a, b = 0.0, 1.0
        for _ in range(60):
            m = (a + b) / 2
            a, b = (m, b) if f(m) else (a, m)
        return (a + b) / 2
    bajo = 0.0 if k == 0 else biseccion(lambda p: cola(p, k) < alfa / 2)
    alto = 1.0 if k == n else biseccion(lambda p: 1 - cola(p, k + 1) > alfa / 2)
    return bajo, alto


def abrir(carpeta):
    """Junta la revisión con la llave, comprueba el sello y calcula la precisión de cada versión."""
    carpeta = Path(carpeta)
    sello = json.loads((carpeta / "sello.json").read_text(encoding="utf-8"))
    if hashlib.sha256((carpeta / "llave.json").read_bytes()).hexdigest() != sello["sha256_llave"]:
        sys.exit("La llave no coincide con el sello: la muestra no vale.")
    llave = json.loads((carpeta / "llave.json").read_text(encoding="utf-8"))["casos"]
    with open(carpeta / "revision.csv", encoding="utf-8", newline="") as f:
        revision = {r["caso"].strip(): r for r in csv.DictReader(f)}
    faltan = sorted(set(llave) - set(revision))
    if faltan:
        sys.exit(f"Faltan por revisar: {', '.join(faltan)}")
    for caso, r in revision.items():
        if caso not in llave or int(r["caja"]) not in CAJAS:
            sys.exit(f"{caso}: caso o caja no válidos")
    resultado = {"sello": sello, "versiones": {}, "casos": []}
    for v in sello["versiones"]:
        cajas = [int(revision[c]["caja"]) for c, d in llave.items() if v in d["versiones"]]
        n = len(cajas)
        cuenta = {CAJAS[k]: cajas.count(k) for k in CAJAS}
        cierto = cajas.count(3) + cajas.count(4)
        resultado["versiones"][v] = {
            "n": n, "cajas": cuenta,
            "afirmacion_sostenida": [cierto, n, *[round(x, 3) for x in clopper_pearson(cierto, n)]],
            "pregunta_en_pie": [cajas.count(4), n, *[round(x, 3) for x in clopper_pearson(cajas.count(4), n)]]}
    # Lo que cada versión deja de ver: preguntas en pie de la muestra de otra versión sin alerta propia en esa celda.
    for v in sello["versiones"]:
        for w in sello["versiones"]:
            if v != w:
                en_pie = [c for c, d in llave.items() if w in d["versiones"] and int(revision[c]["caja"]) == 4]
                resultado["versiones"][v][f"ve_las_preguntas_en_pie_de_{w}"] = [sum(v in llave[c]["celda_en"] for c in en_pie), len(en_pie)]
    for caso in sorted(llave):
        resultado["casos"].append({"caso": caso, "clave": llave[caso]["clave"], "versiones": llave[caso]["versiones"],
                                   "caja": int(revision[caso]["caja"]), "nota": revision[caso]["nota"].strip()})
    (carpeta / "resultado.json").write_text(json.dumps(resultado, indent=1, ensure_ascii=False), encoding="utf-8")
    for v, r in resultado["versiones"].items():
        k, n, lo, hi = r["afirmacion_sostenida"]
        k4, _, lo4, hi4 = r["pregunta_en_pie"]
        print(f"{v}: afirmación sostenida {k}/{n} = {k / n:.0%} (IC95 {lo:.0%}–{hi:.0%}); "
              f"pregunta en pie {k4}/{n} = {k4 / n:.0%} (IC95 {lo4:.0%}–{hi4:.0%}); {r['cajas']}; "
              + "; ".join(f"{x}: {y}" for x, y in r.items() if x.startswith("ve_")))
    print(f"\nResultado sin nombres: {carpeta / 'resultado.json'}")


if __name__ == "__main__":
    a = [x for x in sys.argv[1:] if not x.startswith("--")]
    try:
        if a[:1] == ["cargar"] and len(a) == 3:
            cargar(a[1], a[2])
        elif a[:1] == ["alertas"] and len(a) >= 2:
            c = conectar()
            t0 = time.time()
            ficha, tabla = alertas(c, a[1], a[2] if len(a) > 2 else None)
            n, ids = c.execute(f"SELECT count(*), count(DISTINCT id) FROM {tabla}").fetchone()
            print(json.dumps({"regla": a[1], "version": ficha["version"], "alertas": n, "ids_distintos": ids,
                              "segundos": round(time.time() - t0, 1)}, ensure_ascii=False))
        elif a[:1] == ["sellar"] and len(a) >= 5:
            sellar(a[1], a[2], int(a[3]), a[4:])
        elif a[:1] == ["abrir"] and len(a) == 2:
            abrir(a[1])
        else:
            sys.exit(__doc__)
    except Bloqueo as e:
        sys.exit(f"DETENIDO: {e}")
