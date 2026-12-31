WITH ganador AS (
  -- En un empate de monto decide el id (y luego el nombre), no el orden de las filas: mismos datos, mismo id.
  SELECT ocid, arg_max(proveedor_id, (coalesce(monto, 0), proveedor_id)) AS id,
         arg_max(proveedor, (coalesce(monto, 0), proveedor_id, proveedor)) AS nombre,
         sum(monto) FILTER (moneda = 'PEN') AS monto, min(fecha) AS fecha
  FROM adjudicacion GROUP BY ocid
), pares AS (
  SELECT metodo, categoria, median(ofertas) AS tipico FROM proceso WHERE ofertas > 0 GROUP BY ALL
)
SELECT p.ocid, p.entidad_id, p.entidad, g.id AS sujeto_id, g.nombre AS sujeto, 1.0 AS valor, r.tipico AS referencia,
       concat('El OECE registra 1 postor entre ', p.inscritos, ' inscritos; en procesos comparables lo típico son ', round(r.tipico)::INT, '.') AS detalle,
       g.monto, g.fecha
FROM proceso p JOIN ganador g USING (ocid) JOIN pares r USING (metodo, categoria)
WHERE p.ofertas = 1 AND regexp_matches(p.metodo, {{metodos}})
