-- SPEC-0023: la misma empresa gana una y otra vez como única ofertante el mismo rubro de la misma entidad.
-- Un proceso cuenta como de único ofertante si en todos sus ítems adjudicados ofertó una sola empresa (SPEC-0001, tabla `oferta`).
WITH convocada AS MATERIALIZED (
  -- El id de la adjudicación empieza por la convocatoria que se adjudicó.
  SELECT DISTINCT ocid, split_part(adjudicacion_id, '-', 1) AS convocatoria FROM adjudicacion
), por_item AS MATERIALIZED (
  SELECT convocatoria, item, count(DISTINCT proveedor_id) AS ofertas FROM oferta GROUP BY ALL
), rubro AS MATERIALIZED (
  -- El rubro es la familia UNSPSC (4 cifras) del ítem de mayor monto; en un empate decide el código.
  SELECT ocid, arg_max(left(unspsc, 4), (coalesce(monto, 0), unspsc)) AS rubro FROM item WHERE unspsc IS NOT NULL GROUP BY ocid
), ganador AS MATERIALIZED (
  SELECT ocid, arg_max(proveedor_id, (coalesce(monto, 0), proveedor_id)) AS id,
         arg_max(proveedor, (coalesce(monto, 0), proveedor_id, proveedor)) AS nombre,
         sum(monto::DECIMAL(38, 6)) FILTER (moneda = 'PEN')::DOUBLE AS monto, min(fecha) AS fecha
  FROM adjudicacion GROUP BY ocid
), caso AS MATERIALIZED (
  SELECT p.ocid, p.entidad_id, p.entidad, p.metodo, p.categoria, p.publicado, r.rubro, max(i.ofertas) = 1 AS solo
  FROM proceso p JOIN convocada c USING (ocid) JOIN por_item i USING (convocatoria) JOIN rubro r USING (ocid)
  WHERE regexp_matches(p.metodo, {{metodos}}) GROUP BY ALL
), compra AS MATERIALIZED (
  SELECT k.*, g.id, g.nombre, g.monto, g.fecha FROM caso k JOIN ganador g USING (ocid)
), total AS (
  SELECT entidad_id, rubro, count(*) AS procesos FROM compra GROUP BY ALL
)
SELECT NULL::VARCHAR AS ocid, c.entidad_id, min(c.entidad) AS entidad, c.id AS sujeto_id, min(c.nombre) AS sujeto,
       count(*)::DOUBLE AS valor, any_value(t.procesos)::DOUBLE AS referencia,
       concat('Ganó como única ofertante ', count(*), ' de los ', any_value(t.procesos), ' procesos del rubro UNSPSC ', c.rubro, ' de la entidad, entre el ',
              strftime(min(c.publicado), '%d/%m/%Y'), ' y el ', strftime(max(c.publicado), '%d/%m/%Y'), '. Procesos: ',
              array_to_string(list_slice(list(c.ocid ORDER BY c.publicado DESC, c.ocid), 1, 12), ', '), '.') AS detalle,
       sum(c.monto::DECIMAL(38, 6))::DOUBLE AS monto, max(c.fecha) AS fecha
FROM compra c JOIN total t USING (entidad_id, rubro)
WHERE c.solo
GROUP BY c.entidad_id, c.id, c.rubro
HAVING count(*) >= {{minimo_veces}} AND count(*) >= {{parte_minima}} * any_value(t.procesos)
   -- Varios tramos o ítems convocados a la vez son una sola decisión: se pide que se repita en el tiempo.
   AND date_diff('day', min(c.publicado), max(c.publicado)) >= {{dias_minimos}}
