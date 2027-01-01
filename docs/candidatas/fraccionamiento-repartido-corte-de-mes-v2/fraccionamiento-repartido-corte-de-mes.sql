-- SPEC-0017 (medida y nacida): la misma necesidad repartida entre 2 y 6 proveedores y partida por el cambio de mes, en una ventana de
-- {{dias}} días dentro del mismo año. No la ve `fraccionamiento-repartido`, que agrupa por mes calendario, ni
-- `fraccionamiento-corte-de-mes`, que es de un solo proveedor. Mismo tema, tope, descartes y filtros que
-- `fraccionamiento-repartido` v7 (el SQL copia sus expresiones).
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
), mensual AS (
  SELECT entidad_ruc, objeto, periodo, count(*) AS n, sum(monto) AS s, any_value(tope) AS tope FROM base WHERE monto <= tope GROUP BY ALL
), candidato AS MATERIALIZED (
  -- Dos meses seguidos del mismo año que juntos pueden superar el tope.
  SELECT DISTINCT entidad_ruc, objeto, p AS periodo FROM mensual a JOIN mensual b USING (entidad_ruc, objeto),
    LATERAL (SELECT unnest([a.periodo, b.periodo]) AS p)
  WHERE b.periodo = a.periodo + INTERVAL 1 MONTH AND year(a.periodo) = year(b.periodo)
    AND a.n + b.n >= {{minimo_ordenes}} AND a.s + b.s > a.tope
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
), pares AS (
  SELECT entidad_ruc, objeto, tema, periodo, count(*) AS n, sum(monto) AS s, any_value(tope) AS tope FROM sumadas GROUP BY ALL
), temas AS MATERIALIZED (
  -- Solo los temas con órdenes en dos meses seguidos que juntas pueden superar el tope: el resto no forma ventana.
  SELECT DISTINCT entidad_ruc, objeto, tema FROM pares a JOIN pares b USING (entidad_ruc, objeto, tema)
  WHERE b.periodo = a.periodo + INTERVAL 1 MONTH AND year(a.periodo) = year(b.periodo)
    AND a.n + b.n >= {{minimo_ordenes}} AND a.s + b.s > a.tope
), rs AS MATERIALIZED (
  SELECT s.* FROM sumadas s SEMI JOIN temas USING (entidad_ruc, objeto, tema)
), mes_prov AS (
  SELECT entidad_ruc, objeto, tema, periodo, proveedor_ruc, count(*) AS n, sum(monto) AS s, any_value(tope) AS tope FROM rs GROUP BY ALL
), ya_ve AS (
  -- Lo que ya ven `fraccionamiento-repartido` (el mes de 2 a {{max_proveedores}} proveedores) y `fraccionamiento` (un proveedor que llega solo).
  SELECT entidad_ruc, objeto, tema, periodo FROM mes_prov GROUP BY ALL
  HAVING (count(*) BETWEEN 2 AND {{max_proveedores}} AND sum(n) >= {{minimo_ordenes}} AND sum(s) > any_value(tope))
      OR bool_or(n >= {{minimo_ordenes}} AND s > tope)
), inicio AS (
  SELECT DISTINCT entidad_ruc, objeto, tema, periodo, emision, tope FROM rs
), vprov AS (
  SELECT i.entidad_ruc, i.objeto, i.tema, i.periodo, i.emision AS inicio, any_value(i.tope) AS tope, w.proveedor_ruc,
         count(*) AS n, sum(w.monto::DECIMAL(38, 6)) AS s, min(w.periodo) AS desde, max(w.periodo) AS hasta
  FROM inicio i JOIN rs w USING (entidad_ruc, objeto, tema)
  WHERE w.emision BETWEEN i.emision AND i.emision + ({{dias}} - 1) AND year(w.emision) = year(i.emision)
  GROUP BY i.entidad_ruc, i.objeto, i.tema, i.periodo, i.emision, w.proveedor_ruc
), ventana AS (
  SELECT entidad_ruc, objeto, tema, periodo, inicio, any_value(tope) AS tope, count(*) AS proveedores, sum(n) AS n, sum(s) AS s,
         min(desde) AS desde, max(hasta) AS hasta
  FROM vprov GROUP BY entidad_ruc, objeto, tema, periodo, inicio
  HAVING count(*) BETWEEN 2 AND {{max_proveedores}} AND sum(n) >= {{minimo_ordenes}} AND sum(s) > any_value(tope)
     -- Un proveedor que, solo, junta el mínimo de órdenes y supera el tope es de `fraccionamiento-corte-de-mes`.
     AND NOT bool_or(n >= {{minimo_ordenes}} AND s > tope)
), elegida AS (
  SELECT * FROM ventana v
  WHERE hasta > desde
    AND NOT EXISTS (SELECT 1 FROM ya_ve y WHERE y.entidad_ruc = v.entidad_ruc AND y.objeto = v.objeto AND y.tema = v.tema
                    AND y.periodo IN (v.periodo, v.hasta))
  -- Una por entidad, objeto, tema y mes de inicio: la de mayor suma; a igual suma, la que empieza antes.
  QUALIFY row_number() OVER (PARTITION BY entidad_ruc, objeto, tema, periodo ORDER BY s DESC, inicio) = 1
), en_ventana AS (
  SELECT e.entidad_ruc, e.objeto, e.tema, e.periodo, e.inicio, e.tope, e.proveedores, w.entidad, w.proveedor_ruc, w.proveedor,
         w.numero, w.monto, w.emision
  FROM elegida e JOIN rs w USING (entidad_ruc, objeto, tema)
  WHERE w.emision BETWEEN e.inicio AND e.inicio + ({{dias}} - 1) AND year(w.emision) = year(e.inicio)
)
SELECT NULL::VARCHAR AS ocid, 'PE-RUC-' || entidad_ruc AS entidad_id, min(entidad) AS entidad,
       array_to_string(list(DISTINCT 'PE-RUC-' || proveedor_ruc ORDER BY 'PE-RUC-' || proveedor_ruc), '+') AS sujeto_id,
       array_to_string(list(DISTINCT proveedor ORDER BY proveedor), ' y ') AS sujeto,
       sum(monto) AS valor, any_value(tope)::DOUBLE AS referencia,
       concat(count(*), ' órdenes de ', any_value(proveedores), ' proveedores sobre «', lower(tema), '»',
              CASE WHEN objeto = 'SERVICIOS' THEN ' (servicios)' ELSE '' END, ' del ', strftime(inicio, '%d/%m'), ' al ',
              strftime(max(emision), '%d/%m/%Y'), ' suman S/ ', printf('%.2f', sum(monto::DECIMAL(38, 6))),
              '; el límite por contrato menor es S/ ', any_value(tope), '. Ningún proveedor, solo, junta ', {{minimo_ordenes}},
              ' órdenes que lo superen, y ninguno de los dos meses da solo la alerta de fraccionamiento-repartido. Órdenes: ',
              array_to_string(list_slice(list(numero ORDER BY monto DESC, numero), 1, 5), ', '), '.') AS detalle,
       sum(monto) AS monto, max(emision) AS fecha
FROM en_ventana
GROUP BY entidad_ruc, objeto, tema, periodo, inicio
