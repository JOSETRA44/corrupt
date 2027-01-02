"""SPEC-0007: repetición humana de casos ya revisados por el agente, para medir el acuerdo. Sin red y sin el binario.

Uso (con `python -I -X utf8`, `CORRUP_MEDIR` apuntando a los datos de `medir.py`):

  repetir.py preparar <semilla> [n] [--partes=A,B|C|D|E|F|G|H]
                                      n casos (20 por defecto) de cada muestra revisada de REGLAS, en una hoja nueva,
                                      barajados y sin las cajas ni las notas del agente
  repetir.py abrir <carpeta>          junta la revisión de la persona con la llave: acuerdo, kappa y precisión

La hoja reutiliza el texto de cada caso tal como lo vio el agente (la hoja sellada original, que no sale del equipo)
y lleva nombres de entidades: no se publica. Se publican el sello y el resultado sin nombres.
"""
import csv, datetime, hashlib, json, re, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import medir  # noqa: E402

DATOS = medir.DATOS
PUBLICADAS = medir.RAIZ / "docs" / "muestras"
# Regla, muestra sellada, qué casos entran, letra de la parte y criterio que la persona debe aplicar.
REGLAS = [
    ("fraccionamiento", "fraccionamiento-spec0002-fraccionamiento-1", lambda c: "v2" in c.get("versiones", []), "A",
     "docs/specs/SPEC-0002-validar-reglas.md, fase 1 (Protocolo, cajas)"),
    ("fraccionamiento-repartido", "fraccionamiento-repartido-spec0006-repartida-1", lambda c: c.get("rama") == "candidata", "B",
     "docs/specs/SPEC-0005-vinculos.md, Confirmación (criterio de «misma necesidad», reglas 1 a 8)"),
    # SPEC-0011 pasó por un solo caso: es donde más vale la repetición. Va aparte (--partes=C) para que la hoja 1 no cambie.
    ("fraccionamiento-repartido v5, de 4 a 6 proveedores", "fraccionamiento-repartido-spec0011-v5-1", lambda c: c.get("rama") == "candidata",
     "C", "docs/specs/SPEC-0005-vinculos.md, Confirmación (criterio de «misma necesidad», reglas 1 a 8)"),
    # SPEC-0014: la regla nueva pasó por tres casos y su criterio suma la regla 9. Va aparte (--partes=D), como la C.
    ("fraccionamiento-corte-de-mes", "fraccionamiento-corte-de-mes-spec0014-corte-v2-1", lambda c: c.get("rama") == "candidata",
     "D", "docs/specs/SPEC-0013-corte-de-mes.md, Protocolo (cajas y criterio: reglas 1 a 9, con un solo proveedor)"),
    # SPEC-0017: la regla del cruce (varios proveedores y cambio de mes), también por tres casos. Aparte (--partes=E).
    ("fraccionamiento-repartido-corte-de-mes", "fraccionamiento-repartido-corte-de-mes-spec0017-rcorte-1", lambda c: c.get("rama") == "candidata",
     "E", "docs/specs/SPEC-0017-repartida-corte-de-mes.md, Protocolo (cajas y criterio: reglas 1 a 8 de SPEC-0005 y la 9 de SPEC-0013)"),
    # SPEC-0034 a SPEC-0036: las tres reglas de competencia entre oferentes, con solo CONOSCE. Una parte cada una (F, G, H).
    ("ganadores-se-turnan v2", "ganadores-se-turnan-spec0034-turnos-v2-1", lambda c: True,
     "F", "docs/specs/SPEC-0034-ganadores-se-turnan-v2.md, Protocolo (cajas de SPEC-0033; el número de postores no es explicación)"),
    ("oferta-de-resguardo", "oferta-de-resguardo-spec0035-resguardo-1", lambda c: True,
     "G", "docs/specs/SPEC-0035-oferta-de-resguardo.md, Protocolo (cajas y criterio)"),
    ("consorcio-y-oferta-propia", "consorcio-y-oferta-propia-spec0036-consorcio-1", lambda c: True,
     "H", "docs/specs/SPEC-0036-consorcio-y-oferta-propia.md, Protocolo (cajas y criterio). Si puedes, abre el acta del ítem en el "
          "SEACE con tu navegador y anota en la nota «acta: dos ofertas», «acta: una» o «acta: no vista»"),
]
PARTES_POR_DEFECTO = ("A", "B")
CAJAS = {1: "dato incorrecto", 2: "regla mal aplicada o sin pregunta", 3: "explicación inocente visible", 4: "pregunta en pie"}
# Regla de SPEC-0007, fijada antes de que nadie revise: la medida del agente se da por repetida si la persona
# coincide en «pregunta en pie o no» en al menos 17 de 20 casos (85 %).
MINIMO_ACUERDO = 0.85


def bloques(hoja):
    """Cada caso de una hoja sellada, por su número: desde «## X001» hasta la siguiente línea «---»."""
    partes, actual, nombre = {}, [], None
    for linea in hoja.splitlines():
        m = re.fullmatch(r"## ([A-Z]\d{3})", linea.strip())
        if m:
            if nombre:
                partes[nombre] = actual
            nombre, actual = m.group(1), []
        elif linea.strip() == "---":
            if nombre:
                partes[nombre], nombre, actual = actual, None, []
        elif nombre:
            actual.append(linea)
    if nombre:
        partes[nombre] = actual
    return partes


def preparar(semilla, n=20, partes=PARTES_POR_DEFECTO):
    destino = DATOS / "muestras" / f"repeticion-{semilla}"
    if destino.exists():
        sys.exit(f"{destino} ya existe: una hoja sellada no se rehace.")
    hoja = [f"# Repetición humana, semilla «{semilla}»", "",
            "Casos que ya revisó un agente. No se muestra lo que decidió. Lee cada caso y anota en `revision.csv`",
            "(caso,caja,nota) una caja por caso, con el criterio que indica cada parte. La nota no lleva nombres.", ""]
    hoja += [f"{k}. **{v}**" for k, v in CAJAS.items()]
    llave, origen = {}, {}
    for regla, muestra, entra, letra, criterio in (r for r in REGLAS if r[3] in partes):
        resultado = json.loads((PUBLICADAS / f"{muestra}.resultado.json").read_text(encoding="utf-8"))
        texto = bloques((DATOS / "muestras" / muestra / "hoja.md").read_text(encoding="utf-8"))
        casos = sorted((c for c in resultado["casos"] if entra(c)),
                       key=lambda c: hashlib.md5(f"{semilla}|{regla}|{c['clave']}".encode()).hexdigest())[:n]
        if len(casos) < n:
            sys.exit(f"{muestra}: solo hay {len(casos)} casos.")
        hoja += ["", f"# Parte {letra}: `{regla}`", "", f"Criterio: {criterio}.", ""]
        for i, c in enumerate(casos, 1):
            numero = f"{letra}{i:02}"
            if c["caso"] not in texto:
                sys.exit(f"{muestra}: la hoja sellada no tiene el caso {c['caso']}.")
            hoja += ["---", f"## {numero}", *texto[c["caso"]], ""]
            llave[numero] = {"regla": regla, "muestra": muestra, "caso": c["caso"], "clave": c["clave"], "caja_agente": c["caja"]}
        origen[regla] = {"muestra": muestra, "sello_sha256": hashlib.sha256((PUBLICADAS / f"{muestra}.sello.json").read_bytes()).hexdigest()}
    destino.mkdir(parents=True)
    (destino / "hoja.md").write_text("\n".join(hoja) + "\n", encoding="utf-8")
    (destino / "llave.json").write_text(json.dumps({"casos": llave}, indent=1, ensure_ascii=False), encoding="utf-8")
    with open(destino / "revision.csv", "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        w.writerow(["caso", "caja", "nota"])
        w.writerows([k, "", ""] for k in llave)
    sello = {"spec": "SPEC-0007", "semilla": semilla, "n_por_regla": n, "casos": len(llave), "origen": origen,
             **({"partes": list(partes)} if tuple(partes) != PARTES_POR_DEFECTO else {}),
             "minimo_acuerdo": MINIMO_ACUERDO,
             "repetir_py_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
             "sha256_hoja": hashlib.sha256((destino / "hoja.md").read_bytes()).hexdigest(),
             "sha256_llave": hashlib.sha256((destino / "llave.json").read_bytes()).hexdigest(),
             "sellado": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")}
    (destino / "sello.json").write_text(json.dumps(sello, indent=1, ensure_ascii=False), encoding="utf-8")
    print(json.dumps(sello, indent=1, ensure_ascii=False))
    print(f"\nHoja para la persona: {destino / 'hoja.md'}; plantilla: {destino / 'revision.csv'}. No abras llave.json.")


def kappa(pares):
    """Kappa de Cohen para dos juicios binarios (pregunta en pie o no)."""
    n = len(pares)
    po = sum(a == b for a, b in pares) / n
    pa, pb = sum(a for a, _ in pares) / n, sum(b for _, b in pares) / n
    pe = pa * pb + (1 - pa) * (1 - pb)
    return 1.0 if pe == 1 else (po - pe) / (1 - pe)


def abrir(carpeta):
    carpeta = Path(carpeta)
    sello = json.loads((carpeta / "sello.json").read_text(encoding="utf-8"))
    if hashlib.sha256((carpeta / "llave.json").read_bytes()).hexdigest() != sello["sha256_llave"]:
        sys.exit("La llave no coincide con el sello: la repetición no vale.")
    llave = json.loads((carpeta / "llave.json").read_text(encoding="utf-8"))["casos"]
    with open(carpeta / "revision.csv", encoding="utf-8", newline="") as f:
        revision = {r["caso"].strip(): r for r in csv.DictReader(f)}
    faltan = [c for c in llave if not (revision.get(c, {}).get("caja") or "").strip()]
    if faltan or set(revision) != set(llave) or any(int(r["caja"]) not in CAJAS for r in revision.values()):
        sys.exit(f"Faltan casos o hay cajas no válidas: {', '.join(faltan) or 'revisa revision.csv'}")
    resultado = {"sello": sello, "reglas": {}, "desacuerdos": []}
    for regla in dict.fromkeys(d["regla"] for d in llave.values()):
        casos = [(c, d) for c, d in llave.items() if d["regla"] == regla]
        pares = [(int(revision[c]["caja"]) == 4, d["caja_agente"] == 4) for c, d in casos]
        n, acuerdo = len(pares), sum(a == b for a, b in pares)
        persona, agente = sum(a for a, _ in pares), sum(b for _, b in pares)
        resultado["reglas"][regla] = {
            "n": n, "acuerdo": [acuerdo, n, *[round(x, 3) for x in medir.clopper_pearson(acuerdo, n)]],
            "kappa": round(kappa(pares), 3),
            "pregunta_en_pie_persona": [persona, n, *[round(x, 3) for x in medir.clopper_pearson(persona, n)]],
            "pregunta_en_pie_agente": [agente, n],
            "veredicto": "repetida" if acuerdo / n >= MINIMO_ACUERDO else "en duda"}
        resultado["desacuerdos"] += [{"caso": c, "regla": regla, "muestra_caso": d["caso"], "clave": d["clave"],
                                      "caja_persona": int(revision[c]["caja"]), "caja_agente": d["caja_agente"],
                                      "nota": revision[c]["nota"].strip()}
                                     for c, d in casos if (int(revision[c]["caja"]) == 4) != (d["caja_agente"] == 4)]
    (carpeta / "resultado.json").write_text(json.dumps(resultado, indent=1, ensure_ascii=False), encoding="utf-8")
    for regla, r in resultado["reglas"].items():
        k, n, lo, hi = r["acuerdo"]
        p, _, plo, phi = r["pregunta_en_pie_persona"]
        print(f"{regla}: acuerdo {k}/{n} (IC95 {lo:.0%}–{hi:.0%}), kappa {r['kappa']}; pregunta en pie según la persona "
              f"{p}/{n} (IC95 {plo:.0%}–{phi:.0%}), según el agente {r['pregunta_en_pie_agente'][0]}/{n}: {r['veredicto']}")
    print(f"\nResultado sin nombres: {carpeta / 'resultado.json'}")


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[:1] == ["preparar"] and 2 <= len(a) <= 4:
        op = [x for x in a[2:] if x.startswith("--partes=")]
        num = [x for x in a[2:] if not x.startswith("--")]
        preparar(a[1], int(num[0]) if num else 20, tuple(op[0][9:].split(",")) if op else PARTES_POR_DEFECTO)
    elif a[:1] == ["abrir"] and len(a) == 2:
        abrir(a[1])
    else:
        sys.exit(__doc__)
