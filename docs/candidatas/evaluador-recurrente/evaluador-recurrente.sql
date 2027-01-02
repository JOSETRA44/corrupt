-- Un proveedor que gana casi siempre que evalúa cierta persona, y casi nunca cuando no evalúa.
WITH gano AS (
  SELECT DISTINCT split_part(a.adjudicacion_id, '-', 1) AS conv, p.entidad_id, a.proveedor_id
  FROM adjudicacion a JOIN proceso p USING (ocid)
  WHERE regexp_matches(p.metodo, 'Licitaci|Concurso|Adjudicaci.n Simpl')
), concurso AS (
  SELECT DISTINCT conv, entidad_id FROM gano
), evalua AS (
  -- El mismo nombre en otro orden es la misma persona; dos personas con el mismo nombre se confunden (está en los límites).
  SELECT DISTINCT c.conv, c.entidad_id, list_sort(regexp_extract_all(upper(strip_accents(m.integrante)), '[A-Z]+')) AS persona
  FROM concurso c JOIN comite m ON m.convocatoria = c.conv
), carga AS (
  SELECT entidad_id, persona, count(*) AS concursos FROM evalua GROUP BY ALL HAVING count(*) >= {{concursos}}
), juntos AS (
  SELECT e.entidad_id, e.persona, g.proveedor_id, count(*) AS gana FROM evalua e JOIN gano g USING (conv, entidad_id)
  GROUP BY ALL HAVING count(*) >= {{victorias}}
), total AS (
  SELECT entidad_id, count(*) AS concursos FROM concurso GROUP BY 1
), victorias AS (
  SELECT entidad_id, proveedor_id, count(*) AS gana FROM gano GROUP BY ALL
), par AS (
  SELECT j.entidad_id, j.proveedor_id, j.gana, c.concursos, v.gana - j.gana AS gana_sin, t.concursos - c.concursos AS sin
  FROM juntos j JOIN carga c USING (entidad_id, persona) JOIN total t USING (entidad_id) JOIN victorias v USING (entidad_id, proveedor_id)
  WHERE j.gana >= {{parte}} * c.concursos AND t.concursos - c.concursos >= {{concursos}}
    AND v.gana - j.gana <= {{parte_sin}} * (t.concursos - c.concursos)
  -- Un comité de tres que siempre va junto es una sola señal.
  QUALIFY row_number() OVER (PARTITION BY j.entidad_id, j.proveedor_id ORDER BY j.gana / c.concursos DESC, j.gana DESC, c.concursos) = 1
)
SELECT NULL::VARCHAR AS ocid, p.entidad_id, n.entidad, p.proveedor_id AS sujeto_id, n.proveedor AS sujeto,
       p.gana / p.concursos AS valor, p.gana_sin / p.sin AS referencia,
       concat('Ganó ', p.gana, ' de ', p.concursos, ' concursos que evaluó una misma persona, y ', p.gana_sin, ' de ', p.sin, ' de los demás.') AS detalle,
       n.monto, n.fecha
FROM par p JOIN (
  SELECT q.entidad_id, a.proveedor_id, min(q.entidad) AS entidad, min(a.proveedor) AS proveedor,
         sum(a.monto) FILTER (a.moneda = 'PEN') AS monto, max(a.fecha) AS fecha
  FROM adjudicacion a JOIN proceso q USING (ocid) GROUP BY ALL
) n USING (entidad_id, proveedor_id)
