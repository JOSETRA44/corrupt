-- SPEC-0033: dos empresas que ofertan juntas una y otra vez en la misma entidad y se turnan la buena pro.
WITH gana AS (
  SELECT DISTINCT convocatoria, item, entidad_id, proveedor_id AS ganador
  FROM buena_pro
  WHERE estado IN ('Contratado', 'Consentido', 'Adjudicado') AND regexp_matches(tipo, {{procedimientos}}) AND proveedor_id IS NOT NULL
), postula AS (
  SELECT DISTINCT convocatoria, item, proveedor_id FROM oferta WHERE proveedor_id IS NOT NULL
), junta AS (
  -- Cada concurso (convocatoria e ítem) en que ofertaron las dos, y quién ganó.
  SELECT g.entidad_id, x.proveedor_id AS a, y.proveedor_id AS b, g.convocatoria, g.item, g.ganador
  FROM gana g JOIN postula x USING (convocatoria, item) JOIN postula y USING (convocatoria, item)
  WHERE x.proveedor_id < y.proveedor_id
), par AS (
  SELECT entidad_id, a, b, count(*) AS juntas, count(*) FILTER (ganador = a) AS gana_a, count(*) FILTER (ganador = b) AS gana_b,
         min(convocatoria) AS primera
  FROM junta GROUP BY ALL
  HAVING count(*) >= {{juntas}} AND count(*) FILTER (ganador = a) >= {{turnos}} AND count(*) FILTER (ganador = b) >= {{turnos}}
     AND count(*) FILTER (ganador IN (a, b)) >= {{parte}} * count(*)
), nombre AS (
  SELECT proveedor_id, min(proveedor) AS proveedor FROM buena_pro GROUP BY 1
), entidad AS (
  SELECT entidad_id, min(entidad) AS entidad, sum(adjudicado) AS monto, max(fecha) AS fecha FROM buena_pro GROUP BY 1
)
SELECT p.primera AS ocid, p.entidad_id, e.entidad, p.a || '+' || p.b AS sujeto_id, na.proveedor || ' y ' || nb.proveedor AS sujeto,
       (p.gana_a + p.gana_b) / p.juntas AS valor, {{parte}} AS referencia,
       concat('Ofertaron juntas en ', p.juntas, ' concursos de la entidad: una ganó ', p.gana_a, ' y la otra ', p.gana_b, '.') AS detalle,
       NULL::DOUBLE AS monto, e.fecha
FROM par p JOIN entidad e USING (entidad_id) JOIN nombre na ON na.proveedor_id = p.a JOIN nombre nb ON nb.proveedor_id = p.b
