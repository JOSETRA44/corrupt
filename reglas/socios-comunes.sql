-- El orden importa: primero los procesos que pueden alertar, luego las empresas que comparten persona y solo entonces sus nombres.
-- Al revés, cruzar los 2,7 millones de postores agota la memoria y el disco temporal.
WITH inscrito AS MATERIALIZED (
  SELECT DISTINCT t.ocid, substr(t.proveedor_id, 8) AS ruc
  FROM postor t JOIN proceso p USING (ocid) WHERE regexp_matches(p.metodo, {{metodos}})
), empresas AS MATERIALIZED (
  -- Si hay más empresas que postores declarados, la lista mezcla convocatorias y no prueba que coincidieran.
  SELECT ocid FROM inscrito JOIN proceso p USING (ocid) GROUP BY ocid, p.ofertas HAVING count(*) = p.ofertas
), persona AS MATERIALIZED (
  SELECT ruc, persona_id, min(rol) AS rol, min(desde) AS desde
  FROM socio WHERE ruc IN (SELECT ruc FROM inscrito JOIN empresas USING (ocid)) GROUP BY ruc, persona_id
), par AS MATERIALIZED (
  SELECT a.ruc AS r1, b.ruc AS r2, a.persona_id, a.rol || ' / ' || b.rol AS roles, greatest(a.desde, b.desde) AS desde
  FROM persona a JOIN persona b ON a.persona_id = b.persona_id AND a.ruc < b.ruc
), con_vinculo AS MATERIALIZED (
  -- Una fila por empresa y proceso: un RUC escrito con dos nombres no duplica la alerta.
  SELECT t.ocid, substr(t.proveedor_id, 8) AS ruc, min(t.proveedor) AS proveedor
  FROM postor t JOIN empresas USING (ocid)
  WHERE substr(t.proveedor_id, 8) IN (SELECT r1 FROM par UNION SELECT r2 FROM par) GROUP BY ALL
), vinculo AS (
  SELECT a.ocid, 'PE-RUC-' || par.r1 AS id1, a.proveedor AS n1, 'PE-RUC-' || par.r2 AS id2, b.proveedor AS n2,
         min(par.roles) AS roles, count(DISTINCT par.persona_id) AS personas
  FROM con_vinculo a JOIN con_vinculo b ON b.ocid = a.ocid AND a.ruc < b.ruc JOIN par ON par.r1 = a.ruc AND par.r2 = b.ruc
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
FROM caso v JOIN proceso p USING (ocid)
WHERE v.gano OR p.ofertas <= {{pocas_ofertas}}
