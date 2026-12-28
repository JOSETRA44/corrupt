WITH vinculo AS (
  SELECT a.ocid, a.proveedor_id AS id1, a.proveedor AS n1, b.proveedor_id AS id2, b.proveedor AS n2,
         min(sa.rol || ' / ' || sb.rol) AS roles, count(DISTINCT sa.persona_id) AS personas
  FROM postor a
  JOIN postor b ON a.ocid = b.ocid AND a.proveedor_id < b.proveedor_id
  JOIN socio sa ON sa.ruc = substr(a.proveedor_id, 8)
  JOIN socio sb ON sb.ruc = substr(b.proveedor_id, 8) AND sb.persona_id = sa.persona_id
  JOIN proceso p ON p.ocid = a.ocid AND p.metodo IN {{metodos}}
    AND sa.desde <= p.publicado AND sb.desde <= p.publicado
  GROUP BY ALL
), gano AS (SELECT DISTINCT ocid, proveedor_id FROM adjudicacion)
SELECT v.ocid, p.entidad_id, p.entidad, v.id1 || '+' || v.id2 AS sujeto_id, v.n1 || ' y ' || v.n2 AS sujeto,
       v.personas::DOUBLE AS valor, 0.0 AS referencia,
       concat('Comparten ', v.personas, ' persona(s) (', v.roles, '). ',
              CASE WHEN EXISTS (SELECT 1 FROM gano g WHERE g.ocid = v.ocid AND g.proveedor_id IN (v.id1, v.id2))
                   THEN 'Una de ellas ganó.' ELSE 'Ninguna ganó.' END) AS detalle,
       p.monto_pen AS monto, p.publicado AS fecha
FROM vinculo v JOIN proceso p USING (ocid)
