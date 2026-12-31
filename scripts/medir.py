"""Mide la precisión de una regla con muestras selladas. Corre en cualquier sistema, sin el binario.

Uso (con `python -I -X utf8`; necesita el paquete `duckdb` 2.0.1, el mismo motor que el programa):

  medir.py cargar 2024-01 2026-11     baja las órdenes de CONOSCE, una a una, y las deja en Parquet
  medir.py alertas <regla> [carpeta]  ejecuta la regla de reglas/ (o de otra carpeta) sobre lo cargado
  medir.py sellar <regla> <semilla> <n> [carpeta]
                                      saca n casos al azar y escribe la hoja ciega y su llave sellada
  medir.py sellar-nuevas <regla> <semilla> <n> <resultados|-> <carpeta base> <carpeta>
                                      como sellar, pero solo alertas que no son idénticas a la base
  medir.py abrir <hoja>               junta la hoja revisada con su llave y calcula la precisión
  medir.py sellar-celdas <regla> <semilla> <n> <señuelos> <precisión> <resultados|-> <carpeta>...
                                      celdas candidatas sin alerta de ninguna versión, mezcladas con señuelos
  medir.py abrir-celdas <hoja>        escapes entre esas celdas y la sensibilidad que implican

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
        SELECT left(md5(concat_ws('|', '{ident}', ocid, entidad_id, sujeto_id, fecha, detalle)), 12) AS id, '{ident}' AS regla,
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
    # La v3 agrupa por tema y por obra en `grupo_orden`; las anteriores, solo por tema en `con_tema`.
    if "grupo_orden AS (" in sql:
        fuente, clave, clase, extra = "grupo_orden", "clave_grupo", "split_part(clave_grupo, ':', 1)", \
            " AND (clave_grupo LIKE 'tema:%' OR count(DISTINCT tema) >= 2)"
        tema = "substr(clave_grupo, 6)"
    else:
        fuente, clave, clase, extra, tema = "(SELECT * FROM con_tema WHERE tema <> '')", "tema", "'tema'", "", "tema"
    c.execute(f"CREATE OR REPLACE TABLE grupo_{nombre} AS " + sql[:corte] + f"""
        SELECT 'PE-RUC-' || entidad_ruc AS entidad_id, any_value(entidad) AS entidad, 'PE-RUC-' || proveedor_ruc AS sujeto_id,
               any_value(proveedor) AS sujeto, objeto, any_value({tema}) AS tema, any_value({clase}) AS clase, periodo,
               any_value(tope) AS tope, count(*) AS n, sum(monto) AS total,
               list(numero ORDER BY numero) AS numeros,
               list({{'numero': numero, 'emision': emision, 'monto': monto, 'descripcion': descripcion}}
                    ORDER BY emision, numero) AS ordenes
        FROM {fuente} GROUP BY entidad_ruc, proveedor_ruc, objeto, {clave}, periodo
        HAVING count(*) >= {minimo} AND sum(monto) > any_value(tope){extra}""")
    c.execute(f"""ALTER TABLE grupo_{nombre} ADD COLUMN clave VARCHAR;
        UPDATE grupo_{nombre} SET clave = left(md5(concat_ws('|', entidad_id, sujeto_id, objeto, strftime(periodo, '%Y-%m'),
                                                              array_to_string(numeros, ','))), 10)""")
    (n_grupos,), (n_alertas,) = c.execute(f"SELECT count(*) FROM grupo_{nombre}").fetchall(), c.execute(f"SELECT count(*) FROM {tabla}").fetchall()
    if n_grupos != n_alertas:
        sys.exit(f"{nombre}: {n_grupos} grupos y {n_alertas} alertas. La reconstrucción no coincide con la regla.")
    return ficha


def sellar(ident, semilla, n, carpetas, base=None, excluir=()):
    """Saca n casos al azar de la mitad de prueba de cada versión y escribe la hoja ciega, su llave y el sello.

    Con `base`, solo entran las alertas que no son idénticas a un grupo de esa versión (lo nuevo o cambiado),
    y se dejan fuera las celdas de las muestras ya abiertas en `excluir`."""
    if ident != "fraccionamiento":
        sys.exit("Por ahora la hoja de revisión solo sabe mostrar las órdenes de fraccionamiento.")
    c = conectar()
    destino = DATOS / "muestras" / f"{ident}-{semilla}"
    if destino.exists():
        sys.exit(f"{destino} ya existe: una muestra sellada no se rehace. Usa otra semilla.")
    versiones, casos, filtro, extra = {}, {}, "TRUE", {}
    if base:
        grupos_fraccionamiento(c, base, "base")
        vistas = set()
        for r in excluir:
            vistas |= {x["clave"] for x in json.loads(Path(r).read_text(encoding="utf-8"))["casos"]}
        c.execute("CREATE OR REPLACE TEMP TABLE vista (clave VARCHAR)")
        if vistas:
            c.executemany("INSERT INTO vista VALUES (?)", [[k] for k in sorted(vistas)])
        celda = "left(md5(concat_ws('|', substr(entidad_id, 8), substr(sujeto_id, 8), objeto, strftime(periodo, '%Y-%m'))), 10)"
        # Fuera: lo idéntico a la base y las celdas ya revisadas (por clave de grupo de la base o por clave de celda).
        filtro = f"""clave NOT IN (SELECT clave FROM grupo_base) AND {celda} NOT IN (SELECT clave FROM vista)
            AND {celda} NOT IN (SELECT {celda} FROM grupo_base WHERE clave IN (SELECT clave FROM vista))"""
        extra = {"base_sha256": huella_regla(ident, base), "excluidas_por_revisadas": len(vistas)}
    for i, carpeta in enumerate(carpetas):
        ficha = grupos_fraccionamiento(c, carpeta, f"v{i}")
        nombre = f"v{ficha['version']}"
        poblacion = c.execute(f"SELECT count(*) FILTER ({PARTICION} >= '8'), count(*) FROM grupo_v{i}").fetchall()[0]
        if base:
            extra["nuevas_mitad_prueba"], extra["identicas_mitad_prueba"] = c.execute(f"""SELECT
                count(*) FILTER (clave NOT IN (SELECT clave FROM grupo_base)), count(*) FILTER (clave IN (SELECT clave FROM grupo_base))
                FROM grupo_v{i} WHERE {PARTICION} >= '8'""").fetchall()[0]
        filas = c.execute(f"""SELECT clave, entidad, sujeto, objeto, tema, strftime(periodo, '%m/%Y'), tope, n, total, ordenes, clase
            FROM grupo_v{i} WHERE {PARTICION} >= '8' AND {filtro} ORDER BY md5(? || '|' || clave) LIMIT ?""", [semilla, n]).fetchall()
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
        _, entidad, sujeto, objeto, tema, mes, tope, cuantas, total, ordenes, clase = casos[k]
        hoja += ["---", f"## {numero[k]}", f"Entidad: {entidad} · Proveedor: {sujeto} · {objeto} · {mes}",
                 f"La regla afirma: {cuantas} órdenes {'para la obra o proyecto' if clase == 'obra' else 'sobre'} «{tema.lower()}» suman S/ {total:,.2f}; el límite por contrato menor es S/ {tope:,.0f}.", ""]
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
             **extra,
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


# ---------------------------------------------------------------- lo que la regla no ve (CA-3)

CAJAS_CELDA = {1: "dato incorrecto", 2: "sin pregunta", 3: "explicación inocente", 4: "pregunta en pie"}
CELDA = "entidad_id, sujeto_id, objeto, periodo"


def hasta_candidato(sql):
    """El SQL de fraccionamiento hasta su filtro `candidato`, sin cerrar: igual en todas las versiones medidas."""
    return sql[:sql.index("), o AS MATERIALIZED")]


def sellar_celdas(ident, semilla, n, n_senuelos, precision, excluir, carpetas):
    """Celdas candidatas sin alerta de ninguna versión, mezcladas con señuelos que sí alertan, en una hoja ciega."""
    if ident != "fraccionamiento":
        sys.exit("Por ahora solo fraccionamiento tiene celdas candidatas.")
    destino = DATOS / "muestras" / f"{ident}-{semilla}"
    if destino.exists():
        sys.exit(f"{destino} ya existe: una muestra sellada no se rehace. Usa otra semilla.")
    c = conectar()
    versiones, previos = {}, set()
    for i, carpeta in enumerate(carpetas):
        ficha = grupos_fraccionamiento(c, carpeta, f"v{i}")
        _, sql = leer_regla(ident, carpeta)
        previos.add(hasta_candidato(sql))
        versiones[f"v{ficha['version']}"] = {"sha256": huella_regla(ident, carpeta), "tabla": f"grupo_v{i}"}
    if len(previos) != 1:
        sys.exit("El filtro `candidato` cambia entre versiones: el universo no sería el mismo.")
    c.execute(f"""CREATE OR REPLACE TABLE celda AS {previos.pop()})
        SELECT 'PE-RUC-' || entidad_ruc AS entidad_id, 'PE-RUC-' || proveedor_ruc AS sujeto_id, objeto, periodo,
               left(md5(concat_ws('|', entidad_ruc, proveedor_ruc, objeto, strftime(periodo, '%Y-%m'))), 10) AS clave
        FROM candidato""")
    tablas = [d["tabla"] for d in versiones.values()]
    def alerta_en(t):
        return (f"EXISTS (SELECT 1 FROM {t} g WHERE g.entidad_id = c.entidad_id AND g.sujeto_id = c.sujeto_id"
                " AND g.objeto = c.objeto AND g.periodo = c.periodo)")
    sin_alerta = " AND ".join(f"NOT {alerta_en(t)}" for t in tablas)
    # Celdas ya revisadas en otra muestra: no pueden ser señuelos.
    vistas = set()
    for r in excluir:
        vistas |= {x["clave"] for x in json.loads(Path(r).read_text(encoding="utf-8"))["casos"]}
    c.execute("CREATE OR REPLACE TEMP TABLE vista (clave VARCHAR)")
    if vistas:
        c.executemany("INSERT INTO vista VALUES (?)", [[k] for k in sorted(vistas)])
    ultima = tablas[-1]
    c.execute(f"""CREATE OR REPLACE TEMP TABLE celda_vista AS SELECT DISTINCT {CELDA} FROM (
        {' UNION ALL '.join(f'SELECT {CELDA}, clave FROM {t}' for t in tablas)}) JOIN vista USING (clave)""")
    prueba = f"{PARTICION} >= '8'"
    universo, con_ultima = c.execute(f"""SELECT count(*) FILTER ({sin_alerta}), count(*) FILTER ({alerta_en(ultima)})
        FROM celda c WHERE {prueba}""").fetchall()[0]
    controles = c.execute(f"""SELECT clave FROM celda c WHERE {prueba} AND {sin_alerta}
        ORDER BY md5(? || '|' || clave) LIMIT ?""", [semilla, n]).fetchall()
    senuelos = c.execute(f"""SELECT clave FROM celda c WHERE {prueba} AND {alerta_en(ultima)}
        AND NOT EXISTS (SELECT 1 FROM celda_vista v WHERE (v.entidad_id, v.sujeto_id, v.objeto, v.periodo) = (c.entidad_id, c.sujeto_id, c.objeto, c.periodo))
        ORDER BY md5(? || '|señuelo|' || clave) LIMIT ?""", [semilla, n_senuelos]).fetchall()
    tipo = {k: "control" for (k,) in controles} | {k: "señuelo" for (k,) in senuelos}
    # F2-2: la muestra es lo que dice ser.
    c.execute("CREATE OR REPLACE TEMP TABLE elegida (clave VARCHAR, tipo VARCHAR)")
    c.executemany("INSERT INTO elegida VALUES (?, ?)", list(tipo.items()))
    malos = c.execute(f"""SELECT count(*) FROM celda c JOIN elegida e USING (clave)
        WHERE (e.tipo = 'control' AND NOT ({sin_alerta})) OR (e.tipo = 'señuelo' AND NOT {alerta_en(ultima)})""").fetchall()[0][0]
    if malos or len(controles) != n or len(senuelos) != n_senuelos:
        sys.exit(f"La muestra no es lo que dice ser ({malos} celdas mal clasificadas). No se sella.")
    _, sql = leer_regla(ident, carpetas[-1])
    ordenes = c.execute(hasta_candidato(sql) + f"""), elegida_celda AS (
            SELECT substr(c.entidad_id, 8) AS entidad_ruc, substr(c.sujeto_id, 8) AS proveedor_ruc, c.objeto, c.periodo, c.clave
            FROM celda c JOIN elegida USING (clave))
        SELECT e.clave, any_value(b.entidad), any_value(b.proveedor), b.objeto, strftime(b.periodo, '%m/%Y'), any_value(b.tope),
               list({{'emision': b.emision, 'monto': b.monto, 'descripcion': b.descripcion}} ORDER BY b.descripcion, b.emision, b.numero)
        FROM base b JOIN elegida_celda e USING (entidad_ruc, proveedor_ruc, objeto, periodo)
        WHERE b.monto <= b.tope GROUP BY e.clave, b.objeto, b.periodo""").fetchall()
    casos = {f[0]: f for f in ordenes}
    orden = sorted(casos, key=lambda k: hashlib.md5(f"{semilla}|hoja|{k}".encode()).hexdigest())
    numero = {k: f"K{i + 1:03}" for i, k in enumerate(orden)}
    limpio = lambda t: " ".join((t or "").split())
    hoja = [f"# Hoja ciega de celdas: {ident}, semilla «{semilla}»", "",
            "Cada caso es una celda entidad × proveedor × objeto × mes con sus órdenes menores. No dice si la regla alertó.",
            "Pregunta: ¿hay al menos 3 órdenes de una misma necesidad, compras nuevas, que juntas superen el tope?",
            "Anota en `revision.csv` (caso,caja,nota):", ""]
    hoja += [f"{k}. **{v}**" for k, v in CAJAS_CELDA.items()]
    hoja += ["", "Criterios en docs/specs/SPEC-0002-validar-reglas.md (fase 2). La nota no lleva nombres.", ""]
    for k in orden:
        _, entidad, sujeto, objeto, mes, tope, lista = casos[k]
        hoja += ["---", f"## {numero[k]}", f"Entidad: {entidad} · Proveedor: {sujeto} · {objeto} · {mes}",
                 f"Tope por contrato menor: S/ {tope:,.0f}. {len(lista)} órdenes menores, suma S/ {sum(o['monto'] for o in lista):,.2f}. Ordenadas por descripción.", ""]
        if len(lista) <= 30:
            hoja += [f"- {o['emision']} · S/ {o['monto']:,.2f} · {limpio(o['descripcion'])[:160]}" for o in lista]
        else:
            resumen = {}
            for o in lista:
                d = resumen.setdefault(limpio(o["descripcion"])[:120], [0, 0.0])
                d[0] += 1
                d[1] += o["monto"]
            arriba = sorted(resumen.items(), key=lambda x: -x[1][1])
            hoja.append(f"Descripciones distintas: {len(resumen)}. Las 25 de mayor suma (veces · suma · descripción):")
            hoja += [f"- {v[0]} · S/ {v[1]:,.2f} · {d}" for d, v in arriba[:25]]
        hoja.append("")
    destino.mkdir(parents=True)
    (destino / "hoja.md").write_text("\n".join(hoja), encoding="utf-8")
    llave = {"casos": {numero[k]: {"clave": k, "tipo": tipo[k]} for k in orden}}
    (destino / "llave.json").write_text(json.dumps(llave, indent=1, ensure_ascii=False), encoding="utf-8")
    meses = sorted(p.stem for p in (DATOS / "ordenes").glob("*.parquet"))
    sello = {"regla": ident, "semilla": semilla, "controles": n, "señuelos": n_senuelos,
             "universo_sin_alerta": universo, "celdas_con_alerta_de_la_ultima": con_ultima,
             "precision_referencia": precision, "mitad": f"prueba: {PARTICION} >= '8'",
             "meses": f"{meses[0]} a {meses[-1]} ({len(meses)})", "excluidas_por_revisadas": len(vistas),
             "versiones": {v: {"sha256": d["sha256"]} for v, d in versiones.items()},
             "sha256_hoja": hashlib.sha256((destino / "hoja.md").read_bytes()).hexdigest(),
             "sha256_llave": hashlib.sha256((destino / "llave.json").read_bytes()).hexdigest(),
             "sellado": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")}
    (destino / "sello.json").write_text(json.dumps(sello, indent=1, ensure_ascii=False), encoding="utf-8")
    print(json.dumps(sello, indent=1, ensure_ascii=False))
    print(f"\nHoja: {destino / 'hoja.md'}. No abras llave.json hasta terminar la revisión.")


def abrir_celdas(carpeta):
    """Escapes entre los controles, con su intervalo, y la sensibilidad que implican."""
    carpeta = Path(carpeta)
    sello = json.loads((carpeta / "sello.json").read_text(encoding="utf-8"))
    if hashlib.sha256((carpeta / "llave.json").read_bytes()).hexdigest() != sello["sha256_llave"]:
        sys.exit("La llave no coincide con el sello: la muestra no vale.")
    llave = json.loads((carpeta / "llave.json").read_text(encoding="utf-8"))["casos"]
    with open(carpeta / "revision.csv", encoding="utf-8", newline="") as f:
        revision = {r["caso"].strip(): r for r in csv.DictReader(f)}
    if set(revision) != set(llave) or any(int(r["caja"]) not in CAJAS_CELDA for r in revision.values()):
        sys.exit("Faltan casos, sobran o hay cajas no válidas.")
    resultado = {"sello": sello, "tipos": {}, "casos": []}
    for t in ("control", "señuelo"):
        cajas = [int(revision[c]["caja"]) for c, d in llave.items() if d["tipo"] == t]
        k = cajas.count(4)
        resultado["tipos"][t] = {"n": len(cajas), "cajas": {CAJAS_CELDA[x]: cajas.count(x) for x in CAJAS_CELDA},
                                 "pregunta_en_pie": [k, len(cajas), *[round(x, 3) for x in clopper_pearson(k, len(cajas))]]}
    k, n, lo, hi = resultado["tipos"]["control"]["pregunta_en_pie"]
    vistas = sello["celdas_con_alerta_de_la_ultima"] * sello["precision_referencia"]
    sens = lambda p: vistas / (vistas + p * sello["universo_sin_alerta"])
    resultado["sensibilidad_estimada"] = [round(sens(k / n), 3), round(sens(hi), 3), round(sens(lo), 3)]
    resultado["escapes_estimados"] = [round(x * sello["universo_sin_alerta"]) for x in (k / n, lo, hi)]
    for caso in sorted(llave):
        resultado["casos"].append({"caso": caso, **llave[caso], "caja": int(revision[caso]["caja"]),
                                   "nota": revision[caso]["nota"].strip()})
    (carpeta / "resultado.json").write_text(json.dumps(resultado, indent=1, ensure_ascii=False), encoding="utf-8")
    for t, r in resultado["tipos"].items():
        k4, m, a, b = r["pregunta_en_pie"]
        print(f"{t}: pregunta en pie {k4}/{m} = {k4 / m:.0%} (IC95 {a:.0%}–{b:.0%}); {r['cajas']}")
    s, s_bajo, s_alto = resultado["sensibilidad_estimada"]
    e, e_bajo, e_alto = resultado["escapes_estimados"]
    print(f"escapes estimados en la mitad de prueba: {e} ({e_bajo}–{e_alto}); sensibilidad estimada {s:.0%} ({s_bajo:.0%}–{s_alto:.0%})")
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
        elif a[:1] == ["sellar-nuevas"] and len(a) >= 7:
            sellar(a[1], a[2], int(a[3]), a[6:], base=a[5], excluir=[x for x in a[4].split(",") if x != "-"])
        elif a[:1] == ["abrir"] and len(a) == 2:
            abrir(a[1])
        elif a[:1] == ["sellar-celdas"] and len(a) >= 8:
            sellar_celdas(a[1], a[2], int(a[3]), int(a[4]), float(a[5]), [x for x in a[6].split(",") if x != "-"], a[7:])
        elif a[:1] == ["abrir-celdas"] and len(a) == 2:
            abrir_celdas(a[1])
        else:
            sys.exit(__doc__)
    except Bloqueo as e:
        sys.exit(f"DETENIDO: {e}")
