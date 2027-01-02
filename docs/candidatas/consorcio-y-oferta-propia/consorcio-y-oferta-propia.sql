-- SPEC-0036: en el mismo ítem, un consorcio gana y uno de sus integrantes presentó además su propia oferta.
WITH gana AS (
  SELECT DISTINCT convocatoria, item, entidad_id, entidad, proveedor_id AS consorcio_id, proveedor AS consorcio, fecha
  FROM buena_pro WHERE estado IN ('Contratado', 'Consentido', 'Adjudicado') AND proveedor_id IS NOT NULL
), doble AS (
  SELECT g.*, k.integrante_id, k.integrante
  FROM gana g JOIN consorcio k ON k.consorcio_id = g.consorcio_id
  WHERE EXISTS (SELECT 1 FROM oferta o WHERE o.convocatoria = g.convocatoria AND o.item = g.item AND o.proveedor_id = k.integrante_id)
)
SELECT convocatoria AS ocid, entidad_id, min(entidad) AS entidad, integrante_id AS sujeto_id, min(integrante) AS sujeto,
       1.0 AS valor, 0.0 AS referencia,
       concat('En el ítem ', item, ' ganó un consorcio del que es integrante, y además presentó su propia oferta.') AS detalle,
       NULL::DOUBLE AS monto, max(fecha) AS fecha
FROM doble GROUP BY convocatoria, item, entidad_id, integrante_id
