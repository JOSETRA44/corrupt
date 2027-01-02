-- SPEC-0024: una sola empresa ofertó donde, en compras parecidas de otras entidades, eso casi nunca pasa.
-- Un proceso cuenta como de único ofertante si en todos sus ítems adjudicados ofertó una sola empresa (SPEC-0001, tabla `oferta`).
WITH convocada AS MATERIALIZED (
  -- El id de la adjudicación empieza por la convocatoria que se adjudicó.
  SELECT DISTINCT ocid, split_part(adjudicacion_id, '-', 1) AS convocatoria FROM adjudicacion
), por_item AS MATERIALIZED (
  SELECT convocatoria, item, count(DISTINCT proveedor_id) AS ofertas FROM oferta GROUP BY ALL
), objeto AS MATERIALIZED (
  -- El tema son las dos primeras palabras con contenido de la descripción, en singular: «RENOVACIÓN DE PUENTE; EN EL CAMINO…» → RENOVACION PUENTE.
  SELECT ocid, array_to_string(list_slice(list_transform(list_filter(regexp_extract_all(regexp_replace(upper(strip_accents(descripcion)), {{destino}}, ''), '[A-ZÑ]{4,}'),
           lambda t: NOT regexp_matches(t, {{palabras_genericas}})), lambda t: regexp_replace(t, '(S|ES)$', '')), 1, 2), ' ') AS tema
  FROM proceso
), ganador AS MATERIALIZED (
  SELECT ocid, arg_max(proveedor_id, (coalesce(monto, 0), proveedor_id)) AS id,
         arg_max(proveedor, (coalesce(monto, 0), proveedor_id, proveedor)) AS nombre,
         sum(monto::DECIMAL(38, 6)) FILTER (moneda = 'PEN')::DOUBLE AS monto, min(fecha) AS fecha
  FROM adjudicacion GROUP BY ocid
), caso AS MATERIALIZED (
  SELECT p.ocid, p.entidad_id, p.entidad, p.metodo, p.categoria, p.publicado, r.tema, max(i.ofertas) = 1 AS solo
  FROM proceso p JOIN convocada c USING (ocid) JOIN por_item i USING (convocatoria) JOIN objeto r USING (ocid)
  WHERE r.tema LIKE '% %' AND regexp_matches(p.metodo, {{metodos}}) GROUP BY ALL
), pares AS (
  SELECT *, count(*) OVER todos - count(*) OVER propios AS comparables,
            count(*) FILTER (solo) OVER todos - count(*) FILTER (solo) OVER propios AS solos
  FROM caso WINDOW todos AS (PARTITION BY metodo, categoria, tema), propios AS (PARTITION BY metodo, categoria, tema, entidad_id)
)
SELECT p.ocid, p.entidad_id, p.entidad, g.id AS sujeto_id, g.nombre AS sujeto, 1.0 AS valor, p.solos::DOUBLE / p.comparables AS referencia,
       concat('Ofertó una sola empresa. En ', p.comparables, ' procesos comparables de otras entidades (mismo método y objeto «', lower(p.tema),
              '») eso pasó en ', p.solos, ' (', round(100.0 * p.solos / p.comparables)::INT, ' %).') AS detalle,
       g.monto, g.fecha
FROM pares p JOIN ganador g USING (ocid)
WHERE p.solo AND p.comparables >= {{minimo_comparables}} AND p.solos <= {{tasa_maxima}} * p.comparables
