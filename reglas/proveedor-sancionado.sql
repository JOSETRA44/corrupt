SELECT a.ocid, p.entidad_id, p.entidad, a.proveedor_id AS sujeto_id, min(a.proveedor) AS sujeto,
       date_diff('day', max(s.inicio), a.fecha)::DOUBLE AS valor, 0.0 AS referencia,
       concat('Buena pro el ', a.fecha, '; sanción desde ', max(s.inicio), ' hasta ',
              coalesce(max(s.fin)::VARCHAR, 'definitiva'), -- Dos resoluciones del mismo día: la de nombre mayor, no la que aparezca primero.
              ' (', arg_max(s.resolucion, (s.inicio, s.resolucion)), ').') AS detalle,
       sum(DISTINCT a.monto) FILTER (a.moneda = 'PEN') AS monto, a.fecha
FROM adjudicacion a
JOIN sancion s ON s.ruc = substr(a.proveedor_id, 8) AND a.fecha >= s.inicio AND (s.fin IS NULL OR a.fecha <= s.fin)
JOIN proceso p USING (ocid)
GROUP BY a.ocid, p.entidad_id, p.entidad, a.proveedor_id, a.fecha
