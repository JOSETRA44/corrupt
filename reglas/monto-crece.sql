SELECT c.ocid, p.entidad_id, p.entidad, a.id AS sujeto_id, a.nombre AS sujeto,
       c.monto_final / c.monto AS valor, CASE WHEN p.categoria = 'works' THEN {{tope_obras}} ELSE {{tope_general}} END AS referencia,
       concat('El contrato ', c.titulo, ' pasó de ', printf('%.2f', c.monto), ' a ', printf('%.2f', c.monto_final), ' ', c.moneda,
              ' (+', round(100 * (c.monto_final / c.monto - 1), 1), ' %).') AS detalle,
       c.monto_final AS monto, c.firmado AS fecha
FROM contrato c JOIN proceso p USING (ocid)
-- Una adjudicación con varios proveedores (consorcio) muestra el de id menor, no el primero que aparezca.
LEFT JOIN (SELECT ocid, adjudicacion_id, min(proveedor_id) AS id, arg_min(proveedor, (proveedor_id, proveedor)) AS nombre
           FROM adjudicacion GROUP BY ALL) a ON a.ocid = c.ocid AND a.adjudicacion_id = c.adjudicacion_id
WHERE c.monto > 0 AND c.monto_final / c.monto >= CASE WHEN p.categoria = 'works' THEN {{tope_obras}} ELSE {{tope_general}} END
