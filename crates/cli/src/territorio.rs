//! SPEC-0019: consultas para recorrer los datos (territorio → entidad → caso → proveedor). Las usan el CLI, el MCP y la consola.
use crate::servicio::{pagina_hasta, Servicio, AVISO};
use corrup_aplicacion::{Almacen, Codigo, Falla, Fila, Resultado};
use corrup_dominio::Ruc;
use serde_json::{json, Value};

const LECTURA: &str = "No es una clasificación de corrupción: quien compra más, o registra mejor sus compras, da más alertas. \
Las órdenes derivadas de un concurso repiten el monto de su proceso: no sumes los dos montos.";

/// Callao figura con un nombre en los procesos y otro en las órdenes.
pub fn depto(columna: &str) -> String {
    format!("CASE WHEN {columna} ILIKE 'PROV%CALLAO' THEN 'CALLAO' ELSE {columna} END")
}

/// `sede`: el departamento de cada entidad. `ubicada`: cada alerta con el RUC y el departamento de su entidad, también las
/// de órdenes, que no tienen proceso. Se unen por el proceso o, si no lo hay, por el RUC de la entidad.
pub fn ubicadas() -> String {
    format!("sede AS MATERIALIZED (
          SELECT ruc, min_by(entidad, fuente) AS entidad, min_by(departamento, fuente) AS departamento FROM (
            SELECT entidad_ruc AS ruc, min(entidad) AS entidad, min({d}) AS departamento, 1 AS fuente FROM orden GROUP BY 1
            UNION ALL SELECT entidad_ruc, min(entidad), min({d}), 2 FROM proceso WHERE entidad_ruc IS NOT NULL GROUP BY 1) GROUP BY 1),
        unico AS (SELECT ocid, min(entidad_ruc) AS ruc, min({d}) AS departamento FROM proceso GROUP BY 1),
        ubicada AS MATERIALIZED (
          SELECT a.*, coalesce(u.ruc, s.ruc) AS entidad_ruc, coalesce(u.departamento, s.departamento) AS departamento
          FROM alerta a LEFT JOIN unico u ON u.ocid = a.ocid LEFT JOIN sede s ON a.ocid IS NULL AND a.entidad_id = 'PE-RUC-' || s.ruc)",
        d = depto("departamento"))
}

/// Órdenes que cuentan como compra en soles.
const ORDEN_VALIDA: &str = "estado <> 'Anulada' AND moneda = 'Nuevos Soles'";

#[derive(Default, Clone, Debug, PartialEq)]
pub struct FiltroEntidades {
    pub texto: String,
    pub departamento: String,
    /// alertas (por defecto), tasa, monto o nombre.
    pub orden: String,
    pub limite: u32,
    pub pagina: u32,
}

/// Los números de orden que cita el detalle de una alerta: «… Órdenes: O/S-1, O/S-2.»
pub fn citadas(detalle: &str) -> Vec<String> {
    detalle.rsplit_once("Órdenes: ").map_or_else(Vec::new, |(_, l)| {
        l.trim_end().trim_end_matches('.').split(", ").filter(|n| !n.is_empty()).map(str::to_owned).collect()
    })
}

fn sin_entidad(ruc: &str) -> Falla {
    Falla::new(Codigo::NotFound, format!("no hay compras de la entidad con RUC {ruc}"),
        "Búscala por nombre con: corrup entidades --texto \"municipalidad de…\"")
}

impl Servicio {
    /// Compras y alertas de cada departamento.
    pub fn regiones(&self) -> Resultado<Value> {
        let filas = self.db()?.filas(&format!("WITH {u},
            o AS (SELECT {d} AS departamento, count(*) AS ordenes, sum(monto) AS monto_ordenes FROM orden WHERE {ORDEN_VALIDA} GROUP BY 1),
            p AS (SELECT {d} AS departamento, count(*) AS procesos, sum(monto_pen) AS monto_procesos FROM proceso GROUP BY 1),
            e AS (SELECT departamento, count(*) AS entidades FROM sede GROUP BY 1),
            a AS (SELECT departamento, count(*) AS alertas, count(DISTINCT entidad_ruc) AS entidades_con_alertas FROM ubicada GROUP BY 1)
            SELECT coalesce(departamento, 'SIN DATO') AS departamento, entidades, coalesce(ordenes, 0) AS ordenes, monto_ordenes,
                   coalesce(procesos, 0) AS procesos, monto_procesos, coalesce(alertas, 0) AS alertas,
                   coalesce(entidades_con_alertas, 0) AS entidades_con_alertas,
                   round(1000.0 * coalesce(alertas, 0) / nullif(coalesce(ordenes, 0) + coalesce(procesos, 0), 0), 2) AS alertas_por_mil_compras
            FROM e FULL JOIN o USING (departamento) FULL JOIN p USING (departamento) FULL JOIN a USING (departamento)
            ORDER BY alertas DESC, departamento", u = ubicadas(), d = depto("departamento")), &[])?;
        Ok(json!({"aviso": AVISO, "lectura": LECTURA, "regiones": filas}))
    }

    /// Entidades con sus compras y alertas. Devuelve cuántas cumplen el filtro y una página de ellas.
    pub fn entidades(&self, f: &FiltroEntidades) -> Resultado<(i64, Vec<Fila>)> {
        let por = match f.orden.as_str() {
            "" | "alertas" => "alertas DESC",
            "tasa" => "alertas_por_mil_compras DESC",
            "monto" => "greatest(coalesce(monto_ordenes, 0), coalesce(monto_procesos, 0)) DESC",
            "nombre" => "entidad",
            otro => return Err(Falla::new(Codigo::Usage, format!("no se puede ordenar por «{otro}»"), "Usa alertas, tasa, monto o nombre.")),
        };
        let mut filas = self.db()?.filas(&format!("WITH {u},
            o AS (SELECT entidad_ruc AS ruc, count(*) AS ordenes, sum(monto) AS monto_ordenes FROM orden WHERE {ORDEN_VALIDA} GROUP BY 1),
            p AS (SELECT entidad_ruc AS ruc, count(*) AS procesos, sum(monto_pen) AS monto_procesos FROM proceso GROUP BY 1),
            a AS (SELECT entidad_ruc AS ruc, count(*) AS alertas, count(DISTINCT regla) AS reglas FROM ubicada GROUP BY 1)
            SELECT ruc, entidad, departamento, coalesce(ordenes, 0) AS ordenes, monto_ordenes, coalesce(procesos, 0) AS procesos, monto_procesos,
                   coalesce(alertas, 0) AS alertas, coalesce(reglas, 0) AS reglas_distintas,
                   round(1000.0 * coalesce(alertas, 0) / nullif(coalesce(ordenes, 0) + coalesce(procesos, 0), 0), 2) AS alertas_por_mil_compras,
                   count(*) OVER () AS total
            FROM sede LEFT JOIN o USING (ruc) LEFT JOIN p USING (ruc) LEFT JOIN a USING (ruc)
            WHERE ($1 = '' OR ruc = $1 OR strip_accents(entidad) ILIKE '%' || strip_accents($1) || '%')
              AND ($2 = '' OR strip_accents(departamento) ILIKE strip_accents($2))
            ORDER BY {por} NULLS LAST, ruc {}", pagina_hasta(f.limite, f.pagina, 5_000), u = ubicadas()), &[f.texto.trim(), f.departamento.trim()])?;
        let total = filas.first().and_then(|x| x["total"].as_i64()).unwrap_or(0);
        filas.iter_mut().for_each(|x| { x.shift_remove("total"); });
        Ok((total, filas))
    }

    /// Proveedores con alertas, primero los que reúnen más reglas distintas: una sola señal dice poco; varias independientes, más.
    /// Una alerta de dos empresas («A+B») cuenta para las dos.
    pub fn proveedores(&self, texto: &str, limite: u32, pagina: u32) -> Resultado<(i64, Vec<Fila>)> {
        let mut filas = self.db()?.filas(&format!("WITH s AS (
              SELECT unnest(string_split(sujeto_id, '+')) AS id, sujeto_id, sujeto, regla, peso, entidad_id, monto FROM alerta),
            a AS (SELECT id[8:] AS ruc, min(CASE WHEN sujeto_id = id THEN sujeto END) AS nombre, count(*) AS alertas, count(DISTINCT regla) AS reglas_distintas,
                    list_sum(list_transform(list_distinct(list({{'r': regla, 'p': peso}})), lambda x: x.p)) AS puntaje,
                    count(DISTINCT entidad_id) AS entidades, max(monto) AS monto_mayor_alerta, list(DISTINCT regla ORDER BY regla) AS reglas
                  FROM s WHERE starts_with(id, 'PE-RUC-') GROUP BY 1),
            n AS (SELECT proveedor_ruc AS ruc, min(proveedor) AS nombre FROM orden SEMI JOIN (SELECT ruc FROM a WHERE nombre IS NULL) x ON x.ruc = proveedor_ruc GROUP BY 1
                  UNION ALL SELECT proveedor_id[8:], min(proveedor) FROM postor SEMI JOIN (SELECT ruc FROM a WHERE nombre IS NULL) x ON 'PE-RUC-' || x.ruc = proveedor_id GROUP BY 1),
            m AS (SELECT ruc, min(nombre) AS otro FROM n GROUP BY 1)
            SELECT ruc, coalesce(nombre, otro, ruc) AS proveedor, reglas_distintas, puntaje, alertas, entidades, monto_mayor_alerta, reglas, count(*) OVER () AS total
            FROM a LEFT JOIN m USING (ruc)
            WHERE $1 = '' OR ruc = $1 OR strip_accents(coalesce(nombre, otro, '')) ILIKE '%' || strip_accents($1) || '%'
            ORDER BY reglas_distintas DESC, puntaje DESC, alertas DESC, ruc {}", pagina_hasta(limite, pagina, 1_000)), &[texto.trim()])?;
        let total = filas.first().and_then(|x| x["total"].as_i64()).unwrap_or(0);
        filas.iter_mut().for_each(|x| { x.shift_remove("total"); });
        Ok((total, filas))
    }

    /// Perfil de una entidad: cuánto compra, cómo, a quién y qué alertas tiene.
    pub fn entidad(&self, ruc: &str) -> Resultado<Value> {
        let ruc: Ruc = ruc.parse()?;
        let (a, r) = (self.db()?, ruc.as_str());
        let de = |sql: &str| a.filas(sql, &[r]);
        let u = ubicadas();
        let resumen = de(&format!("WITH {u} SELECT ruc, entidad, departamento,
              (SELECT count(*) FROM orden WHERE entidad_ruc = $1 AND {ORDEN_VALIDA}) AS ordenes,
              (SELECT sum(monto) FROM orden WHERE entidad_ruc = $1 AND {ORDEN_VALIDA}) AS monto_ordenes,
              (SELECT count(DISTINCT proveedor_ruc) FROM orden WHERE entidad_ruc = $1 AND {ORDEN_VALIDA}) AS proveedores,
              (SELECT count(*) FROM proceso WHERE entidad_ruc = $1) AS procesos,
              (SELECT sum(monto_pen) FROM proceso WHERE entidad_ruc = $1) AS monto_procesos,
              (SELECT count(*) FROM ubicada WHERE entidad_ruc = $1) AS alertas
            FROM sede WHERE ruc = $1"))?.into_iter().next().ok_or_else(|| sin_entidad(r))?;
        Ok(json!({
            "aviso": AVISO,
            "lectura": LECTURA,
            "resumen": resumen,
            "alertas_por_regla": de(&format!("WITH {u} SELECT regla, count(*) AS alertas, max(monto) AS monto_mayor, max(fecha) AS ultima
                FROM ubicada WHERE entidad_ruc = $1 GROUP BY 1 ORDER BY 2 DESC, 1"))?,
            // El porcentaje del país da contra qué comparar el de la entidad.
            "como_compra": de(&format!("WITH t AS (SELECT regexp_replace(tipo, '\\s*\\(.*$', '') AS tipo, count(*) FILTER (entidad_ruc = $1) AS ordenes,
                    sum(monto) FILTER (entidad_ruc = $1) AS monto, sum(monto) AS pais FROM orden WHERE {ORDEN_VALIDA} GROUP BY 1)
                SELECT tipo, ordenes, monto, round(100 * monto / sum(monto) OVER (), 1) AS porcentaje, round(100 * pais / sum(pais) OVER (), 1) AS porcentaje_pais
                FROM t QUALIFY ordenes > 0 ORDER BY monto DESC"))?,
            "proveedores": de(&format!("SELECT proveedor_ruc AS ruc, min(proveedor) AS proveedor, count(*) AS ordenes, sum(monto) AS monto,
                    round(100 * sum(monto) / sum(sum(monto)) OVER (), 1) AS porcentaje, min(emision) AS primera, max(emision) AS ultima
                FROM orden WHERE entidad_ruc = $1 AND {ORDEN_VALIDA} GROUP BY 1 ORDER BY 4 DESC, 1 LIMIT 50"))?,
            "meses": de(&format!("SELECT mes, count(*) AS ordenes, sum(monto) AS monto FROM orden WHERE entidad_ruc = $1 AND {ORDEN_VALIDA} GROUP BY 1 ORDER BY 1"))?,
        }))
    }

    /// Una alerta con su ficha y, si es de órdenes, las órdenes de esa entidad y esos proveedores en el año anterior a ella.
    pub fn caso(&self, clave: &str) -> Resultado<Value> {
        let a = self.db()?;
        let alerta = a.filas("SELECT * FROM alerta WHERE id = $1 LIMIT 1", &[clave.trim()])?.into_iter().next()
            .ok_or_else(|| Falla::new(Codigo::NotFound, format!("no encuentro la alerta «{clave}»"),
                "Usa la «clave» que devuelve alertas. Si es un OCID, usa expediente. Las claves cambian al volver a analizar con otra versión de la regla."))?;
        let texto = |k: &str| alerta[k].as_str().unwrap_or_default().to_owned();
        let ficha = self.reglas()?.into_iter().find(|r| alerta["regla"] == r.id.as_str()).map(|r| json!({
            "titulo": r.titulo, "pregunta": r.pregunta, "madurez": r.madurez, "norma": r.norma_para(alerta["fecha"].as_str()),
            "explicaciones_inocentes": r.explicaciones_inocentes, "como_verificar": r.como_verificar, "limites": r.limites,
            "version_actual": r.version}));
        let (mut ordenes, mut total) = (vec![], 0);
        if alerta["ocid"].is_null() {
            let citadas = citadas(&texto("detalle"));
            ordenes = a.filas(&format!("SELECT emision, numero, proveedor_ruc, proveedor, objeto, monto, estado, tipo, descripcion, count(*) OVER () AS total
                FROM (SELECT DISTINCT emision, numero, proveedor_ruc, proveedor, objeto, monto, estado, tipo, descripcion FROM orden
                  WHERE 'PE-RUC-' || entidad_ruc = $1 AND list_contains(string_split($2, '+'), 'PE-RUC-' || proveedor_ruc) AND {ORDEN_VALIDA}
                    AND emision BETWEEN $3::DATE - INTERVAL 1 YEAR AND $3::DATE + INTERVAL 1 MONTH)
                ORDER BY list_contains(string_split($4, ', '), numero) DESC, abs(date_diff('day', emision, $3::DATE)), numero LIMIT 200"),
                &[&texto("entidad_id"), &texto("sujeto_id"), &texto("fecha"), &citadas.join(", ")])?;
            total = ordenes.first().and_then(|x| x["total"].as_i64()).unwrap_or(0);
            for o in &mut ordenes {
                o.shift_remove("total");
                let c = o["numero"].as_str().is_some_and(|n| citadas.iter().any(|x| x == n));
                o.insert("citada".into(), json!(c));
            }
        }
        Ok(json!({"aviso": AVISO, "alerta": alerta, "ficha": ficha, "total_ordenes": total,
            "revision_de_la_persona": self.revisiones()?.get(clave.trim()),
            "nota_ordenes": "Órdenes de la misma entidad y proveedor desde un año antes de la alerta hasta un mes después, las citadas primero. \
La alerta cita como mucho cinco, las de mayor monto; las demás dan contexto y no todas son de la misma compra.", "ordenes": ordenes}))
    }

    /// CA-8: reglas cuyas alertas guardadas no son de su versión actual. Tras actualizar el programa hay que volver a analizar.
    pub fn por_reevaluar(&self) -> Resultado<Vec<Value>> {
        let a = self.db()?;
        // Las alertas de antes de SPEC-0019 no tienen su evaluación anotada: vale la versión que llevan.
        let mut guardadas = a.filas("SELECT regla, version FROM evaluacion", &[])?;
        for x in a.filas("SELECT regla, max(version) AS version FROM alerta GROUP BY 1", &[])? {
            if !guardadas.iter().any(|g| g["regla"] == x["regla"]) { guardadas.push(x); }
        }
        Ok(self.reglas()?.iter().filter_map(|r| {
            let v = guardadas.iter().find(|g| g["regla"] == r.id.as_str()).map(|g| g["version"].clone());
            (v != Some(json!(r.version))).then(|| json!({"regla": r.id, "version_actual": r.version,
                "motivo": if v.is_some() { "sus alertas son de otra versión" } else { "nunca se evaluó" }, "version_guardada": v}))
        }).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::servicio::Filtro;
    use corrup_infra::{AlmacenDuck, Rutas};

    /// Una base con dos departamentos, Callao escrito de dos formas, una alerta de proceso y dos de órdenes.
    fn con_datos(nombre: &str, f: impl FnOnce(&Servicio)) {
        let dir = std::env::temp_dir().join(format!("corrup-{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let rutas = Rutas { base: dir.clone() };
        let menor = "Contrataciones hasta 8 UIT (No incluye las derivadas)";
        let orden = |e: &str, d: &str, n: &str, estado: &str, monto: u32, prov: &str, f: &str| format!(
            "INSERT INTO orden VALUES ('{}','{e}','ENT {e}','{d}','{n}','COSA','BIENES','{estado}','{menor}',{monto},'Nuevos Soles','{prov}','P{prov}','{f}');", &f[..7]);
        let alerta = |id: &str, regla: &str, ocid: &str, e: &str, s: &str, detalle: &str| format!(
            "INSERT INTO alerta VALUES ('{id}','{regla}',1,3,{ocid},'{e}','ENT','{s}','P',1,2,'{detalle}',100,'2026-03-20',now()::TIMESTAMP);");
        let d = [
            String::from("INSERT INTO proceso VALUES ('2026-01','o1','T','D','LP','goods','PE-CONSUCODE-1','ENT 20000000001','20000000001','CALLAO',1000,'2026-01-01',1,3);"),
            orden("20000000001", "PROV.CONSTITUC.DEL CALLAO", "O/S-1", "Emitida", 10, "20100000001", "2026-03-10"),
            orden("20000000001", "PROV.CONSTITUC.DEL CALLAO", "O/S-12", "Emitida", 20, "20100000001", "2026-03-20"),
            orden("20000000001", "PROV.CONSTITUC.DEL CALLAO", "O/S-9", "Anulada", 999, "20100000001", "2026-03-20"),
            orden("20000000010", "PUNO", "O/C-7", "Emitida", 30, "20100000002", "2026-03-11"),
            alerta("a1", "postor-unico", "'o1'", "PE-CONSUCODE-1", "PE-RUC-20100000001", "x"),
            alerta("a2", "fraccionamiento", "NULL", "PE-RUC-20000000001", "PE-RUC-20100000001", "2 órdenes. Órdenes: O/S-12."),
            alerta("a3", "fraccionamiento", "NULL", "PE-RUC-20000000010", "PE-RUC-20100000002+PE-RUC-20100000001", "1 orden. Órdenes: O/C-7."),
        ].concat();
        AlmacenDuck::abrir(&rutas).unwrap().ejecutar(&d).unwrap();
        f(&Servicio { rutas, reglas_propias: None });
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn filtrar_por_departamento_no_esconde_las_alertas_de_ordenes() {
        con_datos("depto", |s| {
            let total = |d: &str| s.alertas(&Filtro { departamento: d.into(), limite: 50, pagina: 1, ..Filtro::default() }).unwrap().0;
            assert_eq!((total(""), total("CALLAO"), total("puno")), (3, 2, 1));
            let r = s.regiones().unwrap();
            let r = r["regiones"].as_array().unwrap();
            assert_eq!(r.len(), 2, "Callao es un solo departamento: {r:?}");
            assert_eq!(r.iter().map(|x| x["alertas"].as_i64().unwrap()).sum::<i64>(), 3);
            assert_eq!((&r[0]["departamento"], &r[0]["ordenes"], &r[0]["procesos"]), (&json!("CALLAO"), &json!(2), &json!(1)), "sin la anulada");
        });
    }

    #[test]
    fn el_caso_muestra_sus_ordenes_y_marca_solo_las_citadas() {
        con_datos("caso", |s| {
            let c = s.caso("a2").unwrap();
            let o: Vec<_> = c["ordenes"].as_array().unwrap().iter().map(|o| (o["numero"].as_str().unwrap(), o["citada"].as_bool().unwrap())).collect();
            assert_eq!(o, [("O/S-12", true), ("O/S-1", false)], "«O/S-1» no es «O/S-12», y la anulada no cuenta");
            assert!(!c["ficha"]["explicaciones_inocentes"].as_array().unwrap().is_empty());
            assert_eq!(s.caso("a3").unwrap()["ordenes"].as_array().unwrap().len(), 1, "una alerta de dos proveedores busca en los dos");
            assert_eq!(s.caso("nada").unwrap_err().code, Codigo::NotFound);
        });
    }

    #[test]
    fn entidades_y_proveedores_suman_todas_sus_alertas() {
        con_datos("perfil", |s| {
            let (n, e) = s.entidades(&FiltroEntidades { limite: 10, pagina: 1, ..Default::default() }).unwrap();
            assert_eq!((n, &e[0]["ruc"], &e[0]["alertas"], &e[0]["departamento"]), (2, &json!("20000000001"), &json!(2), &json!("CALLAO")));
            assert!(s.entidades(&FiltroEntidades { orden: "1; DROP".into(), ..Default::default() }).is_err());
            let x = s.entidad("20000000001").unwrap();
            assert_eq!((&x["resumen"]["alertas"], &x["resumen"]["ordenes"], &x["proveedores"][0]["porcentaje"]), (&json!(2), &json!(2), &json!(100.0)));
            let (_, p) = s.proveedores("", 10, 1).unwrap();
            assert_eq!((&p[0]["ruc"], &p[0]["reglas_distintas"], &p[0]["alertas"]), (&json!("20100000001"), &json!(2), &json!(3)));
        });
    }

    #[test]
    fn avisa_si_las_alertas_son_de_otra_version() {
        con_datos("version", |s| {
            let r = s.por_reevaluar().unwrap();
            let de = |id: &str| r.iter().find(|x| x["regla"] == id).map(|x| x["version_guardada"].clone());
            assert_eq!(de("fraccionamiento"), Some(json!(1)), "la regla va por la v2");
            assert_eq!(de("concentracion"), Some(Value::Null));
            s.analizar(&|_| {}).unwrap();
            assert_eq!(s.por_reevaluar().unwrap(), Vec::<Value>::new(), "una regla evaluada con cero alertas está al día");
        });
    }

    #[test]
    fn lee_los_numeros_citados() {
        assert_eq!(citadas("3 órdenes … Órdenes: O/S-1, O/C-2."), ["O/S-1", "O/C-2"]);
        assert!(citadas("sin lista").is_empty());
    }
}
