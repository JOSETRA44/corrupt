-- Cada adjudicación a un proveedor que figura en la lista de sanciones, solo o como integrante de un consorcio, y cada
-- sanción que regía el día de la buena pro.
WITH gano AS (
  SELECT ocid, proveedor_id, proveedor, NULL AS consorcio, monto, moneda, fecha, NULL::DATE AS presentada FROM adjudicacion
  UNION ALL
  -- SPEC-0026: un consorcio gana con un código, no con un RUC; sus integrantes vienen en otro archivo.
  SELECT a.ocid, c.integrante_id, c.integrante, concat(a.proveedor, ' (', substr(a.proveedor_id, 8), ')'), a.monto, a.moneda, a.fecha, o.presentada
  FROM adjudicacion a JOIN (SELECT consorcio_id, integrante_id, min(integrante) AS integrante FROM consorcio GROUP BY ALL) c
    ON c.consorcio_id = a.proveedor_id AND c.integrante_id <> a.proveedor_id
  -- Sin la fecha de la oferta no se sabe si la sanción ya regía al presentarla: no se alerta.
  JOIN (SELECT convocatoria, proveedor_id, min(presentada) AS presentada FROM oferta GROUP BY ALL) o
    ON o.proveedor_id = a.proveedor_id AND o.convocatoria = split_part(a.adjudicacion_id, '-', 1)
), ganada AS (
  SELECT a.ocid, p.entidad_id, p.entidad, a.proveedor_id, min(a.proveedor) AS proveedor, min(a.consorcio) AS consorcio, a.fecha, min(a.presentada) AS presentada,
         sum(DISTINCT a.monto) FILTER (a.moneda = 'PEN') AS monto
  FROM gano a JOIN proceso p USING (ocid)
  WHERE substr(a.proveedor_id, 8) IN (SELECT ruc FROM sancion)
  GROUP BY a.ocid, p.entidad_id, p.entidad, a.proveedor_id, a.consorcio IS NULL, a.fecha
), regia AS (
  SELECT DISTINCT g.ocid, g.proveedor_id, g.fecha, s.resolucion, s.inicio, s.fin
  FROM ganada g JOIN sancion s ON s.ruc = substr(g.proveedor_id, 8) AND g.fecha >= s.inicio AND (s.fin IS NULL OR g.fecha <= s.fin)
    AND (g.presentada IS NULL OR g.presentada >= s.inicio)
), resumen AS (
  -- De cada sanción, solo lo que trae la lista: una sin fecha de fin no hereda la de otra (DT-014).
  -- El orden fijo hace que el texto, y con él el id, no dependa del orden de las filas.
  SELECT ocid, proveedor_id, fecha, count(*) AS n, max(inicio) AS ultima,
         string_agg(concat(coalesce(resolucion, 'resolución sin número'), ', desde ', inicio,
                           CASE WHEN fin IS NULL THEN ', sin fecha de fin en la lista' ELSE concat(' hasta ', fin) END),
                    '; ' ORDER BY inicio, resolucion, fin) AS sanciones
  FROM regia GROUP BY ALL
)
SELECT g.ocid, g.entidad_id, g.entidad, g.proveedor_id AS sujeto_id, g.proveedor AS sujeto,
       date_diff('day', r.ultima, g.fecha)::DOUBLE AS valor, 0.0 AS referencia,
       concat('Buena pro el ', g.fecha, CASE WHEN g.consorcio IS NOT NULL THEN concat(' como integrante de ', g.consorcio) END, '; ese día ',
              CASE WHEN r.n = 1 THEN 'regía 1 sanción: ' ELSE concat('regían ', r.n, ' sanciones: ') END, r.sanciones, '.') AS detalle,
       g.monto, g.fecha
FROM ganada g JOIN resumen r USING (ocid, proveedor_id, fecha)
