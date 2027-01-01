-- SPEC-0001: solo cuenta a quienes ofertaron al mismo ítem de la misma convocatoria, no a los postores que lista el OECE.
-- El orden importa: primero las empresas que comparten persona y después el cruce por ítem; al revés se agota la memoria.
WITH convocada AS MATERIALIZED (
  -- El id de la adjudicación empieza por la convocatoria que se adjudicó; los OCID recientes terminan en la suya.
  SELECT ocid, split_part(adjudicacion_id, '-', 1) AS convocatoria FROM adjudicacion
  UNION SELECT ocid, regexp_extract(ocid, '-seacev3-([0-9]+)$', 1) FROM proceso WHERE regexp_matches(ocid, '-seacev3-[0-9]+$')
), ofertante AS MATERIALIZED (
  -- Una fila por empresa e ítem: un RUC escrito con dos nombres no duplica la alerta.
  SELECT c.ocid, f.convocatoria, f.item, substr(f.proveedor_id, 8) AS ruc, min(f.proveedor) AS proveedor
  FROM oferta f JOIN convocada c USING (convocatoria) JOIN proceso p USING (ocid)
  WHERE regexp_matches(p.metodo, {{metodos}}) GROUP BY ALL
), por_item AS MATERIALIZED (
  SELECT ocid, convocatoria, item, count(*) AS ofertas FROM ofertante GROUP BY ALL
), persona AS MATERIALIZED (
  SELECT ruc, persona_id, min(rol) AS rol, min(desde) AS desde
  FROM socio WHERE ruc IN (SELECT ruc FROM ofertante) GROUP BY ruc, persona_id
), par AS MATERIALIZED (
  SELECT a.ruc AS r1, b.ruc AS r2, a.persona_id, a.rol || ' / ' || b.rol AS roles, greatest(a.desde, b.desde) AS desde
  FROM persona a JOIN persona b ON a.persona_id = b.persona_id AND a.ruc < b.ruc
), con_vinculo AS MATERIALIZED (
  SELECT * FROM ofertante WHERE ruc IN (SELECT r1 FROM par UNION SELECT r2 FROM par)
), vinculo AS (
  SELECT a.ocid, 'PE-RUC-' || par.r1 AS id1, min(a.proveedor) AS n1, 'PE-RUC-' || par.r2 AS id2, min(b.proveedor) AS n2,
         min(par.roles) AS roles, count(DISTINCT par.persona_id) AS personas,
         count(DISTINCT (a.convocatoria, a.item)) AS items, min(i.ofertas) AS ofertas
  FROM con_vinculo a JOIN con_vinculo b ON b.ocid = a.ocid AND b.convocatoria = a.convocatoria AND b.item = a.item AND a.ruc < b.ruc
  JOIN par ON par.r1 = a.ruc AND par.r2 = b.ruc
  JOIN por_item i ON i.ocid = a.ocid AND i.convocatoria = a.convocatoria AND i.item = a.item
  JOIN proceso p ON p.ocid = a.ocid AND par.desde <= p.publicado
  GROUP BY a.ocid, par.r1, par.r2
), caso AS (
  SELECT v.*, EXISTS (SELECT 1 FROM adjudicacion g WHERE g.ocid = v.ocid AND g.proveedor_id IN (v.id1, v.id2)) AS gano
  FROM vinculo v
)
SELECT v.ocid, p.entidad_id, p.entidad, v.id1 || '+' || v.id2 AS sujeto_id, v.n1 || ' y ' || v.n2 AS sujeto,
       v.personas::DOUBLE AS valor, 0.0 AS referencia,
       concat('Comparten ', v.personas, ' persona(s) (', v.roles, ') y ambas ofertaron en ', v.items, ' ítem(s) del proceso; en el de menos competencia hubo ',
              v.ofertas, ' ofertas. ', CASE WHEN v.gano THEN 'Una de ellas ganó.' ELSE 'Ninguna figura como ganadora.' END) AS detalle,
       p.monto_pen AS monto, p.publicado AS fecha
FROM caso v JOIN proceso p USING (ocid)
WHERE v.gano OR v.ofertas <= {{pocas_ofertas}}
