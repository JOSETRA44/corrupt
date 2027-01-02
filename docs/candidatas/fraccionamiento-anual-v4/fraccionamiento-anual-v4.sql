-- SPEC-0020: la misma compra de un proveedor partida a lo largo del año, cuando ningún tramo de {{dias}} días supera el tope por sí solo:
-- eso ya lo ven `fraccionamiento`, `fraccionamiento-persona` y `fraccionamiento-corte-de-mes`.
-- Primero se descartan, con una suma barata, los grupos que no pueden superar el límite:
-- limpiar y comparar textos de diez millones de órdenes agotaría la memoria.
WITH base AS NOT MATERIALIZED (
  SELECT entidad_ruc, entidad, proveedor_ruc, proveedor, objeto, numero, descripcion, monto, emision, year(emision) AS anio,
         -- Un año sin UIT no es «sin alerta»: la regla falla y dice qué falta (DT-011).
         {{uit_por_contrato}} * CASE WHEN emision IS NULL THEN NULL ELSE CASE year(emision) WHEN 2024 THEN {{uit_2024}} WHEN 2025 THEN {{uit_2025}}
                                                   WHEN 2026 THEN {{uit_2026}} WHEN 2027 THEN {{uit_2027}}
           ELSE error(concat('fraccionamiento-anual: falta la UIT de ', year(emision), '. Añade uit_', year(emision),
                             ' en reglas/fraccionamiento-anual.toml y su caso en fraccionamiento-anual.sql, citando el decreto supremo.')) END END AS tope
  FROM orden
  WHERE tipo LIKE 'Contrataciones hasta 8 UIT%' AND estado <> 'Anulada' AND moneda = 'Nuevos Soles'
), candidato AS MATERIALIZED (
  SELECT entidad_ruc, proveedor_ruc, objeto, anio FROM base WHERE monto <= tope
  GROUP BY ALL HAVING count(*) >= {{minimo_ordenes}} AND sum(monto) > any_value(tope)
), o AS MATERIALIZED (
  SELECT DISTINCT b.* FROM base b JOIN candidato USING (entidad_ruc, proveedor_ruc, objeto, anio)
  WHERE b.monto <= b.tope
), con_tema AS (
  -- El tema son las dos primeras palabras con contenido del objeto: «SERVICIO DE SEGURIDAD Y VIGILANCIA PARA LA SEDE…» → SEGURIDAD VIGILANCIA.
  -- Antes se quitan las referencias de trámite («OFICIO N° 12-2025-…») y las palabras con cifras, y se corta en el destino.
  SELECT *, array_to_string(list_slice(list_filter(
      regexp_extract_all(regexp_replace(regexp_replace(regexp_replace(regexp_replace(regexp_replace(upper(strip_accents(descripcion)),
        {{tramite}}, ' ', 'g'), '[*|;_.:,]+', ' ', 'g'), '[^ ]*[0-9][^ ]*', ' ', 'g'), {{antesala}}, '\2', 'g'), {{destino}}, ''),
        '[A-ZÑ]{4,}'),
      lambda t: NOT regexp_matches(t, {{palabras_genericas}})), 1, 2), ' ') AS tema
  FROM o
  -- Muchas órdenes de un concurso o contrato previo se registran con el tipo equivocado.
  -- Va después de MATERIALIZED a propósito: si no, el motor lo aplica a todas las órdenes.
  WHERE NOT regexp_matches(upper(strip_accents(descripcion)), {{descarta}})
), ot AS (
  -- Lo que ya ven las otras reglas se calcula con todas las órdenes del tema, antes de los filtros de abajo.
  SELECT *, sum(monto::DECIMAL(38, 6)) OVER (PARTITION BY entidad_ruc, proveedor_ruc, objeto, tema, anio ORDER BY emision
              RANGE BETWEEN CURRENT ROW AND INTERVAL ({{dias}} - 1) DAY FOLLOWING) AS tramo,
            sum(monto::DECIMAL(38, 6)) OVER (PARTITION BY entidad_ruc, proveedor_ruc, objeto, tema, anio, month(emision)) AS del_mes
  FROM con_tema WHERE tema <> ''
), libre AS (
  SELECT * FROM ot QUALIFY max(greatest(tramo, del_mes)) OVER (PARTITION BY entidad_ruc, proveedor_ruc, objeto, tema, anio) <= tope
), ow AS (
  -- Los filtros de `fraccionamiento-corte-de-mes` v2: bienes y servicios sobre bienes, sin temas sin objeto, pagos de lo ya servido ni emergencias.
  -- Y solo órdenes de cierto peso: una grande con varias muy pequeñas no es una compra partida.
  SELECT * FROM libre
  WHERE monto >= {{parte_minima}} * tope AND (objeto = 'BIENES' OR regexp_matches(split_part(tema, ' ', 1), {{servicios_sobre_bienes}}))
    AND len(list_filter(string_split(tema, ' '), lambda t: NOT regexp_matches(t, {{sin_objeto}}))) > 0
    AND NOT regexp_matches(upper(strip_accents(descripcion)), {{ya_servido}})
    AND NOT regexp_matches(upper(strip_accents(descripcion)), {{emergencia}})
    -- v4: una entrega numerada es parte de una compra previa.
    AND NOT regexp_matches(upper(strip_accents(descripcion)), {{entrega}})
    -- v3 y v4: solo en servicios. Un alquiler del mes pasado es un pago; el combustible se compra igual aunque la orden nombre el periodo.
    -- v2: si la orden nombra un mes anterior al de su emisión, paga lo ya servido («alimentación, mes de mayo», emitida en junio).
    AND (objeto = 'BIENES' OR coalesce(list_position(['ENE', 'FEB', 'MAR', 'ABR', 'MAY', 'JUN', 'JUL', 'AGO', 'SE', 'OCT', 'NOV', 'DIC'],
          regexp_replace(regexp_extract(regexp_replace(upper(strip_accents(descripcion)), {{lugares}}, ' ', 'g'),
            '\b(ENERO|FEBRERO|MARZO|ABRIL|MAYO|JUNIO|JULIO|AGOSTO|SETIEMBRE|SEPTIEMBRE|OCTUBRE|NOVIEMBRE|DICIEMBRE)\b', 1), '^(SE|[A-Z]{3}).*$', '\1')), 12) >= month(emision))
)
SELECT NULL::VARCHAR AS ocid, 'PE-RUC-' || entidad_ruc AS entidad_id, min(entidad) AS entidad,
       'PE-RUC-' || proveedor_ruc AS sujeto_id, min(proveedor) AS sujeto,
       sum(monto) AS valor, any_value(tope)::DOUBLE AS referencia,
       concat(count(*), ' órdenes al mismo proveedor sobre «', lower(tema), '» entre el ', strftime(min(emision), '%d/%m'), ' y el ', strftime(max(emision), '%d/%m/%Y'),
              ' suman S/ ', printf('%.2f', sum(monto::DECIMAL(38, 6))), '; el límite por contrato menor es S/ ', any_value(tope),
              ' y ningún tramo de ', {{dias}}, ' días lo supera solo. Órdenes: ',
              array_to_string(list_slice(list(numero ORDER BY monto DESC, numero), 1, 12), ', '), '.') AS detalle,
       sum(monto) AS monto, max(emision) AS fecha
FROM ow
GROUP BY entidad_ruc, proveedor_ruc, objeto, tema, anio
HAVING count(*) >= {{minimo_ordenes}} AND sum(monto) > any_value(tope)
