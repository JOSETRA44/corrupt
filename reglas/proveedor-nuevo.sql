WITH inicio AS (SELECT ruc, min(desde) AS desde FROM socio GROUP BY ruc)
SELECT a.ocid, p.entidad_id, p.entidad, a.proveedor_id AS sujeto_id, any_value(a.proveedor) AS sujeto,
       date_diff('day', i.desde, min(a.fecha))::DOUBLE AS valor, {{dias}}::DOUBLE AS referencia,
       concat('El registro más antiguo de sus socios o representantes es del ', i.desde, ', ',
              date_diff('day', i.desde, min(a.fecha)), ' días antes de la buena pro.') AS detalle,
       sum(a.monto) AS monto, min(a.fecha) AS fecha
FROM adjudicacion a JOIN inicio i ON i.ruc = substr(a.proveedor_id, 8) JOIN proceso p USING (ocid)
WHERE a.moneda = 'PEN' AND a.proveedor_id LIKE 'PE-RUC-20%'
GROUP BY a.ocid, p.entidad_id, p.entidad, a.proveedor_id, i.desde
HAVING date_diff('day', i.desde, min(a.fecha)) BETWEEN 0 AND {{dias}} AND sum(a.monto) >= {{monto_minimo}}
