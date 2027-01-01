-- El punto ciego de `fraccionamiento`: servicios de personas naturales con negocio (SPEC-0018). Mismo tema, tope y descartes.
-- Primero se descartan, con una suma barata, los grupos que no pueden superar el límite:
-- limpiar y comparar textos de diez millones de órdenes agotaría la memoria.
WITH base AS NOT MATERIALIZED (
  SELECT entidad_ruc, entidad, proveedor_ruc, proveedor, objeto, numero, descripcion, monto, emision,
         date_trunc('month', emision) AS periodo,
         -- Un año sin UIT no es «sin alerta»: la regla falla y dice qué falta (DT-011).
         -- Sin fecha no hay mes ni año: la orden queda fuera, como antes.
         {{uit_por_contrato}} * CASE WHEN emision IS NULL THEN NULL ELSE CASE year(emision) WHEN 2024 THEN {{uit_2024}} WHEN 2025 THEN {{uit_2025}}
                                                   WHEN 2026 THEN {{uit_2026}} WHEN 2027 THEN {{uit_2027}}
           ELSE error(concat('fraccionamiento-persona: falta la UIT de ', year(emision), '. Añade uit_', year(emision),
                             ' en reglas/fraccionamiento-persona.toml y su caso en fraccionamiento-persona.sql, citando el decreto supremo.')) END END AS tope
  FROM orden
  WHERE tipo LIKE 'Contrataciones hasta 8 UIT%' AND estado <> 'Anulada' AND moneda = 'Nuevos Soles'
    AND objeto = 'SERVICIOS' AND proveedor_ruc LIKE '1%'
), candidato AS MATERIALIZED (
  SELECT entidad_ruc, proveedor_ruc, objeto, periodo FROM base WHERE monto <= tope
  GROUP BY ALL HAVING count(*) >= {{minimo_ordenes}} AND sum(monto) > any_value(tope)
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
    AND NOT regexp_matches(upper(strip_accents(descripcion)), {{descarta_personas}})
)
SELECT NULL::VARCHAR AS ocid, 'PE-RUC-' || entidad_ruc AS entidad_id, min(entidad) AS entidad,
       'PE-RUC-' || proveedor_ruc AS sujeto_id, min(proveedor) AS sujeto,
       sum(monto) AS valor, any_value(tope)::DOUBLE AS referencia,
       -- La suma del detalle es exacta: la de coma flotante varía en el último bit entre corridas y, al redondear
       -- justo en medio céntimo, cambiaba el texto y con él el id (DT-012).
       concat(count(*), ' órdenes sobre «', lower(tema), '» en ', strftime(periodo, '%m/%Y'), ' suman S/ ',
              printf('%.2f', sum(monto::DECIMAL(38, 6))), '; el límite por contrato menor es S/ ', any_value(tope), '. Órdenes: ',
              array_to_string(list_slice(list(numero ORDER BY monto DESC, numero), 1, 5), ', '), '.') AS detalle,
       sum(monto) AS monto, max(emision) AS fecha
-- Solo servicios que consisten en poner un bien o llevarlo; los honorarios de una persona no son una compra partida.
FROM con_tema WHERE regexp_matches(split_part(tema, ' ', 1), {{servicios_sobre_bienes}})
GROUP BY entidad_ruc, proveedor_ruc, objeto, tema, periodo
HAVING count(*) >= {{minimo_ordenes}} AND sum(monto) > any_value(tope)
