WITH g AS (
  SELECT p.entidad_id, any_value(p.entidad) AS entidad, a.proveedor_id, any_value(a.proveedor) AS proveedor,
         count(DISTINCT p.ocid) AS ganados, sum(a.monto) AS monto, arg_max(p.ocid, a.monto) AS ocid, max(a.fecha) AS fecha
  FROM adjudicacion a JOIN proceso p USING (ocid)
  WHERE regexp_matches(p.metodo, {{metodos}}) AND a.moneda = 'PEN' GROUP BY p.entidad_id, a.proveedor_id
), t AS (
  SELECT p.entidad_id, count(DISTINCT p.ocid) AS procesos, sum(a.monto) AS total
  FROM adjudicacion a JOIN proceso p USING (ocid)
  WHERE regexp_matches(p.metodo, {{metodos}}) AND a.moneda = 'PEN' GROUP BY p.entidad_id
)
SELECT ocid, entidad_id, entidad, proveedor_id AS sujeto_id, proveedor AS sujeto, monto / total AS valor, {{cuota}} AS referencia,
       concat('Ganó ', ganados, ' de ', procesos, ' procesos y el ', round(100 * monto / total)::INT, ' % del monto. Se muestra su proceso mayor.') AS detalle,
       monto, fecha
FROM g JOIN t USING (entidad_id)
WHERE procesos >= {{minimo_procesos_entidad}} AND ganados >= {{minimo_ganados}} AND monto >= {{cuota}} * total
