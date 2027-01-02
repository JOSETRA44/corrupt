-- SPEC-0035: una empresa oferta una y otra vez en la misma entidad junto al mismo ganador, y nunca gana ahí.
WITH gana AS (
  SELECT DISTINCT convocatoria, item, entidad_id, proveedor_id AS ganador
  FROM buena_pro
  WHERE estado IN ('Contratado', 'Consentido', 'Adjudicado') AND regexp_matches(tipo, {{procedimientos}}) AND proveedor_id IS NOT NULL
), postula AS (
  SELECT DISTINCT convocatoria, item, proveedor_id FROM oferta WHERE proveedor_id IS NOT NULL
), concurso AS (
  SELECT g.*, (SELECT count(DISTINCT p.proveedor_id) FROM postula p WHERE p.convocatoria = g.convocatoria AND p.item = g.item) AS postores
  FROM gana g
), pierde AS (
  -- Cada concurso en que la empresa ofertó, quién ganó y cuántos ofertaron.
  SELECT c.entidad_id, p.proveedor_id AS oferente, c.ganador, c.convocatoria, c.item, c.postores
  FROM concurso c JOIN postula p USING (convocatoria, item)
), oferente AS (
  -- Nunca ganó en esa entidad, pese a ofertar en muchos concursos.
  SELECT entidad_id, oferente, count(*) AS ofertas FROM pierde GROUP BY ALL
  HAVING count(*) >= {{ofertas}} AND count(*) FILTER (ganador = oferente) = 0
), par AS (
  SELECT d.entidad_id, d.oferente, d.ganador, count(*) AS con_el, o.ofertas, median(d.postores) AS postores, min(d.convocatoria) AS primera
  FROM pierde d JOIN oferente o USING (entidad_id, oferente)
  GROUP BY d.entidad_id, d.oferente, d.ganador, o.ofertas
  HAVING count(*) >= {{parte}} * o.ofertas AND median(d.postores) <= {{postores}}
), nombre AS (
  SELECT proveedor_id, min(proveedor) AS proveedor FROM buena_pro GROUP BY 1
), entidad AS (
  SELECT entidad_id, min(entidad) AS entidad, max(fecha) AS fecha FROM buena_pro GROUP BY 1
)
SELECT p.primera AS ocid, p.entidad_id, e.entidad, p.oferente || '+' || p.ganador AS sujeto_id,
       coalesce(no.proveedor, p.oferente) || ' y ' || coalesce(ng.proveedor, p.ganador) AS sujeto,
       p.con_el / p.ofertas AS valor, {{parte}} AS referencia,
       concat('Ofertó en ', p.ofertas, ' concursos de la entidad y no ganó ninguno; en ', p.con_el, ' ganó la misma empresa.') AS detalle,
       NULL::DOUBLE AS monto, e.fecha
FROM par p JOIN entidad e USING (entidad_id) LEFT JOIN nombre no ON no.proveedor_id = p.oferente LEFT JOIN nombre ng ON ng.proveedor_id = p.ganador
