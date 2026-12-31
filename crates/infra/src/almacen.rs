use crate::{ocds, Conosce, LectorHash, Oece, Rutas};
use corrup_aplicacion::{Almacen, Codigo, Falla, Fila, Resultado};
use corrup_dominio::{Mes, Regla};
use duckdb::{params, params_from_iter, AccessMode, Config, Connection};
use std::{fs::File, io::BufReader, path::Path};

pub struct AlmacenDuck {
    pub(crate) con: Connection,
}

/// El tope temporal evita que una consulta pesada llene el disco del usuario.
const LIMITES: &str = "SET memory_limit='2GB'; SET max_temp_directory_size='1GB'; SET preserve_insertion_order=false;";

fn sql(e: duckdb::Error) -> Falla {
    let m = e.to_string();
    if m.contains("being used by another process") || m.contains("Conflicting lock") {
        return Falla::new(Codigo::Internal, "la base de datos está en uso por otro proceso de corrup",
            "Espera a que termine la sincronización o el análisis y repite.");
    }
    Falla::interna(m)
}

/// `2026-11-04T18:06:00-05:00` → `2026-11-04`. Ya viene en hora de Lima.
fn dia(f: &Option<String>) -> Option<&str> {
    f.as_deref().and_then(|t| t.get(..10))
}

impl AlmacenDuck {
    pub fn abrir(rutas: &Rutas) -> Resultado<Self> {
        Self::con(Connection::open(rutas.base_datos()).map_err(sql)?)
    }

    pub fn en_memoria() -> Resultado<Self> {
        Self::con(Connection::open_in_memory().map_err(sql)?)
    }

    fn con(con: Connection) -> Resultado<Self> {
        con.execute_batch(LIMITES).map_err(sql)?;
        con.execute_batch(include_str!("esquema.sql")).map_err(sql)?;
        Ok(Self { con })
    }

    /// Solo lectura, sin acceso a archivos ni red: apta para SQL escrito por un agente.
    pub fn abrir_lectura(rutas: &Rutas) -> Resultado<Self> {
        let base = rutas.base_datos();
        if !base.exists() {
            return Err(Falla::new(Codigo::NotFound, "todavía no hay datos cargados",
                "Ejecuta: corrup sync --desde 2026-01  y luego: corrup analizar"));
        }
        let cfg = Config::default().access_mode(AccessMode::ReadOnly).map_err(sql)?;
        let con = Connection::open_with_flags(base, cfg).map_err(sql)?;
        con.execute_batch(LIMITES).map_err(sql)?;
        con.execute_batch("SET enable_external_access=false; SET lock_configuration=true;").map_err(sql)?;
        Ok(Self { con })
    }

    fn cargar(&self, mes: Mes, archivo: &Path, huella: &str) -> Resultado<u64> {
        let m = mes.to_string();
        for tabla in ["proceso", "item", "postor", "adjudicacion", "contrato", "documento"] {
            self.con.execute(&format!("DELETE FROM {tabla} WHERE mes = ?"), [&m]).map_err(sql)?;
        }
        let ap = |t: &str| self.con.appender(t).map_err(sql);
        let (mut procesos, mut items, mut postores) = (ap("proceso")?, ap("item")?, ap("postor")?);
        let (mut adj, mut contratos, mut docs) = (ap("adjudicacion")?, ap("contrato")?, ap("documento")?);

        let mut guardar = |p: ocds::Proceso| -> duckdb::Result<()> {
            let (t, o) = (&p.tender, &p.ocid);
            let entidad = p.parties.iter().find(|x| x.id == p.buyer.id);
            let ruc = entidad.and_then(|e| e.additional_identifiers.iter()
                .find(|i| i.scheme.as_deref() == Some("PE-RUC"))).map(|i| i.id.as_str());
            let depto = entidad.and_then(|e| e.address.as_ref()).and_then(|a| a.department.as_deref());
            let inscritos = i32::try_from(t.tenderers.len()).unwrap_or(i32::MAX);
            procesos.append_row(params![
                m, o, t.title, t.description, t.procurement_method_details, t.main_procurement_category,
                p.buyer.id, p.buyer.name, ruc, depto, t.value.as_ref().and_then(|v| v.amount_pen),
                dia(&t.date_published), t.number_of_tenderers, inscritos
            ])?;
            for i in &t.items {
                let v = i.total_value.as_ref();
                let unspsc = i.additional_classifications.iter()
                    .find(|c| c.scheme.as_deref() == Some("UNSPSC")).map(|c| c.id.as_str());
                items.append_row(params![
                    m, o, i.description, i.classification.as_ref().map(|c| c.id.as_str()), unspsc, i.quantity,
                    i.unit.as_ref().and_then(|u| u.name.as_deref()), v.and_then(|v| v.amount),
                    v.and_then(|v| v.currency.as_deref()), i.status_details
                ])?;
            }
            for x in t.tenderers.iter().filter(|x| ocds::identificado(&x.id)) {
                postores.append_row(params![m, o, x.id, x.name])?;
            }
            for a in &p.awards {
                let v = a.value.as_ref();
                for s in &a.suppliers {
                    adj.append_row(params![m, o, a.id, s.id, s.name, v.and_then(|v| v.amount),
                        v.and_then(|v| v.currency.as_deref()), dia(&a.date)])?;
                }
            }
            for c in &p.contracts {
                let v = c.value.as_ref();
                let fin = c.implementation.as_ref().and_then(|i| i.final_value.as_ref()).and_then(|v| v.amount);
                let (ini, ter) = c.period.as_ref().map_or((None, None), |x| (dia(&x.start_date), dia(&x.end_date)));
                contratos.append_row(params![m, o, c.id, c.award_id, c.title, v.and_then(|v| v.amount),
                    v.and_then(|v| v.currency.as_deref()), fin, dia(&c.date_signed), ini, ter])?;
            }
            let de_contrato = p.contracts.iter().flat_map(|c| c.documents.iter().map(move |d| (Some(&c.id), d)));
            for (c, d) in t.documents.iter().map(|d| (None, d)).chain(de_contrato) {
                docs.append_row(params![m, o, c, d.document_type, d.title, d.url, d.format, dia(&d.date_published)])?;
            }
            Ok(())
        };

        let dañado = |e: String| Falla::new(Codigo::Api, format!("{mes}: archivo del OECE ilegible: {e}"),
            "Repite con --refresh para descargarlo de nuevo.");
        let mut zip = zip::ZipArchive::new(File::open(archivo).map_err(Falla::interna)?)
            .map_err(|e| dañado(e.to_string()))?;
        let entrada = zip.by_index(0).map_err(|e| dañado(e.to_string()))?;
        let mut lector = LectorHash::new(BufReader::with_capacity(1 << 20, entrada));
        let n = ocds::leer(BufReader::with_capacity(1 << 18, &mut lector), |p| guardar(p).map_err(|e| e.to_string()))
            .map_err(|e| dañado(e.to_string()))?;
        let real = lector.terminar().map_err(|e| dañado(e.to_string()))?;
        if real != huella {
            return Err(dañado(format!("su SHA-256 no coincide con el publicado ({real})")));
        }
        for a in [&mut procesos, &mut items, &mut postores, &mut adj, &mut contratos, &mut docs] {
            a.flush().map_err(sql)?;
        }
        self.anotar_fuente(&format!("oece-{mes}"), &Oece::url(mes), huella, n)?;
        Ok(n)
    }

    /// Una fuente es vigente si se bajó hace menos de una semana, o si su mes ya estaba cerrado:
    /// las órdenes de un mes siguen cambiando unas semanas después de que termina.
    pub fn fuente_vigente(&self, nombre: &str, mes: Option<Mes>) -> Resultado<bool> {
        let cierre = mes.map_or("9999-12-01".to_owned(), |m| format!("{m}-01"));
        self.con.query_row("SELECT count(*) > 0 FROM archivo_fuente WHERE nombre = ? AND
            (obtenido > now()::TIMESTAMP - INTERVAL 7 DAY OR obtenido >= ?::DATE + INTERVAL 1 MONTH + INTERVAL 45 DAY)",
            [nombre, &cierre], |r| r.get(0)).map_err(sql)
    }

    pub(crate) fn anotar_fuente(&self, nombre: &str, url: &str, huella: &str, filas: u64) -> Resultado<()> {
        self.con.execute("DELETE FROM archivo_fuente WHERE nombre = ?", [nombre]).map_err(sql)?;
        self.con.execute("INSERT INTO archivo_fuente VALUES (?, ?, ?, now()::TIMESTAMP, ?)",
            params![nombre, url, huella, i64::try_from(filas).unwrap_or(i64::MAX)]).map_err(sql)?;
        Ok(())
    }

    /// Ejecuta `f` como una sola operación: o queda todo, o no cambia nada.
    pub(crate) fn atomico<T>(&self, f: impl FnOnce() -> Resultado<T>) -> Resultado<T> {
        self.con.execute_batch("BEGIN").map_err(sql)?;
        match f() {
            Ok(v) => self.con.execute_batch("COMMIT").map_err(sql).map(|()| v),
            Err(e) => {
                let _ = self.con.execute_batch("ROLLBACK");
                Err(e)
            }
        }
    }

    /// SQL de mantenimiento o de preparación de pruebas. Nunca recibe texto del agente.
    pub fn ejecutar(&self, lote: &str) -> Resultado<()> {
        self.con.execute_batch(lote).map_err(sql)
    }

    pub fn complementos(&self, c: &Conosce, meses: &[Mes], avisar: &dyn Fn(&str)) -> Vec<(String, Resultado<Option<u64>>)> {
        c.cargar(self, meses, avisar)
    }
}

impl Almacen for AlmacenDuck {
    fn huella_cargada(&self, mes: Mes) -> Resultado<Option<String>> {
        let f = self.filas("SELECT sha256 FROM archivo_fuente WHERE nombre = ?", &[&format!("oece-{mes}")])?;
        Ok(f.first().and_then(|f| f["sha256"].as_str()).map(str::to_owned))
    }

    fn cargar_mes(&mut self, mes: Mes, archivo: &Path, huella: &str) -> Resultado<u64> {
        self.atomico(|| self.cargar(mes, archivo, huella))
    }

    fn evaluar(&mut self, r: &Regla) -> Resultado<u64> {
        let consulta = r.consulta()?;
        self.atomico(|| {
            self.con.execute("DELETE FROM alerta WHERE regla = ?", [&r.id]).map_err(sql)?;
            let n = self.con.execute(
                &format!("INSERT INTO alerta
                    -- El detalle distingue dos alertas del mismo par y fecha (DT-012); con los mismos datos, el mismo id.
                    SELECT left(md5(concat_ws('|', '{id}', ocid, entidad_id, sujeto_id, fecha, detalle)), 12), '{id}', {v}, {p},
                           ocid, entidad_id, entidad, sujeto_id, sujeto, valor, referencia, detalle, monto, fecha,
                           now()::TIMESTAMP
                    FROM ({consulta})", id = r.id.replace('\'', ""), v = r.version, p = r.peso), [])
                .map_err(|e| Falla::interna(format!("regla {}: {e}", r.id)))?;
            Ok(n as u64)
        })
    }

    fn filas(&self, consulta: &str, parametros: &[&str]) -> Resultado<Vec<Fila>> {
        let consulta = consulta.trim().trim_end_matches(';');
        let falla = |e: duckdb::Error| Falla::new(Codigo::Usage, format!("consulta no válida: {e}"),
            "Mira las tablas y columnas con: corrup estado");
        let mut st = self.con.prepare(&format!("SELECT to_json(t)::VARCHAR FROM (\n{consulta}\n) t")).map_err(falla)?;
        let filas = st.query_map(params_from_iter(parametros), |r| r.get::<_, String>(0)).map_err(falla)?;
        filas.map(|f| serde_json::from_str(&f.map_err(falla)?).map_err(Falla::interna)).collect()
    }
}
