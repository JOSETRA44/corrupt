-- SPEC-0013 y SPEC-0014 (v2, la que se midió y nació): la misma compra de un proveedor partida por el cambio de mes. `fraccionamiento` agrupa por mes calendario;
-- aquí, por ventanas de {{dias}} días que cruzan el cambio de mes, dentro del mismo año fiscal.
-- Primero se descartan, con una suma barata, los pares de meses que no pueden superar el límite:
-- limpiar y comparar textos de diez millones de órdenes agotaría la memoria.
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
    AND (objeto = 'BIENES' OR proveedor_ruc LIKE '20%')
), mensual AS (
  SELECT entidad_ruc, proveedor_ruc, objeto, periodo, count(*) AS n, sum(monto) AS s, any_value(tope) AS tope
  FROM base WHERE monto <= tope GROUP BY ALL
), candidato AS MATERIALIZED (
  -- Dos meses seguidos del mismo año que juntos pueden superar el tope.
  SELECT DISTINCT entidad_ruc, proveedor_ruc, objeto, p AS periodo
  FROM mensual a JOIN mensual b USING (entidad_ruc, proveedor_ruc, objeto), LATERAL (SELECT unnest([a.periodo, b.periodo]) AS p)
  WHERE b.periodo = a.periodo + INTERVAL 1 MONTH AND year(a.periodo) = year(b.periodo)
    AND a.n + b.n >= {{minimo_ordenes}} AND a.s + b.s > a.tope
), o AS MATERIALIZED (
  SELECT DISTINCT b.* FROM base b JOIN candidato USING (entidad_ruc, proveedor_ruc, objeto, periodo)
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
), ot AS MATERIALIZED (
  SELECT * FROM con_tema WHERE tema <> ''
), ow AS MATERIALIZED (
  -- v2 (SPEC-0014): de lo que agrupa la v2, solo bienes y servicios sobre bienes de la entidad, y sin temas sin objeto,
  -- pagos de lo ya servido ni emergencias. Lo que ya ve `fraccionamiento` se sigue calculando con todas las órdenes.
  SELECT * FROM ot
  WHERE (objeto = 'BIENES' OR regexp_matches(split_part(tema, ' ', 1), {{servicios_sobre_bienes}}))
    AND len(list_filter(string_split(tema, ' '), lambda t: NOT regexp_matches(t, {{sin_objeto}}))) > 0
    AND NOT regexp_matches(upper(strip_accents(descripcion)), {{ya_servido}})
    AND NOT regexp_matches(upper(strip_accents(descripcion)), {{emergencia}})
), ya_ve AS (
  -- Lo que ya ve `fraccionamiento` v2 en esos meses: esa alerta manda.
  SELECT entidad_ruc, proveedor_ruc, objeto, tema, periodo FROM ot GROUP BY ALL
  HAVING count(*) >= {{minimo_ordenes}} AND sum(monto) > any_value(tope)
), inicio AS (
  SELECT DISTINCT entidad_ruc, proveedor_ruc, objeto, tema, periodo, emision, tope FROM ow
), ventana AS (
  SELECT i.entidad_ruc, i.proveedor_ruc, i.objeto, i.tema, i.periodo, i.emision AS inicio, any_value(i.tope) AS tope,
         -- En decimal: con coma flotante, dos ventanas de igual suma podrían empatar o no según el orden de las filas (DT-013).
         count(*) AS n, sum(w.monto::DECIMAL(38, 6)) AS s, max(w.periodo) AS hasta, count(DISTINCT w.periodo) AS meses
  FROM inicio i JOIN ow w USING (entidad_ruc, proveedor_ruc, objeto, tema)
  WHERE w.emision BETWEEN i.emision AND i.emision + ({{dias}} - 1) AND year(w.emision) = year(i.emision)
  GROUP BY ALL
), elegida AS (
  SELECT * FROM ventana v
  WHERE meses = 2 AND n >= {{minimo_ordenes}} AND s > tope
    AND NOT EXISTS (SELECT 1 FROM ya_ve y WHERE y.entidad_ruc = v.entidad_ruc AND y.proveedor_ruc = v.proveedor_ruc
                    AND y.objeto = v.objeto AND y.tema = v.tema AND y.periodo IN (v.periodo, v.hasta))
  -- Una por entidad, proveedor, tema y mes de inicio: la de mayor suma; a igual suma, la que empieza antes.
  QUALIFY row_number() OVER (PARTITION BY entidad_ruc, proveedor_ruc, objeto, tema, periodo ORDER BY s DESC, inicio) = 1
), en_ventana AS (
  SELECT e.entidad_ruc, e.proveedor_ruc, e.objeto, e.tema, e.periodo, e.inicio, e.tope, w.entidad, w.proveedor, w.numero,
         w.descripcion, w.monto, w.emision
  FROM elegida e JOIN ow w USING (entidad_ruc, proveedor_ruc, objeto, tema)
  WHERE w.emision BETWEEN e.inicio AND e.inicio + ({{dias}} - 1) AND year(w.emision) = year(e.inicio)
)
SELECT NULL::VARCHAR AS ocid, 'PE-RUC-' || entidad_ruc AS entidad_id, min(entidad) AS entidad,
       'PE-RUC-' || proveedor_ruc AS sujeto_id, min(proveedor) AS sujeto,
       sum(monto) AS valor, any_value(tope)::DOUBLE AS referencia,
       concat(count(*), ' órdenes sobre «', lower(tema), '» del ', strftime(inicio, '%d/%m'), ' al ', strftime(max(emision), '%d/%m/%Y'),
              ' suman S/ ', printf('%.2f', sum(monto::DECIMAL(38, 6))), '; el límite por contrato menor es S/ ', any_value(tope),
              ' y ninguno de los dos meses da solo la alerta de fraccionamiento. Órdenes: ',
              array_to_string(list_slice(list(numero ORDER BY monto DESC, numero), 1, 5), ', '), '.') AS detalle,
       sum(monto) AS monto, max(emision) AS fecha
FROM en_ventana
GROUP BY entidad_ruc, proveedor_ruc, objeto, tema, periodo, inicio
