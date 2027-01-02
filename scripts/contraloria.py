"""¿Ven las reglas de fraccionamiento lo que la Contraloría ya encontró? (SPEC-0029)
Uso: python -I -X utf8 scripts/contraloria.py
Control: otras entidades que compraron lo mismo por un monto parecido (entre la mitad y el doble)."""
import json, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from ejecutar_regla import RAIZ, sql

CONSULTA = """
WITH o AS (
  SELECT entidad_ruc, year(emision) AS anio, count(*) AS n, sum(monto) AS total FROM orden
  WHERE tipo LIKE 'Contrataciones hasta 8 UIT%' AND estado <> 'Anulada' AND moneda = 'Nuevos Soles' AND year(emision) BETWEEN 2024 AND 2026 {anios}
    AND regexp_matches(upper(strip_accents(descripcion)), '{objeto}') GROUP BY ALL
), visible AS (
  -- Lo mínimo para hablar de fraccionamiento: dos órdenes del año que juntas pasan de 8 UIT.
  SELECT entidad_ruc, max(total) AS total FROM o
  WHERE n >= 2 AND total > 8 * CASE anio WHEN 2024 THEN 5150 WHEN 2025 THEN 5350 ELSE 5500 END GROUP BY 1
), alertada AS (
  SELECT DISTINCT substr(entidad_id, 8) AS entidad_ruc FROM alerta
  WHERE regla LIKE 'fraccionamiento%' AND regexp_matches(upper(strip_accents(detalle)), '{objeto}') {anios_alerta}
), caso AS (SELECT total FROM visible WHERE entidad_ruc = '{ruc}')
SELECT (SELECT count(*) FROM caso) AS visible, (SELECT count(*) FROM alertada WHERE entidad_ruc = '{ruc}') AS detectado,
  count(*) AS controles, count(a.entidad_ruc) AS controles_alertados
FROM visible v LEFT JOIN alertada a USING (entidad_ruc)
WHERE v.entidad_ruc <> '{ruc}' AND v.total BETWEEN (SELECT total FROM caso) / 2 AND (SELECT total FROM caso) * 2"""


def medir(c):
    lista = ", ".join(map(str, c["anios"] or []))
    return c, sql(CONSULTA.format(ruc=c["ruc"], objeto=c["objeto"], anios=f"AND year(emision) IN ({lista})" if lista else "",
                                  anios_alerta=f"AND year(fecha) IN ({lista})" if lista else ""))[0]


if __name__ == "__main__":
    casos = json.loads((RAIZ / "casos/contraloria.json").read_text(encoding="utf-8"))
    visibles = detectados = 0
    tasas = []
    with ThreadPoolExecutor(2) as hilos:
        for c, r in hilos.map(medir, casos):
            estado = "no visible" if not r["visible"] else "DETECTADO" if r["detectado"] else "SE ESCAPA"
            if r["visible"]:
                visibles += 1
                detectados += bool(r["detectado"])
                if r["controles"]:
                    tasas.append(r["controles_alertados"] / r["controles"])
            print(f"{estado:<11} {c['informe']:<24} {c['objeto'][:34]:<35} control {r['controles_alertados']}/{r['controles']}")
    print(f"\n{len(casos)} informes, {visibles} visibles, {detectados} detectados; en entidades de control, {100 * sum(tasas) / max(len(tasas), 1):.0f} % de media")
