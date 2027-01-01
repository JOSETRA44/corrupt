-- Cada proceso cuenta una vez por código, aunque tenga varios ítems.
WITH compra AS (
  SELECT DISTINCT p.ocid, p.entidad_id, i.cubso,
         p.metodo = 'Contratación Directa' AS directa, regexp_matches(p.metodo, {{metodos}}) AS concurso
  FROM proceso p JOIN item i USING (ocid)
  WHERE i.cubso IS NOT NULL AND (p.metodo = 'Contratación Directa' OR regexp_matches(p.metodo, {{metodos}}))
), candidata AS (
  SELECT p.ocid, p.entidad_id, p.entidad, p.publicado, g.id, g.nombre, g.monto, g.fecha
  FROM proceso p JOIN (
    SELECT ocid, string_agg(DISTINCT proveedor_id, '+' ORDER BY proveedor_id) AS id, string_agg(DISTINCT proveedor, ' y ' ORDER BY proveedor) AS nombre,
           sum(monto) AS monto, min(fecha) AS fecha
    FROM (SELECT DISTINCT ocid, adjudicacion_id, proveedor_id, min(proveedor) AS proveedor, monto, fecha
          FROM adjudicacion WHERE moneda = 'PEN' GROUP BY ALL) GROUP BY ocid
  ) g USING (ocid)
  WHERE p.metodo = 'Contratación Directa' AND p.categoria IN ('goods', 'services') AND g.monto >= {{monto_minimo}}
    AND NOT regexp_matches(upper(strip_accents(concat(p.titulo, ' ', p.descripcion))), {{excluye}})
), pares AS (
  -- Solo cuentan las otras entidades: la propia no puede justificarse consigo misma.
  SELECT c.ocid, k.cubso, count(DISTINCT o.entidad_id) AS entidades,
         count(*) FILTER (o.concurso) AS con_concurso, count(*) AS total
  FROM candidata c JOIN compra k ON k.ocid = c.ocid JOIN compra o ON o.cubso = k.cubso AND o.entidad_id <> c.entidad_id
  GROUP BY c.ocid, k.cubso
), peor AS (
  -- Con varios códigos manda el menos llamativo: basta uno de compra directa habitual para que haya explicación.
  SELECT ocid, arg_min(entidades, (con_concurso / total, entidades, cubso)) AS entidades,
         arg_min(con_concurso, (con_concurso / total, entidades, cubso)) AS con_concurso,
         arg_min(total, (con_concurso / total, entidades, cubso)) AS total, min(con_concurso / total) AS cuota,
         min(entidades) AS menos_entidades
  FROM pares GROUP BY ocid
)
SELECT c.ocid, c.entidad_id, c.entidad, c.id AS sujeto_id, c.nombre AS sujeto, r.cuota AS valor, {{cuota}}::DOUBLE AS referencia,
       concat('Contratación directa por S/ ', printf('%.2f', c.monto), '. Otras ', r.entidades, ' entidades compraron lo mismo (mismo código de catálogo) ',
              r.total, ' veces, ', r.con_concurso, ' de ellas con concurso (', round(100 * r.cuota)::INT, ' %).') AS detalle,
       c.monto, c.fecha
FROM candidata c JOIN peor r USING (ocid)
WHERE r.cuota >= {{cuota}} AND r.menos_entidades >= {{minimo_entidades}}
