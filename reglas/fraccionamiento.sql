-- Primero se descartan, con una suma barata, los grupos que no pueden superar el límite:
-- limpiar y comparar textos de diez millones de órdenes agotaría la memoria.
WITH base AS NOT MATERIALIZED (
  SELECT entidad_ruc, entidad, proveedor_ruc, proveedor, objeto, numero, descripcion, monto, emision,
         date_trunc('month', emision) AS periodo,
         {{uit_por_contrato}} * CASE year(emision) WHEN 2024 THEN {{uit_2024}} WHEN 2025 THEN {{uit_2025}}
                                                   WHEN 2026 THEN {{uit_2026}} END AS tope
  FROM orden
  WHERE tipo LIKE 'Contrataciones hasta 8 UIT%' AND estado <> 'Anulada' AND moneda = 'Nuevos Soles'
    AND (objeto = 'BIENES' OR proveedor_ruc LIKE '20%')
), candidato AS MATERIALIZED (
  SELECT entidad_ruc, proveedor_ruc, objeto, periodo FROM base WHERE monto <= tope
  GROUP BY ALL HAVING count(*) >= {{minimo_ordenes}} AND sum(monto) > any_value(tope)
), o AS MATERIALIZED (
  SELECT DISTINCT b.* FROM base b JOIN candidato USING (entidad_ruc, proveedor_ruc, objeto, periodo)
  WHERE b.monto <= b.tope
), limpio AS (
  -- Se quitan las referencias de trámite («OFICIO N° 12-2025-…»), la puntuación y las palabras con cifras.
  -- Un «para» seguido de la compra misma («… se genera para la adquisición de…») no es destino.
  SELECT *, regexp_replace(regexp_replace(regexp_replace(regexp_replace(upper(strip_accents(descripcion)),
      {{tramite}}, ' ', 'g'), '[*|;_.:,]+', ' ', 'g'), '[^ ]*[0-9][^ ]*', ' ', 'g'), {{antesala}}, '\2', 'g') AS texto
  FROM o
  -- Muchas órdenes de un concurso o contrato previo se registran con el tipo equivocado.
  -- Va después de MATERIALIZED a propósito: si no, el motor lo aplica a todas las órdenes.
  WHERE NOT regexp_matches(upper(strip_accents(descripcion)), {{descarta}})
), con_tema AS (
  -- El tema son las dos primeras palabras con contenido del objeto, en singular, antes del destino:
  -- «SERVICIOS DE SEGURIDAD Y VIGILANCIA PARA LA SEDE…» → SERVICIO se descarta → SEGURIDAD VIGILANCIA.
  SELECT *, array_to_string(list_slice(list_transform(list_filter(
      regexp_extract_all(regexp_replace(texto, {{destino}}, ''), '[A-ZÑ]{4,}'),
      lambda t: NOT regexp_matches(t, {{palabras_genericas}})),
      lambda t: CASE WHEN length(t) > 5 AND regexp_matches(t, '[LRNDZ]ES$') THEN left(t, length(t) - 2)
                     WHEN length(t) > 4 AND t LIKE '%S' THEN left(t, length(t) - 1) ELSE t END), 1, 2), ' ') AS tema,
    -- La obra o proyecto que cita la orden: su CUI, o las seis primeras palabras con contenido de su nombre.
    coalesce(nullif('CUI ' || regexp_extract(upper(strip_accents(descripcion)), 'CUI[^0-9]{0,8}([0-9]{6,7})', 1), 'CUI '),
      nullif(array_to_string(list_slice(list_filter(regexp_extract_all(
        regexp_extract(replace(texto, 'MANO DE OBRA', ' '), {{obra}}, 2), '[A-ZÑ]{4,}'),
        lambda t: NOT regexp_matches(t, {{palabras_genericas}}) AND NOT regexp_matches(t, '^DENOMINAD[OA]$')), 1, 6), ' '), '')) AS obra
  FROM limpio
), grupo_orden AS (
  -- Dos clases de grupo: por tema, y por obra cuando abarca al menos dos temas (si no, ya lo cubre el tema).
  SELECT *, 'tema:' || tema AS clave_grupo FROM con_tema WHERE tema <> ''
  UNION ALL
  SELECT *, 'obra:' || obra AS clave_grupo FROM con_tema WHERE length(obra) >= 8
)
SELECT NULL::VARCHAR AS ocid, 'PE-RUC-' || entidad_ruc AS entidad_id, any_value(entidad) AS entidad,
       'PE-RUC-' || proveedor_ruc AS sujeto_id, any_value(proveedor) AS sujeto,
       sum(monto) AS valor, any_value(tope)::DOUBLE AS referencia,
       concat(count(*), CASE WHEN clave_grupo LIKE 'obra:%' THEN ' órdenes para la obra o proyecto «' ELSE ' órdenes sobre «' END,
              lower(substr(clave_grupo, 6)), '» en ', strftime(periodo, '%m/%Y'), ' suman S/ ',
              printf('%.2f', sum(monto)), '; el límite por contrato menor es S/ ', any_value(tope), '. Órdenes: ',
              array_to_string(list_slice(list(numero ORDER BY monto DESC, numero), 1, 5), ', '), '.') AS detalle,
       sum(monto) AS monto, max(emision) AS fecha
FROM grupo_orden
GROUP BY entidad_ruc, proveedor_ruc, objeto, clave_grupo, periodo
HAVING count(*) >= {{minimo_ordenes}} AND sum(monto) > any_value(tope)
   AND (clave_grupo LIKE 'tema:%' OR count(DISTINCT tema) >= 2)
