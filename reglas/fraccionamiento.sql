WITH o AS (
  SELECT DISTINCT * , {{uit_por_contrato}} * CASE year(emision) WHEN 2024 THEN {{uit_2024}} WHEN 2025 THEN {{uit_2025}}
                                          WHEN 2026 THEN {{uit_2026}} END AS tope
  FROM orden
  WHERE tipo LIKE 'Contrataciones hasta 8 UIT%' AND estado <> 'Anulada' AND moneda = 'Nuevos Soles'
    AND (objeto = 'BIENES' OR proveedor_ruc LIKE '20%')
)
SELECT NULL::VARCHAR AS ocid, 'PE-RUC-' || entidad_ruc AS entidad_id, any_value(entidad) AS entidad,
       'PE-RUC-' || proveedor_ruc AS sujeto_id, any_value(proveedor) AS sujeto,
       sum(monto) AS valor, any_value(tope)::DOUBLE AS referencia,
       concat(count(*), ' órdenes de ', lower(objeto), ' en ', strftime(date_trunc('month', emision), '%m/%Y'), ' suman S/ ',
              printf('%.2f', sum(monto)), '; el límite por contrato menor es S/ ', any_value(tope), '. Ejemplos: ',
              list_aggregate(list_slice(list(left(descripcion, 70) ORDER BY monto DESC), 1, 3), 'string_agg', ' | ')) AS detalle,
       sum(monto) AS monto, max(emision) AS fecha
FROM o WHERE tope IS NOT NULL AND monto <= tope
GROUP BY entidad_ruc, proveedor_ruc, objeto, date_trunc('month', emision)
HAVING count(*) >= {{minimo_ordenes}} AND sum(monto) > any_value(tope)
