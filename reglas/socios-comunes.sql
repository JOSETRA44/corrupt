-- Primero se cruzan empresas (pocas) y después procesos: al revés, la memoria se agota.
WITH participa AS (
  -- Una fila por empresa y proceso: un RUC escrito con dos nombres no duplica la alerta.
  SELECT t.ocid, substr(t.proveedor_id, 8) AS ruc, min(t.proveedor) AS proveedor
  FROM postor t JOIN proceso p USING (ocid) WHERE regexp_matches(p.metodo, {{metodos}}) GROUP BY ALL
), persona AS (
  SELECT ruc, persona_id, min(rol) AS rol, min(desde) AS desde
  FROM socio WHERE ruc IN (SELECT ruc FROM participa) GROUP BY ruc, persona_id
), par AS MATERIALIZED (
  SELECT a.ruc AS r1, b.ruc AS r2, a.persona_id, a.rol || ' / ' || b.rol AS roles, greatest(a.desde, b.desde) AS desde
  FROM persona a JOIN persona b ON a.persona_id = b.persona_id AND a.ruc < b.ruc
), empresas AS MATERIALIZED (
  SELECT ocid, count(DISTINCT ruc) AS identificadas FROM participa GROUP BY ocid
), vinculo AS (
  SELECT a.ocid, 'PE-RUC-' || par.r1 AS id1, a.proveedor AS n1, 'PE-RUC-' || par.r2 AS id2, b.proveedor AS n2,
         min(par.roles) AS roles, count(DISTINCT par.persona_id) AS personas
  FROM par JOIN participa a ON a.ruc = par.r1 JOIN participa b ON b.ocid = a.ocid AND b.ruc = par.r2
  JOIN proceso p ON p.ocid = a.ocid AND par.desde <= p.publicado
  GROUP BY ALL
), caso AS (
  SELECT v.*, EXISTS (SELECT 1 FROM adjudicacion g WHERE g.ocid = v.ocid AND g.proveedor_id IN (v.id1, v.id2)) AS gano
  FROM vinculo v
)
SELECT v.ocid, p.entidad_id, p.entidad, v.id1 || '+' || v.id2 AS sujeto_id, v.n1 || ' y ' || v.n2 AS sujeto,
       v.personas::DOUBLE AS valor, 0.0 AS referencia,
       concat('Comparten ', v.personas, ' persona(s) (', v.roles, '). ',
              CASE WHEN v.gano THEN 'Una de ellas ganó' ELSE 'Ninguna figura como ganadora' END,
              ' entre ', p.ofertas, ' postores según el OECE. Falta confirmar en el reporte del SEACE que ambas ofertaron.') AS detalle,
       p.monto_pen AS monto, p.publicado AS fecha
FROM caso v JOIN proceso p USING (ocid) JOIN empresas e USING (ocid)
-- Si hay más empresas que postores declarados, la lista mezcla convocatorias y no prueba que coincidieran.
WHERE e.identificadas = p.ofertas AND (v.gano OR p.ofertas <= {{pocas_ofertas}})
