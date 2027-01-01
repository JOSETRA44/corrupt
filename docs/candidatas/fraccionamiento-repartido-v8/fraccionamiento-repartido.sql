-- SPEC-0006 y SPEC-0008: la misma necesidad repartida entre 2 y 6 proveedores en el mes (hasta 3 antes de SPEC-0011), de modo que ninguno
-- supera el tope solo. Mismo tema, tope y descartes que `fraccionamiento` v2. Bienes, y servicios sobre bienes o locales
-- de la entidad (alquiler, transporte, limpieza, seguros, refrigerios, difusión): en los demás servicios el mismo tema
-- junta trabajos de sitios o clases distintos. Desde la v3 (SPEC-0009), también el mantenimiento de vehículos y maquinaria,
-- orden por orden: solo cuentan las órdenes de mantenimiento cuya descripción nombra un vehículo o una máquina.
-- Primero se descartan, con una suma barata, las entidades y meses que no pueden superar el límite.
WITH base AS NOT MATERIALIZED (
  SELECT entidad_ruc, entidad, proveedor_ruc, proveedor, objeto, numero, descripcion, monto, emision,
         date_trunc('month', emision) AS periodo,
         -- Un año sin UIT no es «sin alerta»: la regla falla y dice qué falta (DT-011).
         -- Sin fecha no hay mes ni año: la orden queda fuera, como antes.
         {{uit_por_contrato}} * CASE WHEN emision IS NULL THEN NULL ELSE CASE year(emision) WHEN 2024 THEN {{uit_2024}} WHEN 2025 THEN {{uit_2025}}
                                                   WHEN 2026 THEN {{uit_2026}} WHEN 2027 THEN {{uit_2027}}
           ELSE error(concat('fraccionamiento: falta la UIT de ', year(emision), '. Añade uit_', year(emision),
                             ' en reglas/fraccionamiento.toml y su caso en fraccionamiento.sql, citando el decreto supremo.')) END END AS tope
  FROM orden
  WHERE tipo LIKE 'Contrataciones hasta 8 UIT%' AND estado <> 'Anulada' AND moneda = 'Nuevos Soles'
    -- Los servicios de personas naturales suelen ser pagos mensuales de locación, como en `fraccionamiento`.
    AND (objeto = 'BIENES' OR (objeto = 'SERVICIOS' AND proveedor_ruc LIKE '20%'))
), candidato AS MATERIALIZED (
  SELECT entidad_ruc, objeto, periodo FROM base WHERE monto <= tope
  GROUP BY ALL HAVING count(*) >= {{minimo_ordenes}} AND count(DISTINCT proveedor_ruc) >= 2 AND sum(monto) > any_value(tope)
), o AS MATERIALIZED (
  -- El tema se calcula en la misma pasada y se guarda en vez de la descripción: guardar 1,9 millones de descripciones
  -- para deduplicarlas agotaba la memoria. La misma orden repetida (con otro estado) cuenta una vez, como en la v2.
  SELECT DISTINCT entidad_ruc, entidad, proveedor_ruc, proveedor, objeto, numero, monto, emision, periodo, tope, tema, vehiculo
  FROM (
    -- El tema, con la misma expresión que `fraccionamiento` v2.
    SELECT b.*, regexp_matches(upper(strip_accents(b.descripcion)), {{vehiculos}}) AS vehiculo, array_to_string(list_slice(list_filter(
      regexp_extract_all(regexp_replace(regexp_replace(regexp_replace(regexp_replace(regexp_replace(upper(strip_accents(descripcion)),
        {{tramite}}, ' ', 'g'), '[*|;_.:,]+', ' ', 'g'), '[^ ]*[0-9][^ ]*', ' ', 'g'), {{antesala}}, '\2', 'g'), {{destino}}, ''),
        '[A-ZÑ]{4,}'),
      lambda t: NOT regexp_matches(t, {{palabras_genericas}})), 1, 2), ' ') AS tema
    FROM base b JOIN candidato USING (entidad_ruc, objeto, periodo)
    WHERE b.monto <= b.tope
      -- Los descartes de la v2, más los pagos de lo ya servido y lo que la propia orden atribuye a una emergencia.
      AND NOT regexp_matches(upper(strip_accents(b.descripcion)), {{descarta}})
      AND NOT regexp_matches(upper(strip_accents(b.descripcion)), {{ya_servido}})
      AND NOT regexp_matches(upper(strip_accents(b.descripcion)), {{emergencia}})
  )
), sumadas AS (
  -- Las órdenes que la regla suma. El detalle lista estas mismas, no las demás del tema.
  SELECT * FROM o
  -- Un tema hecho solo de palabras de familia o de trámite («insumos», «dispositivos», «delegado local») no dice qué se compró.
  WHERE tema <> '' AND len(list_filter(string_split(tema, ' '), lambda t: NOT regexp_matches(t, {{sin_objeto}}))) > 0
    AND (objeto = 'BIENES' OR regexp_matches(split_part(tema, ' ', 1), {{servicios_sobre_bienes}})
         OR (split_part(tema, ' ', 1) = 'MANTENIMIENTO' AND vehiculo))
), por_proveedor AS MATERIALIZED (
  -- Primero solo conteos y sumas: las listas, en millones de grupos, agotan la memoria. Se arman al final, para lo que queda.
  SELECT entidad_ruc, objeto, tema, periodo, proveedor_ruc, min(entidad) AS entidad, min(proveedor) AS proveedor,
         any_value(tope) AS tope, count(*) AS n, sum(monto) AS s, sum(monto::DECIMAL(38, 6)) AS s_exacta, max(emision) AS fecha
  FROM sumadas
  GROUP BY entidad_ruc, objeto, tema, periodo, proveedor_ruc
), celda AS MATERIALIZED (
  SELECT entidad_ruc, objeto, tema, periodo, min(entidad) AS entidad, any_value(tope) AS tope, count(*) AS proveedores,
         sum(n) AS n, sum(s) AS s, sum(s_exacta) AS s_exacta, max(fecha) AS fecha
  FROM por_proveedor GROUP BY entidad_ruc, objeto, tema, periodo
  HAVING count(*) BETWEEN 2 AND {{max_proveedores}} AND sum(n) >= {{minimo_ordenes}} AND sum(s) > any_value(tope)
     -- Lo que ya ve `fraccionamiento`: un proveedor que, solo, junta el mínimo de órdenes y supera el tope.
     AND NOT bool_or(n >= {{minimo_ordenes}} AND s > tope)
), miembros AS (
  SELECT entidad_ruc, objeto, tema, periodo, list('PE-RUC-' || proveedor_ruc ORDER BY proveedor_ruc) AS ids,
         list(proveedor ORDER BY proveedor_ruc) AS nombres
  FROM por_proveedor SEMI JOIN celda USING (entidad_ruc, objeto, tema, periodo) GROUP BY ALL
), numeros AS (
  SELECT entidad_ruc, objeto, tema, periodo, list(numero ORDER BY monto DESC, numero) AS numeros
  FROM sumadas SEMI JOIN celda USING (entidad_ruc, objeto, tema, periodo) GROUP BY ALL
)
SELECT NULL::VARCHAR AS ocid, 'PE-RUC-' || entidad_ruc AS entidad_id, entidad,
       array_to_string(ids, '+') AS sujeto_id, array_to_string(nombres, ' y ') AS sujeto,
       s AS valor, tope::DOUBLE AS referencia,
       concat(n, ' órdenes de ', proveedores, ' proveedores sobre «', lower(tema), '»', CASE WHEN objeto = 'SERVICIOS' THEN ' (servicios)' ELSE '' END, ' en ', strftime(periodo, '%m/%Y'),
              ' suman S/ ', printf('%.2f', s_exacta), '; el límite por contrato menor es S/ ', tope,
              '. Ningún proveedor, solo, junta ', {{minimo_ordenes}}, ' órdenes que lo superen. Órdenes: ',
              array_to_string(list_slice(numeros, 1, 5), ', '), '.') AS detalle,
       s AS monto, fecha
FROM celda JOIN miembros USING (entidad_ruc, objeto, tema, periodo) JOIN numeros USING (entidad_ruc, objeto, tema, periodo)
