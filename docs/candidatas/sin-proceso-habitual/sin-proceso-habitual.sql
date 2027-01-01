-- Primero se reducen los pares entidad-proveedor con una suma barata; el texto se mira después (ver docs/conocimiento.md).
WITH base AS NOT MATERIALIZED (
  SELECT entidad_ruc, entidad, proveedor_ruc, proveedor, numero, descripcion, monto, emision, year(emision) AS anio
  FROM orden
  WHERE tipo LIKE 'Otras contrataciones sin proceso%' AND estado <> 'Anulada' AND moneda = 'Nuevos Soles'
    AND emision IS NOT NULL AND proveedor_ruc IS NOT NULL
), candidato AS MATERIALIZED (
  SELECT entidad_ruc, proveedor_ruc FROM base GROUP BY ALL
  HAVING count(DISTINCT anio) >= {{minimo_anios}} AND sum(monto) >= {{minimo_total}}
), o AS MATERIALIZED (
  -- La misma orden puede figurar repetida con otro estado.
  SELECT DISTINCT b.* FROM base b JOIN candidato USING (entidad_ruc, proveedor_ruc) WHERE entidad_ruc <> proveedor_ruc
), con_tema AS (
  SELECT *, array_to_string(list_slice(list_filter(regexp_extract_all(upper(strip_accents(descripcion)), '[A-ZÑ]{4,}'),
           lambda t: NOT regexp_matches(t, {{palabras_genericas}})
             -- Algunas descripciones solo repiten el nombre del proveedor: eso no dice qué se compró.
             AND NOT contains(upper(strip_accents(proveedor)), t)), 1, 2), ' ') AS tema
  FROM o
  WHERE NOT regexp_matches(upper(strip_accents(descripcion)), {{descarta}})
    AND NOT regexp_matches(upper(strip_accents(proveedor)), {{publicos}})
), por_anio AS (
  SELECT entidad_ruc, proveedor_ruc, tema, anio, min(entidad) AS entidad, min(proveedor) AS proveedor, count(*) AS n,
         sum(monto::DECIMAL(38, 6)) AS s, max(emision) AS fecha
  FROM con_tema WHERE tema <> '' GROUP BY entidad_ruc, proveedor_ruc, tema, anio
  HAVING sum(monto) >= {{minimo_por_anio}}
)
SELECT NULL::VARCHAR AS ocid, 'PE-RUC-' || entidad_ruc AS entidad_id, min(entidad) AS entidad,
       'PE-RUC-' || proveedor_ruc AS sujeto_id, min(proveedor) AS sujeto,
       sum(s)::DOUBLE AS valor, {{minimo_total}}::DOUBLE AS referencia,
       concat('La entidad declaró sin proceso de selección ', sum(n)::BIGINT, ' órdenes al mismo proveedor sobre «', lower(tema), '»: ',
              string_agg(concat('S/ ', printf('%.2f', s), ' en ', anio), ', ' ORDER BY anio), '.') AS detalle,
       sum(s)::DOUBLE AS monto, max(fecha) AS fecha
FROM por_anio GROUP BY entidad_ruc, proveedor_ruc, tema
HAVING count(*) >= {{minimo_anios}} AND sum(s) >= {{minimo_total}}
