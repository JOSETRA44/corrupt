-- SPEC-0031: la buena pro de una obra o consultoría de obra excede el valor referencial en más del 10 %, que el
-- TUO de la Ley 30225 (art. 28.2) manda rechazar. Solo lo convocado bajo ese TUO.
SELECT convocatoria AS ocid, entidad_id, entidad, proveedor_id AS sujeto_id, proveedor AS sujeto,
       adjudicado / referencial AS valor, 1.10 AS referencia,
       concat('Ítem ', item, ' (', objeto, ', ', tipo, '): se adjudicó S/ ', printf('%.2f', adjudicado), ' con un valor referencial de S/ ',
              printf('%.2f', referencial), ', un ', printf('%.1f', 100 * (adjudicado / referencial - 1)), ' % más.') AS detalle,
       adjudicado AS monto, fecha
FROM buena_pro
WHERE objeto IN ('Obra', 'Consultoría de Obra')
  AND regexp_matches(tipo, {{procedimientos}})
  AND estado IN ('Contratado', 'Consentido', 'Adjudicado')
  AND convocada <= DATE {{ultima_convocatoria}}
  AND referencial > 0 AND adjudicado > {{exceso}} * referencial + 1
  AND proveedor_id IS NOT NULL
