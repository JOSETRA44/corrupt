WITH duracion AS (
  SELECT p.*, a.fecha AS buena_pro, date_diff('day', p.publicado, a.fecha) AS dias, a.id, a.nombre, a.monto
  FROM proceso p JOIN (
    -- En un empate de monto decide el id (y luego el nombre), no el orden de las filas.
    SELECT ocid, min(fecha) AS fecha, arg_max(proveedor_id, (coalesce(monto, 0), proveedor_id)) AS id,
           arg_max(proveedor, (coalesce(monto, 0), proveedor_id, proveedor)) AS nombre, sum(monto) FILTER (moneda = 'PEN') AS monto
    FROM adjudicacion GROUP BY ocid) a USING (ocid)
  WHERE regexp_matches(p.metodo, {{metodos}}) AND a.fecha > p.publicado
), pares AS (
  SELECT metodo, categoria, median(dias) AS tipico, quantile_cont(dias, {{percentil}}) AS corte
  FROM duracion GROUP BY ALL HAVING count(*) >= {{minimo_pares}}
)
SELECT ocid, entidad_id, entidad, id AS sujeto_id, nombre AS sujeto, dias::DOUBLE AS valor, tipico AS referencia,
       concat(dias, ' días entre la publicación y la buena pro; lo típico en procesos comparables son ', round(tipico)::INT, '.') AS detalle,
       monto, buena_pro AS fecha
FROM duracion JOIN pares USING (metodo, categoria)
WHERE dias < corte AND dias <= {{fraccion_mediana}} * tipico
