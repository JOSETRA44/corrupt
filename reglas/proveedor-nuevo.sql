WITH inicio AS (SELECT ruc, min(desde) AS desde FROM socio GROUP BY ruc)
-- La lista de socios es la vigente: quien dejó la empresa antes no figura, y el texto lo dice (DT-015).
SELECT a.ocid, p.entidad_id, p.entidad, a.proveedor_id AS sujeto_id, min(a.proveedor) AS sujeto,
       date_diff('day', i.desde, min(a.fecha))::DOUBLE AS valor, {{dias}}::DOUBLE AS referencia,
       concat('Entre los socios y representantes que figuran en la lista vigente del RNP, el registro más antiguo es del ', i.desde, ', ',
              date_diff('day', i.desde, min(a.fecha)), ' días antes de la buena pro; quien dejó la empresa antes no figura.') AS detalle,
       sum(a.monto) AS monto, min(a.fecha) AS fecha
FROM adjudicacion a JOIN inicio i ON i.ruc = substr(a.proveedor_id, 8) JOIN proceso p USING (ocid)
WHERE a.moneda = 'PEN' AND a.proveedor_id LIKE 'PE-RUC-20%'
GROUP BY a.ocid, p.entidad_id, p.entidad, a.proveedor_id, i.desde
HAVING date_diff('day', i.desde, min(a.fecha)) BETWEEN 0 AND {{dias}} AND sum(a.monto) >= {{monto_minimo}}
