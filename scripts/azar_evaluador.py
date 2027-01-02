"""¿Gana un proveedor con cierto evaluador más de lo que daría el azar? (SPEC-0028). No imprime nombres.

Baraja los comités enteros entre concursos de la misma entidad, familia de bien y año, y cuenta cuántas parejas salen.
Uso: python -I -X utf8 scripts/azar_evaluador.py [barajadas]
"""
import collections, pathlib, random, re, sys, unicodedata

sys.path.insert(0, str(pathlib.Path(__file__).parent))
from ejecutar_regla import sql

CONCURSOS, VICTORIAS, PARTE, SIN, PARTE_SIN, SEMILLA = 5, 4, 0.5, 5, 0.2, "spec0028-1"
PARTES = 24


def leer(consulta):
    filas = []
    for h in range(PARTES):
        f = sql(consulta.format(n=PARTES, h=h))
        assert len(f) < 10000, "la consulta se corta en 10 000 filas: sube PARTES"
        filas += f
    return filas


def persona(nombre):
    plano = unicodedata.normalize("NFD", nombre.upper())
    return " ".join(sorted(re.findall("[A-Z]+", "".join(c for c in plano if not unicodedata.combining(c)))))


def contar(grupos):
    """Parejas (entidad, familia, proveedor) que cumplen los umbrales. Cada grupo: lista de (año, ganadores, comité)."""
    total = set()
    for clave, cs in grupos.items():
        evaluo = collections.defaultdict(list)
        for i, (_, _, comite) in enumerate(cs):
            for p in comite:
                evaluo[p].append(i)
        for con in evaluo.values():
            if len(con) < CONCURSOS:
                continue
            gana = collections.Counter(g for i in con for g in cs[i][1])
            anios, dentro = {cs[i][0] for i in con}, set(con)
            sin = [c for i, c in enumerate(cs) if i not in dentro and c[0] in anios]
            if len(sin) < SIN:
                continue
            for g, v in gana.items():
                if v >= VICTORIAS and v >= PARTE * len(con) and sum(g in c[1] for c in sin) <= PARTE_SIN * len(sin):
                    total.add((clave, g))
    return total


def barajar(grupos, azar):
    nuevo = {}
    for clave, cs in grupos.items():
        por_anio = collections.defaultdict(list)
        for i, c in enumerate(cs):
            por_anio[c[0]].append(i)
        lista = list(cs)
        for ids in por_anio.values():
            comites = [cs[i][2] for i in ids]
            azar.shuffle(comites)
            for i, comite in zip(ids, comites):
                lista[i] = (cs[i][0], cs[i][1], comite)
        nuevo[clave] = lista
    return nuevo


def cargar():
    filtro = "regexp_matches(p.metodo, 'Licitaci|Concurso|Adjudicaci.n Simpl')"
    ganadores, datos = collections.defaultdict(set), {}
    for f in leer(f"""SELECT split_part(a.adjudicacion_id, '-', 1) AS conv, p.entidad_id AS ent, a.proveedor_id AS prov, any_value(year(p.publicado)) AS anio,
            any_value(i.fam) AS fam FROM adjudicacion a JOIN proceso p USING (ocid)
            JOIN (SELECT ocid, mode(left(unspsc, 4) ORDER BY unspsc) AS fam FROM item WHERE unspsc IS NOT NULL GROUP BY 1) i USING (ocid)
            WHERE {filtro} AND hash(a.ocid) % {{n}} = {{h}} GROUP BY ALL"""):
        ganadores[f["conv"]].add(f["prov"])
        datos[f["conv"]] = (f["ent"], f["fam"], f["anio"])
    comites = collections.defaultdict(set)
    for f in leer("""SELECT convocatoria AS conv, string_agg(integrante, '|') AS quienes FROM comite
            WHERE hash(convocatoria) % {n} = {h} GROUP BY 1"""):
        comites[f["conv"]] = {persona(x) for x in f["quienes"].split("|")}
    grupos = collections.defaultdict(list)
    for conv, (ent, fam, anio) in sorted(datos.items()):
        if conv in comites:
            grupos[ent, fam].append((anio, ganadores[conv], comites[conv]))
    # Solo cuentan los grupos donde algún proveedor podría cumplir los umbrales: no cambia el resultado, lo acelera.
    return {k: cs for k, cs in grupos.items() if len(cs) >= CONCURSOS + SIN
            and max(collections.Counter(g for c in cs for g in c[1]).values()) >= VICTORIAS}


if __name__ == "__main__":
    n = int(sys.argv[1]) if len(sys.argv) > 1 else 200
    grupos, azar = cargar(), random.Random(SEMILLA)
    real = len(contar(grupos))
    print(f"grupos {len(grupos)}, concursos {sum(map(len, grupos.values()))}; parejas reales: {real}", flush=True)
    falsas = sorted(len(contar(barajar(grupos, azar))) for _ in range(n))
    media = sum(falsas) / n
    print(f"al azar ({n} barajadas): media {media:.1f}, de {falsas[0]} a {falsas[-1]}")
    print(f"razón {real / media if media else float('inf'):.2f}; p = {(1 + sum(f >= real for f in falsas)) / (n + 1):.4f}")
