"""SPEC-0006: mide `fraccionamiento-repartido` con una muestra sellada, sin el binario ni el OECE.

Uso (con `python -I -X utf8`, `CORRUP_MEDIR` apuntando a los datos de `medir.py`):

  repartida.py alertas [carpeta]                cuenta las alertas de la candidata en todos los meses cargados
  repartida.py sellar <semilla> <n> <n_control> [carpeta] [--solo=SERVICIOS] [--tema=MANTENIMIENTO] [--excluir=llave.json,...] [--min-proveedores=4] [--max-proveedores=3] [--control-de=reglas]
                                                n alertas y n_control celdas que solo quitan los filtros nuevos,
                                                de la mitad de ajuste de `corrup-vinculos`, en una hoja ciega
  repartida.py abrir <carpeta de la muestra>    junta la revisión con la llave y aplica la regla de SPEC-0006

La hoja lleva nombres de entidades y descripciones y no sale del equipo; se publican el sello y el resultado.
"""
import csv, datetime, hashlib, json, math, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import medir  # noqa: E402

DATOS = medir.DATOS
IDENT = "fraccionamiento-repartido"
CANDIDATA = medir.RAIZ / "reglas"
# La misma partición que SPEC-0005. Su mitad de prueba ya se revisó; aquí se mide solo en la de ajuste, nunca mirada.
# Con bienes solos (v1), `objeto` vale siempre 'BIENES': la partición es la misma que se usó en SPEC-0006.
PARTICION = ("substr(md5('corrup-vinculos|' || entidad_ruc || '|' || objeto || '|' || tema || '|' || "
             "strftime(periodo, '%m/%Y')), 1, 1)")
MITAD = f"{PARTICION} < '8'"
CAJAS = {1: "dato incorrecto", 2: "sin pregunta", 3: "explicación inocente", 4: "pregunta en pie"}
NUNCA = "XQXNUNCAXQX"
CORTE = "\nSELECT NULL::VARCHAR AS ocid"


def celdas(c, carpeta, tabla, neutra=False):
    """Cada alerta con sus órdenes: el SQL de la regla hasta `celda`, y las órdenes que la forman.

    Con `neutra`, los filtros nuevos de SPEC-0006 (sin objeto, ya servido, emergencia) no quitan nada."""
    ficha, sql = medir.leer_regla(IDENT, carpeta)
    if neutra:
        p = ficha["parametros"]
        for nombre, nuevo in (("sin_objeto", f"^{NUNCA}$"), ("ya_servido", NUNCA), ("emergencia", NUNCA)):
            viejo = medir.parametro_sql(p[nombre])
            if sql.count(viejo) != 1:
                sys.exit(f"No se pudo neutralizar {nombre}.")
            sql = sql.replace(viejo, medir.parametro_sql(nuevo))
    # La v1 solo tiene bienes y no lleva `objeto` en la celda; la v2 sí.
    con_objeto = "entidad_ruc, objeto, tema, periodo" in sql
    clave, objeto = ("entidad_ruc, objeto, tema, periodo", "k.objeto") if con_objeto else ("entidad_ruc, tema, periodo", "'BIENES'")
    # La regla no guarda las descripciones; para la hoja se traen solo las de las órdenes de cada celda.
    c.execute(f"CREATE OR REPLACE TABLE {tabla} AS " + sql[:sql.index(CORTE)] + f""", o_con_texto AS (
          SELECT o.*, d.descripcion FROM o JOIN (
            SELECT entidad_ruc, proveedor_ruc, numero, min(descripcion) AS descripcion FROM orden
            WHERE (entidad_ruc, proveedor_ruc, numero) IN (
              SELECT (entidad_ruc, proveedor_ruc, numero) FROM o SEMI JOIN celda USING ({clave}))
            GROUP BY ALL) d USING (entidad_ruc, proveedor_ruc, numero)
        )
        SELECT k.entidad_ruc, {objeto} AS objeto, k.tema, k.periodo, k.entidad, k.tope, k.proveedores, k.n, k.s, m.ids,
               list({{'ruc': t.proveedor_ruc, 'numero': t.numero, 'emision': t.emision, 'monto': t.monto, 'descripcion': t.descripcion}}
                    ORDER BY t.proveedor_ruc, t.emision, t.numero) AS ordenes
        FROM celda k JOIN miembros m USING ({clave})
             JOIN o_con_texto t ON t.entidad_ruc = k.entidad_ruc AND t.tema = k.tema AND t.periodo = k.periodo
                  {"AND t.objeto = k.objeto" if con_objeto else ""}
                  -- Solo las órdenes que la regla suma: de los proveedores de la celda y, desde la v3, sin las de
                  -- mantenimiento que no nombran un vehículo (SPEC-0009: sin esto, la hoja mostraba órdenes ajenas).
                  AND list_contains(m.ids, 'PE-RUC-' || t.proveedor_ruc)
                  {"AND (t.objeto = 'BIENES' OR split_part(t.tema, ' ', 1) <> 'MANTENIMIENTO' OR t.vehiculo)" if "AS vehiculo" in sql else ""}
        GROUP BY ALL""")
    c.execute(f"""ALTER TABLE {tabla} ADD COLUMN clave VARCHAR;
        UPDATE {tabla} SET clave = left(md5(concat_ws('|', entidad_ruc, tema, strftime(periodo, '%Y-%m'), array_to_string(ids, ','))
                                            || CASE WHEN objeto = 'SERVICIOS' THEN '|servicios' ELSE '' END), 10)""")
    return ficha


def vista(c):
    archivos = sorted(str(p) for p in (DATOS / "ordenes").glob("*.parquet"))
    if not archivos:
        sys.exit("No hay órdenes: medir.py cargar 2024-01 2026-11")
    c.execute("CREATE OR REPLACE VIEW orden AS SELECT * FROM read_parquet([" + ", ".join(f"'{a}'" for a in archivos) + "])")


def alertas(carpeta=CANDIDATA):
    c = medir.conectar()
    ficha, tabla = medir.alertas(c, IDENT, carpeta)
    celdas(c, carpeta, "repartida_celda")
    (n_alertas, ids), = c.execute(f"SELECT count(*), count(DISTINCT id) FROM {tabla}").fetchall()
    (n_celdas, ajuste, proveedores_2, soles), = c.execute(
        f"SELECT count(*), count(*) FILTER ({MITAD}), count(*) FILTER (proveedores = 2), sum(s)::BIGINT FROM repartida_celda").fetchall()
    por_objeto = {o: [k, a] for o, k, a in c.execute(
        f"SELECT objeto, count(*), count(*) FILTER ({MITAD}) FROM repartida_celda GROUP BY 1 ORDER BY 1").fetchall()}
    if n_celdas != n_alertas:
        sys.exit(f"{n_celdas} celdas y {n_alertas} alertas: la reconstrucción no coincide con la regla.")
    resumen = {"regla": IDENT, "version": ficha["version"], "alertas": n_alertas, "ids_distintos": ids,
               "mitad_de_ajuste": ajuste, "con_2_proveedores": proveedores_2, "soles": soles,
               "por_objeto_total_y_ajuste": por_objeto}
    print(json.dumps(resumen, ensure_ascii=False))
    return resumen


def sellar(semilla, n, n_control, carpeta=CANDIDATA, solo_objeto=None, solo_tema=None, excluir=(), min_proveedores=None, max_proveedores=None,
           control_de=None):
    """Con `solo_objeto`, la candidata solo toma celdas de ese objeto (SPEC-0008 mide solo lo nuevo: servicios).

    Con `control_de` (la carpeta de la versión vigente), el control son las celdas que esa versión emite y la candidata
    ya no: lo que quitan los cambios nuevos (SPEC-0015). Sin él, lo que quitan los filtros de SPEC-0006."""
    destino = DATOS / "muestras" / f"{IDENT}-{semilla}"
    if destino.exists():
        sys.exit(f"{destino} ya existe: una muestra sellada no se rehace.")
    c = medir.conectar()
    vista(c)
    ficha = celdas(c, carpeta, "repartida_celda")
    if control_de:
        celdas(c, control_de, "repartida_neutra")
    else:
        celdas(c, carpeta, "repartida_neutra", neutra=True)
    # Control: lo que la candidata emitiría sin los filtros nuevos y con ellos deja de emitir.
    c.execute("""CREATE OR REPLACE TEMP TABLE repartida_control AS SELECT * FROM repartida_neutra x
        WHERE NOT EXISTS (SELECT 1 FROM repartida_celda k WHERE k.entidad_ruc = x.entidad_ruc AND k.tema = x.tema AND k.periodo = x.periodo)""")
    casos, poblacion = {}, {}
    # Celdas de muestras anteriores (anuladas o abiertas) que no deben volver a entrar.
    vistas = sorted({k for r in excluir for k in (d["clave"] for d in json.loads(Path(r).read_text(encoding="utf-8"))["casos"].values())})
    c.execute("CREATE OR REPLACE TEMP TABLE vista (clave VARCHAR)")
    if vistas:
        c.executemany("INSERT INTO vista VALUES (?)", [[k] for k in vistas])
    for rama, tabla, cuantos in (("candidata", "repartida_celda", n), ("control", "repartida_control", n_control)):
        filtro = f" AND objeto = '{solo_objeto}'" if solo_objeto and rama == "candidata" else ""
        if solo_tema and rama == "candidata":
            filtro += f" AND split_part(tema, ' ', 1) = '{solo_tema}'"
        filtro += " AND clave NOT IN (SELECT clave FROM vista)"
        if min_proveedores and rama == "candidata":
            filtro += f" AND proveedores >= {int(min_proveedores)}"
        if max_proveedores and rama == "candidata":
            filtro += f" AND proveedores <= {int(max_proveedores)}"
        poblacion[rama], = c.execute(f"SELECT count(*) FROM {tabla} WHERE {MITAD}{filtro}").fetchone()
        for f in c.execute(f"""SELECT clave, entidad, tema, strftime(periodo, '%m/%Y'), tope, n, s, proveedores, ordenes, objeto
                               FROM {tabla} WHERE {MITAD}{filtro} ORDER BY md5(? || '|' || clave) LIMIT ?""", [semilla, cuantos]).fetchall():
            casos[f[0]] = (rama, *f[1:])
    orden = sorted(casos, key=lambda k: hashlib.md5(f"{semilla}|hoja|{k}".encode()).hexdigest())
    numero = {k: f"R{i + 1:03}" for i, k in enumerate(orden)}
    hoja = [f"# Hoja ciega: SPEC-0006, semilla «{semilla}»", "",
            "No dice qué celdas emite la regla. Anota en `revision.csv` (caso,caja,nota) una caja por caso:", ""]
    hoja += [f"{k}. **{v}**" for k, v in CAJAS.items()]
    hoja += ["", "Criterio en docs/specs/SPEC-0006-compra-repartida.md (el de la confirmación de SPEC-0005). Sin nombres en la nota.", ""]
    for k in orden:
        _, entidad, tema, mes, tope, cuantas, total, proveedores, ordenes, objeto = casos[k]
        letras = {r: chr(ord("A") + i) for i, r in enumerate(sorted({o["ruc"] for o in ordenes}))}
        hoja += ["---", f"## {numero[k]}", f"Entidad: {entidad} · {objeto} · {mes}",
                 f"{cuantas} órdenes de {proveedores} proveedores sobre «{tema.lower()}» suman S/ {total:,.2f}; el límite por "
                 f"contrato menor es S/ {tope:,.0f}.", ""]
        for o in ordenes[:16]:
            hoja.append(f"- Proveedor {letras[o['ruc']]} · {o['emision']} · S/ {o['monto']:,.2f} · "
                        f"{' '.join((o['descripcion'] or '').split())[:240]}")
        if len(ordenes) > 16:
            hoja.append(f"- … y {len(ordenes) - 16} órdenes más.")
        hoja.append("")
    destino.mkdir(parents=True)
    (destino / "hoja.md").write_text("\n".join(hoja), encoding="utf-8")
    llave = {"casos": {numero[k]: {"clave": k, "rama": casos[k][0], "proveedores": casos[k][7]} for k in orden}}
    (destino / "llave.json").write_text(json.dumps(llave, indent=1, ensure_ascii=False), encoding="utf-8")
    donde = [f"objeto = '{solo_objeto}'"] if solo_objeto else []
    donde += [f"split_part(tema, ' ', 1) = '{solo_tema}'"] if solo_tema else []
    donde += [f"proveedores >= {int(min_proveedores)}"] if min_proveedores else []
    donde += [f"proveedores <= {int(max_proveedores)}"] if max_proveedores else []
    total, = c.execute("SELECT count(*) FROM repartida_celda" + (" WHERE " + " AND ".join(donde) if donde else "")).fetchone()
    meses = sorted(p.stem for p in (DATOS / "ordenes").glob("*.parquet"))
    sello = {"spec": "SPEC-0006 y siguientes", "regla": IDENT, "version": ficha["version"], "semilla": semilla,
             "n": n, "n_control": n_control, "solo_objeto": solo_objeto, "solo_tema": solo_tema, "excluidas": len(vistas), "min_proveedores": min_proveedores, "max_proveedores": max_proveedores,
             **({"control_de": relativa(control_de), "control_de_sha256": medir.huella_regla(IDENT, control_de)} if control_de else {}),
             "casos": len(orden), "mitad": f"ajuste: {MITAD}",
             "meses": f"{meses[0]} a {meses[-1]} ({len(meses)})", "alertas_totales": total,
             "poblacion_mitad_de_ajuste": poblacion, "regla_sha256": medir.huella_regla(IDENT, carpeta),
             "repartida_py_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
             "sha256_hoja": hashlib.sha256((destino / "hoja.md").read_bytes()).hexdigest(),
             "sha256_llave": hashlib.sha256((destino / "llave.json").read_bytes()).hexdigest(),
             "sellado": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")}
    (destino / "sello.json").write_text(json.dumps(sello, indent=1, ensure_ascii=False), encoding="utf-8")
    print(json.dumps(sello, indent=1, ensure_ascii=False))
    print(f"\nHoja: {destino / 'hoja.md'}. No abras llave.json hasta terminar la revisión.")


def relativa(carpeta):
    """La carpeta dentro del repositorio, si lo está; si no (una prueba en una carpeta temporal), tal cual."""
    ruta = Path(carpeta).resolve()
    return str(ruta.relative_to(medir.RAIZ)) if ruta.is_relative_to(medir.RAIZ) else str(ruta)


def fisher_una_cola(k1, n1, k2, n2):
    """P(X >= k1) con los márgenes fijos."""
    total, m = n1 + n2, k1 + k2
    return sum(math.comb(n1, x) * math.comb(n2, m - x) / math.comb(total, m) for x in range(k1, min(n1, m) + 1))


def decidir(alertas_totales, k, n):
    """La regla de SPEC-0006, fijada antes de sellar: (a) al menos 100 alertas; (b) 80 % o más de preguntas en pie
    y el extremo inferior del IC95 en 60 % o más. La comparación con el control es diagnóstica."""
    lo, _ = medir.clopper_pearson(k, n)
    a, b = alertas_totales >= 100, k / n >= 0.80 and lo >= 0.60
    veredicto = ("nace como experimental" if a and b else
                 "no nace: no aporta volumen" if not a else "no nace: la pregunta no se sostiene lo bastante")
    return veredicto, {"a_volumen": a, "b_precision": b, "ic95_bajo": round(lo, 3)}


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
    for rama in ("candidata", "control"):
        cajas = [int(revision[c]["caja"]) for c, d in llave.items() if d["rama"] == rama]
        k = cajas.count(4)
        resultado["ramas"][rama] = {"n": len(cajas), "cajas": {CAJAS[x]: cajas.count(x) for x in CAJAS},
                                    "pregunta_en_pie": [k, len(cajas), *[round(x, 3) for x in medir.clopper_pearson(k, len(cajas))]]
                                    if cajas else [0, 0, 0, 1]}
    k, n = resultado["ramas"]["candidata"]["pregunta_en_pie"][:2]
    kc, nc = resultado["ramas"]["control"]["pregunta_en_pie"][:2]
    resultado["veredicto"], resultado["criterios"] = decidir(sello["alertas_totales"], k, n)
    resultado["criterios"]["fisher_candidata_sobre_control"] = round(fisher_una_cola(k, n, kc, nc), 4) if nc else None
    for caso in sorted(llave):
        resultado["casos"].append({"caso": caso, **llave[caso], "caja": int(revision[caso]["caja"]),
                                   "nota": revision[caso]["nota"].strip()})
    (carpeta / "resultado.json").write_text(json.dumps(resultado, indent=1, ensure_ascii=False), encoding="utf-8")
    for rama, r in resultado["ramas"].items():
        kk, nn, lo, hi = r["pregunta_en_pie"]
        print(f"{rama}: pregunta en pie {kk}/{nn} = {kk / max(nn, 1):.0%} (IC95 {lo:.0%}–{hi:.0%}); {r['cajas']}")
    print(f"veredicto: {resultado['veredicto']} · {resultado['criterios']}")
    print(f"\nResultado sin nombres: {carpeta / 'resultado.json'}")


if __name__ == "__main__":
    a = sys.argv[1:]
    try:
        if a[:1] == ["alertas"] and len(a) <= 2:
            alertas(a[1] if len(a) == 2 else CANDIDATA)
        elif a[:1] == ["sellar"] and 4 <= len(a) <= 11:
            op = dict(x[2:].split("=", 1) for x in a[4:] if x.startswith("--"))
            resto = [x for x in a[4:] if not x.startswith("--")]
            sellar(a[1], int(a[2]), int(a[3]), resto[0] if resto else CANDIDATA, op.get("solo"), op.get("tema"),
                   [x for x in op.get("excluir", "").split(",") if x], op.get("min-proveedores"), op.get("max-proveedores"),
                   op.get("control-de"))
        elif a[:1] == ["abrir"] and len(a) == 2:
            abrir(a[1])
        else:
            sys.exit(__doc__)
    except medir.Bloqueo as e:
        sys.exit(f"DETENIDO: {e}")
