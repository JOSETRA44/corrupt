"""SPEC-0005: ¿ve algo nuevo el análisis de vínculos? Prototipo de medición, sin el binario ni el OECE.

Pregunta: cuando una entidad reparte una misma necesidad entre empresas que comparten socio o representante,
¿la suma del mes supera el tope del contrato menor aunque ninguna empresa, sola, lo supere? Eso no lo ve
`fraccionamiento` (agrupa por proveedor) ni `socios-comunes` (necesita los postores del OECE).

Uso (con `python -I -X utf8`, `CORRUP_MEDIR` apuntando a los datos de `medir.py`):

  vinculos.py socios                  baja la lista pública de socios y representantes de CONOSCE y deja solo
                                      RUC, seudónimo de la persona (la fórmula de corrup), cargo y fecha
  vinculos.py grupos                  grafo empresa-persona: aristas directas entre proveedores y grupos
  vinculos.py celdas [--reusar]       celdas nuevas (rama vinculada) y la línea base sin vínculo, por mitades
  vinculos.py sellar <semilla> <n> [--empresas=2] [--excluir=resultado.json,...]
                                      n celdas de cada rama, de la mitad de prueba, en una hoja ciega
  vinculos.py abrir <carpeta>         junta la revisión con la llave y aplica la regla de decisión de la spec

Nada de esto sale del equipo: la hoja lleva nombres de entidades y descripciones; lo publicable es el sello y
el resultado sin nombres (SECURITY.md). La lista de socios se seudonimiza al bajarla y el archivo crudo se borra.
"""
import csv, datetime, hashlib, json, math, subprocess, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import medir  # noqa: E402

DATOS = medir.DATOS
SOCIOS = DATOS / "socio.parquet"
URL_SOCIOS = f"{medir.BASE}/conformacion/conformacion_juridica.csv"

# Fijado en la spec antes de mirar ninguna celda: una persona con más empresas proveedoras que esto es un
# estudio contable o un apoderado profesional, no un vínculo de propiedad.
MAX_EMPRESAS = 10
# Mitad de ajuste y de prueba propias, para no tocar la partición de fraccionamiento (SPEC-0002).
PARTICION = ("substr(md5('corrup-vinculos|' || entidad_ruc || '|' || objeto || '|' || tema || '|' || "
             "strftime(periodo, '%m/%Y')), 1, 1)")
# La línea base se calcula sobre 1/8 de las celdas entidad × mes: agrupar por tema todas las órdenes agota la memoria.
# La primera muestra (spec0005-vinculos-1) usó 1/16, solo el '0': es un subconjunto de esta, con las mismas claves.
SUBMUESTRA_BASE = "substr(md5('corrup-vinculos-base|' || entidad_ruc || '|' || strftime(periodo, '%m/%Y')), 1, 1) IN ('0', '1')"
FACTOR_BASE = 8
# La rama vinculada casi siempre junta 2 o 3 empresas (en la mitad de prueba, nunca más de 3); la base, hasta 31.
# Para comparar lo comparable, la muestra de la base solo toma celdas de 2 o 3 proveedores.
BASE_MAX_EMPRESAS = 3
CAJAS = {1: "dato incorrecto", 2: "sin pregunta", 3: "explicación inocente", 4: "pregunta en pie"}
DNI = "DOC. NACIONAL DE IDENTIDAD"


def socios():
    """Una sola descarga, con la identidad y las reglas de `medir.py`. Nombres y números de documento no se guardan."""
    crudo = DATOS / "socios-crudo"
    crudo.mkdir(parents=True, exist_ok=True)
    archivo = crudo / "conformacion_juridica.csv"
    medir.bajar_curl(URL_SOCIOS, archivo)
    utf8 = crudo / "u.csv"
    with open(utf8, "wb") as f:
        subprocess.run(["iconv", "-c", "-f", "WINDOWS-1252", "-t", "UTF-8", str(archivo)], stdout=f, check=True)
    archivo.unlink()
    c = medir.conectar(memoria=True)
    leer = (f"read_csv('{utf8}', delim='|', header=true, all_varchar=true, quote='', escape='', strict_mode=false, "
            "null_padding=true)")
    c.execute(f"""COPY (SELECT trim(RUC) AS ruc,
            left(md5('corrup|' || TIPO_DOCUMENTO || '|' || trim(NUMERO_DOCUMENTO, E' \\t')), 16) AS persona_id,
            TIPO_CONF_JURIDICA AS rol, try_strptime(FECHA_INICIO_VIGENCIA, '%Y%m%d')::DATE AS desde
        FROM {leer} WHERE length(trim(RUC)) = 11 AND length(trim(NUMERO_DOCUMENTO, E' \\t')) >= 6) TO '{SOCIOS}'""")
    utf8.unlink()
    crudo.rmdir()
    print(c.execute(f"SELECT count(*), count(DISTINCT ruc), count(DISTINCT persona_id) FROM '{SOCIOS}'").fetchone())


def cargar_filas(c, tabla, columnas, filas):
    """executemany en una base en disco hace una escritura por fila: con decenas de miles tarda minutos. Va por CSV."""
    tmp = DATOS / "tmp" / f"{tabla}.csv"
    with open(tmp, "w", encoding="utf-8", newline="") as f:
        csv.writer(f).writerows(filas)
    tipos = ", ".join(f"'{n}': '{t}'" for n, t in columnas)
    c.execute(f"CREATE OR REPLACE TABLE {tabla} AS SELECT * FROM read_csv('{tmp}', header=false, columns={{{tipos}}})")
    tmp.unlink()


def vista_ordenes(c):
    archivos = sorted(str(p) for p in (DATOS / "ordenes").glob("*.parquet"))
    if not archivos:
        sys.exit("No hay órdenes: medir.py cargar 2024-01 2026-11")
    c.execute("CREATE OR REPLACE VIEW orden AS SELECT * FROM read_parquet([" + ", ".join(f"'{a}'" for a in archivos) + "])")


def grupos():
    """Aristas directas entre proveedores que comparten persona. Una persona natural con RUC 10 es la misma persona
    que figura con su DNI en la lista (RUC 10 = 10 + DNI + dígito)."""
    c = medir.conectar()
    vista_ordenes(c)
    c.execute(f"""CREATE OR REPLACE TABLE vinculo_persona AS
        WITH prov AS (SELECT DISTINCT proveedor_ruc AS ruc FROM orden WHERE proveedor_ruc IS NOT NULL),
        empresa AS (SELECT s.ruc, s.persona_id, min(s.desde) AS desde FROM '{SOCIOS}' s SEMI JOIN prov USING (ruc) GROUP BY ALL),
        pnatural AS (SELECT ruc, left(md5('corrup|{DNI}|' || substr(ruc, 3, 8)), 16) AS persona_id FROM prov WHERE ruc LIKE '10%')
        SELECT * FROM empresa
        UNION ALL
        -- La persona natural lleva la fecha de su cargo en la empresa: el vínculo existe desde entonces.
        SELECT n.ruc, n.persona_id, NULL::DATE FROM pnatural n SEMI JOIN empresa e USING (persona_id)""")
    c.execute(f"""CREATE OR REPLACE TABLE vinculo_arista AS
        WITH grado AS (SELECT persona_id FROM vinculo_persona GROUP BY 1 HAVING count(DISTINCT ruc) BETWEEN 2 AND {MAX_EMPRESAS}),
        p AS (SELECT * FROM vinculo_persona SEMI JOIN grado USING (persona_id))
        SELECT a.ruc AS r1, b.ruc AS r2, count(DISTINCT a.persona_id) AS personas,
               -- Desde cuándo consta el vínculo: la fecha del cargo más reciente de los dos (la persona natural no tiene).
               min(CASE WHEN a.desde IS NULL THEN b.desde WHEN b.desde IS NULL THEN a.desde ELSE greatest(a.desde, b.desde) END) AS desde
        FROM p a JOIN p b ON a.persona_id = b.persona_id AND a.ruc < b.ruc GROUP BY ALL""")
    # Componentes conexas con unión-búsqueda: sirven para juntar candidatos; cada celda se valida luego con aristas directas.
    padre = {}
    def raiz(x):
        while padre.setdefault(x, x) != x:
            padre[x] = padre[padre[x]]
            x = padre[x]
        return x
    for r1, r2 in c.execute("SELECT r1, r2 FROM vinculo_arista").fetchall():
        a, b = raiz(r1), raiz(r2)
        if a != b:
            padre[max(a, b)] = min(a, b)
    cargar_filas(c, "vinculo_grupo", [("ruc", "VARCHAR"), ("grupo", "VARCHAR")], [[x, raiz(x)] for x in list(padre)])
    resumen = {
        "personas_con_empresa_proveedora": c.execute("SELECT count(DISTINCT persona_id) FROM vinculo_persona").fetchone()[0],
        "aristas": c.execute("SELECT count(*) FROM vinculo_arista").fetchone()[0],
        "aristas_con_persona_natural": c.execute("SELECT count(*) FROM vinculo_arista WHERE r1 LIKE '10%' OR r2 LIKE '10%'").fetchone()[0],
        "empresas_vinculadas": c.execute("SELECT count(*) FROM vinculo_grupo").fetchone()[0],
        "grupos_por_tamano": dict(c.execute("""SELECT CASE WHEN n >= 10 THEN '10+' ELSE n::VARCHAR END, count(*)
            FROM (SELECT grupo, count(*) n FROM vinculo_grupo GROUP BY 1) GROUP BY 1 ORDER BY min(n)""").fetchall()),
        "grupo_mayor": c.execute("SELECT max(n) FROM (SELECT count(*) n FROM vinculo_grupo GROUP BY grupo)").fetchone()[0]}
    print(json.dumps(resumen, indent=1, ensure_ascii=False))


def sql_tema():
    """Los parámetros y la expresión de tema de `fraccionamiento` v2, tal cual: lo único nuevo es con quién se agrupa."""
    ficha, sql = medir.leer_regla("fraccionamiento")
    if ficha["version"] != 2:
        sys.exit("El prototipo reproduce fraccionamiento v2; la regla cambió de versión.")
    inicio = sql.index("SELECT entidad_ruc, entidad, proveedor_ruc")
    base = sql[inicio:sql.index("), candidato AS MATERIALIZED")]
    tema = sql[sql.index("SELECT *, array_to_string("):sql.index("  FROM o\n")]
    descarta = sql[sql.index("  WHERE NOT regexp_matches(upper(strip_accents(descripcion))"):sql.index("\n)\nSELECT NULL::VARCHAR")]
    return ficha["parametros"]["minimo_ordenes"], base, tema, descarta


def celdas_sql(rama):
    """La celda es entidad × objeto × tema × mes, con órdenes de dos o más proveedores. En la rama vinculada,
    los proveedores son de un mismo grupo; en la línea base, ninguno comparte persona con otro."""
    minimo, base, tema, descarta = sql_tema()
    if rama == "vinculada":
        base = base.replace("FROM orden", "FROM orden JOIN vinculo_grupo g ON g.ruc = orden.proveedor_ruc") \
                   .replace("SELECT entidad_ruc,", "SELECT g.grupo, entidad_ruc,", 1)
        clave, filtro_base = "entidad_ruc, grupo, objeto, periodo", ""
    else:
        base = base.replace("SELECT entidad_ruc,", "SELECT NULL::VARCHAR AS grupo, entidad_ruc,", 1)
        clave, filtro_base = "entidad_ruc, objeto, periodo", f" AND {SUBMUESTRA_BASE}"
    return f"""WITH base AS NOT MATERIALIZED ({base}
), candidato AS MATERIALIZED (
  SELECT {clave} FROM base WHERE monto <= tope{filtro_base}
  GROUP BY ALL HAVING count(*) >= {minimo} AND count(DISTINCT proveedor_ruc) >= 2 AND sum(monto) > any_value(tope)
), o AS MATERIALIZED (
  SELECT DISTINCT b.* FROM base b JOIN candidato USING ({clave}) WHERE b.monto <= b.tope
), con_tema AS (
  {tema}  FROM o
{descarta}
), por_empresa AS (
  SELECT {clave}, tema, proveedor_ruc, any_value(entidad) AS entidad, any_value(tope) AS tope, count(*) AS n, sum(monto) AS s,
         list({{'numero': numero, 'emision': emision, 'monto': monto, 'descripcion': descripcion}} ORDER BY emision, numero) AS ordenes
  FROM con_tema WHERE tema <> '' GROUP BY ALL
)
SELECT '{rama}' AS rama, {clave}, tema, any_value(entidad) AS entidad, any_value(tope) AS tope, count(*) AS empresas,
       sum(n) AS n, sum(s) AS total,
       -- Lo que ya ve fraccionamiento v2: un proveedor con el mínimo de órdenes que solo supera el tope.
       bool_or(n >= {minimo} AND s > tope) AS v2_ve,
       list(proveedor_ruc ORDER BY proveedor_ruc) AS rucs,
       list({{'ruc': proveedor_ruc, 'ordenes': ordenes}} ORDER BY proveedor_ruc) AS detalle
FROM por_empresa GROUP BY {clave}, tema
HAVING count(*) >= 2 AND sum(n) >= {minimo} AND sum(s) > any_value(tope)"""


def celdas(reusar=False):
    """Con `reusar`, parte de celda_vinculada y celda_base ya calculadas (lo lento) y rehace el resto."""
    c = medir.conectar()
    vista_ordenes(c)
    for rama in ("vinculada", "base") if not reusar else ():
        c.execute(f"CREATE OR REPLACE TABLE celda_{rama} AS " + celdas_sql(rama))
    # Vinculada: los proveedores de la celda deben quedar conectados por aristas directas entre ellos, vigentes en el mes.
    # Base: ningún par de proveedores de la celda comparte persona (en ninguna fecha).
    c.execute("""CREATE OR REPLACE TABLE celda_par AS
        SELECT rama, entidad_ruc, objeto, tema, periodo, a.r AS r1, b.r AS r2
        FROM (SELECT rama, entidad_ruc, objeto, tema, periodo, rucs FROM celda_vinculada
              UNION ALL SELECT rama, entidad_ruc, objeto, tema, periodo, rucs FROM celda_base) t,
             unnest(t.rucs) a(r), unnest(t.rucs) b(r) WHERE a.r < b.r""")
    c.execute("""CREATE OR REPLACE TABLE celda_arista AS
        SELECT p.*, v.desde, v.desde IS NOT NULL AND v.desde <= last_day(p.periodo) AS vigente
        FROM celda_par p JOIN vinculo_arista v ON v.r1 = p.r1 AND v.r2 = p.r2""")
    conectadas = set()
    por_celda = {}
    for rama, e, o, t, p, r1, r2 in c.execute("""SELECT rama, entidad_ruc, objeto, tema, periodo, r1, r2 FROM celda_arista
                                                  WHERE rama = 'vinculada' AND vigente""").fetchall():
        por_celda.setdefault((e, o, t, p), []).append((r1, r2))
    # Dos grupos pueden compartir entidad, objeto, tema y mes: solo cuentan las aristas entre proveedores de la misma celda.
    for e, o, t, p, g, rucs in c.execute("SELECT entidad_ruc, objeto, tema, periodo, grupo, rucs FROM celda_vinculada").fetchall():
        padre = {r: r for r in rucs}
        def raiz(x):
            while padre[x] != x:
                x = padre[x]
            return x
        for r1, r2 in por_celda.get((e, o, t, p), []):
            if r1 in padre and r2 in padre:
                padre[raiz(r1)] = raiz(r2)
        if len({raiz(r) for r in rucs}) == 1:
            conectadas.add((e, o, t, p, g))
    cargar_filas(c, "conectada", [("entidad_ruc", "VARCHAR"), ("objeto", "VARCHAR"), ("tema", "VARCHAR"), ("periodo", "DATE"),
                                  ("grupo", "VARCHAR")], [list(k) for k in conectadas])
    c.execute(f"""CREATE OR REPLACE TABLE celda_nueva AS
        SELECT v.*, {PARTICION} >= '8' AS prueba FROM celda_vinculada v SEMI JOIN conectada USING (entidad_ruc, objeto, tema, periodo, grupo)
        WHERE NOT v2_ve
        UNION ALL BY NAME
        SELECT b.*, {PARTICION} >= '8' AS prueba FROM celda_base b
        WHERE NOT v2_ve AND NOT EXISTS (SELECT 1 FROM celda_arista a WHERE a.rama = 'base' AND a.entidad_ruc = b.entidad_ruc
              AND a.objeto = b.objeto AND a.tema = b.tema AND a.periodo = b.periodo)""")
    # Comprobación contra la salida real de la v2: fuera toda celda con alerta de un proveedor suyo en ese tema y mes.
    if not c.execute("SELECT count(*) FROM information_schema.tables WHERE table_name = 'alerta_fraccionamiento_v2'").fetchone()[0]:
        medir.alertas(c, "fraccionamiento")
    fuera, = c.execute("""SELECT count(*) FROM celda_nueva n WHERE EXISTS (SELECT 1 FROM unnest(n.rucs) u(r) JOIN alerta_fraccionamiento_v2 a
        ON a.entidad_id = 'PE-RUC-' || n.entidad_ruc AND a.sujeto_id = 'PE-RUC-' || u.r
        AND strpos(a.detalle, '«' || lower(n.tema) || '» en ' || strftime(n.periodo, '%m/%Y')) > 0)""").fetchone()
    c.execute("""DELETE FROM celda_nueva n WHERE EXISTS (SELECT 1 FROM unnest(n.rucs) u(r) JOIN alerta_fraccionamiento_v2 a
        ON a.entidad_id = 'PE-RUC-' || n.entidad_ruc AND a.sujeto_id = 'PE-RUC-' || u.r
        AND strpos(a.detalle, '«' || lower(n.tema) || '» en ' || strftime(n.periodo, '%m/%Y')) > 0)""")
    c.execute("""ALTER TABLE celda_nueva ADD COLUMN clave VARCHAR;
        UPDATE celda_nueva SET clave = left(md5(concat_ws('|', rama, entidad_ruc, objeto, tema, strftime(periodo, '%Y-%m'),
                                                         array_to_string(rucs, ','))), 10)""")
    resumen = {}
    for rama in ("vinculada", "base"):
        total, = c.execute(f"SELECT count(*) FROM celda_{rama}").fetchone()
        ve, = c.execute(f"SELECT count(*) FROM celda_{rama} WHERE v2_ve").fetchone()
        filas = c.execute(f"""SELECT prueba, count(*), sum(total)::BIGINT, median(empresas), max(empresas),
                                 count(*) FILTER (empresas = 2) FROM celda_nueva WHERE rama = '{rama}' GROUP BY 1 ORDER BY 1""").fetchall()
        resumen[rama] = {"celdas": total, "con_alerta_v2_en_algun_proveedor": ve,
                         **{("prueba" if f[0] else "ajuste"): {"nuevas": f[1], "soles": f[2], "mediana_empresas": f[3],
                                                                "max_empresas": f[4], "con_2_empresas": f[5]} for f in filas}}
    resumen["base"]["factor_submuestra"] = FACTOR_BASE
    resumen["fuera_por_alerta_v2_en_la_salida"] = fuera
    resumen["base"]["prueba_con_2_o_3_empresas"], = c.execute(
        f"SELECT count(*) FROM celda_nueva WHERE rama = 'base' AND prueba AND empresas <= {BASE_MAX_EMPRESAS}").fetchone()
    print(json.dumps(resumen, indent=1, ensure_ascii=False, default=str))
    return resumen


def sellar(semilla, n, empresas=None, excluir=()):
    """n celdas nuevas de cada rama, de la mitad de prueba, barajadas en una hoja que no dice de qué rama son.

    Con `empresas`, las dos ramas solo toman celdas de ese número de proveedores (la confirmación usa 2).
    `excluir` son resultados ya abiertos: sus celdas no vuelven a entrar."""
    c = medir.conectar()
    destino = DATOS / "muestras" / f"vinculos-{semilla}"
    if destino.exists():
        sys.exit(f"{destino} ya existe: una muestra sellada no se rehace.")
    casos = {}
    poblacion = {}
    vistas = sorted({x["clave"] for r in excluir for x in json.loads(Path(r).read_text(encoding="utf-8"))["casos"]})
    cargar_filas(c, "vista", [("clave", "VARCHAR")], [[k] for k in vistas] or [["-"]])
    for rama in ("vinculada", "base"):
        if empresas:
            filtro = f" AND empresas = {int(empresas)}"
        else:
            filtro = f" AND empresas <= {BASE_MAX_EMPRESAS}" if rama == "base" else ""
        filtro += " AND clave NOT IN (SELECT clave FROM vista)"
        poblacion[rama], = c.execute(f"SELECT count(*) FROM celda_nueva WHERE rama = '{rama}' AND prueba{filtro}").fetchone()
        for f in c.execute(f"""SELECT clave, rama, entidad, objeto, tema, strftime(periodo, '%m/%Y'), tope, n, total, empresas, detalle
                               FROM celda_nueva WHERE rama = '{rama}' AND prueba{filtro} ORDER BY md5(? || '|' || clave) LIMIT ?""",
                           [semilla, n]).fetchall():
            casos[f[0]] = f
    orden = sorted(casos, key=lambda k: hashlib.md5(f"{semilla}|hoja|{k}".encode()).hexdigest())
    numero = {k: f"V{i + 1:03}" for i, k in enumerate(orden)}
    hoja = [f"# Hoja ciega: SPEC-0005, semilla «{semilla}»", "",
            "No dice qué celdas comparten socio o representante. Anota en `revision.csv` (caso,caja,nota) una caja por caso:", ""]
    hoja += [f"{k}. **{v}**" for k, v in CAJAS.items()]
    hoja += ["", "Criterios en docs/specs/SPEC-0005-vinculos.md (Protocolo). La nota no lleva nombres.", ""]
    for k in orden:
        _, _, entidad, objeto, tema, mes, tope, cuantas, total, empresas, detalle = casos[k]
        hoja += ["---", f"## {numero[k]}", f"Entidad: {entidad} · {objeto} · {mes}",
                 f"{cuantas} órdenes de {empresas} proveedores sobre «{tema.lower()}» suman S/ {total:,.2f}; el límite por "
                 f"contrato menor es S/ {tope:,.0f}. Ningún proveedor, solo, tiene 3 órdenes que lo superen.", ""]
        mostradas = 0
        for i, d in enumerate(detalle):
            letra = chr(ord("A") + i)
            for o in d["ordenes"]:
                if mostradas < 16:
                    hoja.append(f"- Proveedor {letra} · {o['emision']} · S/ {o['monto']:,.2f} · "
                                f"{' '.join((o['descripcion'] or '').split())[:240]}")
                mostradas += 1
        if mostradas > 16:
            hoja.append(f"- … y {mostradas - 16} órdenes más.")
        hoja.append("")
    destino.mkdir(parents=True)
    (destino / "hoja.md").write_text("\n".join(hoja), encoding="utf-8")
    llave = {"casos": {numero[k]: {"clave": k, "rama": casos[k][1], "empresas": casos[k][9]} for k in orden}}
    (destino / "llave.json").write_text(json.dumps(llave, indent=1, ensure_ascii=False), encoding="utf-8")
    meses = sorted(p.stem for p in (DATOS / "ordenes").glob("*.parquet"))
    sello = {"spec": "SPEC-0005", "semilla": semilla, "n_por_rama": n, "casos": len(orden),
             "mitad": f"prueba: {PARTICION} >= '8'", "meses": f"{meses[0]} a {meses[-1]} ({len(meses)})",
             "poblacion_mitad_prueba": poblacion, "submuestra_base": f"{SUBMUESTRA_BASE} (x{FACTOR_BASE})",
             "max_empresas_por_persona": MAX_EMPRESAS,
             "empresas_por_celda": int(empresas) if empresas else f"base hasta {BASE_MAX_EMPRESAS}",
             "excluidas_por_revisadas": len(vistas),
             "fraccionamiento_sha256": medir.huella_regla("fraccionamiento", medir.RAIZ / "reglas"),
             "vinculos_py_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
             "socio_parquet_sha256": hashlib.sha256(SOCIOS.read_bytes()).hexdigest(),
             "sha256_hoja": hashlib.sha256((destino / "hoja.md").read_bytes()).hexdigest(),
             "sha256_llave": hashlib.sha256((destino / "llave.json").read_bytes()).hexdigest(),
             "sellado": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")}
    (destino / "sello.json").write_text(json.dumps(sello, indent=1, ensure_ascii=False), encoding="utf-8")
    print(json.dumps(sello, indent=1, ensure_ascii=False))
    print(f"\nHoja: {destino / 'hoja.md'}. No abras llave.json hasta terminar la revisión.")


def fisher_una_cola(k1, n1, k2, n2):
    """P(X >= k1) con los márgenes fijos: ¿la rama 1 tiene más aciertos que la 2 por algo más que azar?"""
    total, m = n1 + n2, k1 + k2
    prob = lambda x: math.comb(n1, x) * math.comb(n2, m - x) / math.comb(total, m)
    return sum(prob(x) for x in range(k1, min(n1, m) + 1))


def decidir(nuevas_prueba, k_v, n_v, k_b, n_b):
    """La regla de decisión de SPEC-0005, fijada antes de sellar. Devuelve el veredicto y por qué."""
    lo, _ = medir.clopper_pearson(k_v, n_v)
    p = fisher_una_cola(k_v, n_v, k_b, n_b)
    a = nuevas_prueba >= 100
    b = k_v / n_v >= 0.80 and lo >= 0.60
    c = p < 0.05
    if not a:
        veredicto = "descartada: no aporta volumen"
    elif not b:
        veredicto = "descartada: la pregunta no se sostiene lo bastante"
    elif not c:
        veredicto = "descartada como análisis de vínculos: no supera a la línea base sin vínculo"
    else:
        veredicto = "candidata experimental"
    return veredicto, {"a_volumen": a, "b_precision": b, "c_supera_base": c, "ic95_bajo_vinculada": round(lo, 3),
                       "fisher_p_una_cola": round(p, 4)}


def abrir(carpeta):
    carpeta = Path(carpeta)
    sello = json.loads((carpeta / "sello.json").read_text(encoding="utf-8"))
    if hashlib.sha256((carpeta / "llave.json").read_bytes()).hexdigest() != sello["sha256_llave"]:
        sys.exit("La llave no coincide con el sello: la muestra no vale.")
    llave = json.loads((carpeta / "llave.json").read_text(encoding="utf-8"))["casos"]
    with open(carpeta / "revision.csv", encoding="utf-8", newline="") as f:
        revision = {r["caso"].strip(): r for r in csv.DictReader(f)}
    if set(revision) != set(llave) or any(int(r["caja"]) not in CAJAS for r in revision.values()):
        sys.exit("Faltan casos, sobran o hay cajas no válidas.")
    resultado = {"sello": sello, "ramas": {}, "casos": []}
    for rama in ("vinculada", "base"):
        cajas = [int(revision[c]["caja"]) for c, d in llave.items() if d["rama"] == rama]
        k, s = cajas.count(4), cajas.count(3) + cajas.count(4)
        resultado["ramas"][rama] = {"n": len(cajas), "cajas": {CAJAS[x]: cajas.count(x) for x in CAJAS},
                                    "pregunta_en_pie": [k, len(cajas), *[round(x, 3) for x in medir.clopper_pearson(k, len(cajas))]],
                                    "afirmacion_sostenida": [s, len(cajas), *[round(x, 3) for x in medir.clopper_pearson(s, len(cajas))]]}
    v, b = resultado["ramas"]["vinculada"]["pregunta_en_pie"], resultado["ramas"]["base"]["pregunta_en_pie"]
    resultado["veredicto"], resultado["criterios"] = decidir(sello["poblacion_mitad_prueba"]["vinculada"], v[0], v[1], b[0], b[1])
    for caso in sorted(llave):
        resultado["casos"].append({"caso": caso, "clave": llave[caso]["clave"], "rama": llave[caso]["rama"],
                                   "empresas": llave[caso]["empresas"], "caja": int(revision[caso]["caja"]),
                                   "nota": revision[caso]["nota"].strip()})
    (carpeta / "resultado.json").write_text(json.dumps(resultado, indent=1, ensure_ascii=False), encoding="utf-8")
    for rama, r in resultado["ramas"].items():
        k, n, lo, hi = r["pregunta_en_pie"]
        print(f"{rama}: pregunta en pie {k}/{n} = {k / n:.0%} (IC95 {lo:.0%}–{hi:.0%}); {r['cajas']}")
    print(f"veredicto: {resultado['veredicto']} · {resultado['criterios']}")
    print(f"\nResultado sin nombres: {carpeta / 'resultado.json'}")


if __name__ == "__main__":
    a = sys.argv[1:]
    try:
        if a == ["socios"]:
            socios()
        elif a == ["grupos"]:
            grupos()
        elif a[:1] == ["celdas"] and a[1:] in ([], ["--reusar"]):
            celdas(reusar=a[1:] == ["--reusar"])
        elif a[:1] == ["sellar"] and len(a) >= 3:
            op = dict(x[2:].split("=", 1) for x in a[3:] if x.startswith("--") and "=" in x)
            sellar(a[1], int(a[2]), op.get("empresas"), [x for x in op.get("excluir", "").split(",") if x])
        elif a[:1] == ["abrir"] and len(a) == 2:
            abrir(a[1])
        else:
            sys.exit(__doc__)
    except medir.Bloqueo as e:
        sys.exit(f"DETENIDO: {e}")
