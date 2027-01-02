use crate::{ocds, Conosce, LectorHash, Oece, Rutas};
use corrup_aplicacion::{Almacen, Codigo, Falla, Fila, Resultado};
use corrup_dominio::{Mes, Regla};
use duckdb::{params, params_from_iter, AccessMode, Config, Connection};
use std::{fs::File, io::BufReader, path::Path};

/// Tablas que cada mes del OECE reemplaza completas (y cuya versión anterior guarda `version_oece`, DT-010).
const TABLAS_DEL_MES: [&str; 6] = ["proceso", "item", "postor", "adjudicacion", "contrato", "documento"];

const ESQUEMA: &str = include_str!("esquema.sql");

pub struct AlmacenDuck {
    pub(crate) con: Connection,
}

/// Topes de la conexión. El temporal evita que una consulta pesada llene el disco del usuario. La memoria es 2 GB
/// salvo que `CORRUP_MEMORIA` pida otra («600MB», «1GB»), y los hilos los que DuckDB elija salvo `CORRUP_HILOS`:
/// en un equipo con poca memoria, DuckDB pasa al disco temporal en vez de agotarla.
fn limites() -> Resultado<String> {
    let var = |n: &str| std::env::var(n).ok();
    limites_con(var("CORRUP_MEMORIA").as_deref(), var("CORRUP_HILOS").as_deref(), var("CORRUP_TEMPORAL").as_deref())
}

/// `CORRUP_TEMPORAL` sube el tope del disco temporal (1 GB): con poca memoria, DuckDB pasa más al disco, y con 500 MB
/// `analizar` llegó a llenar 1 GB al guardar (2027-01-01, datos de 2024-01 a 2026-11).
fn limites_con(memoria: Option<&str>, hilos: Option<&str>, temporal: Option<&str>) -> Resultado<String> {
    fn vacio(v: Option<&str>) -> Option<&str> {
        v.map(str::trim).filter(|v| !v.is_empty())
    }
    fn cantidad(variable: &str, valor: &str) -> Resultado<String> {
        let corte = valor.find(|c: char| !c.is_ascii_digit()).unwrap_or(valor.len());
        let (n, unidad) = valor.split_at(corte);
        if !matches!(n.parse::<u32>(), Ok(x) if x > 0) || !["MB", "GB"].contains(&unidad.to_ascii_uppercase().as_str()) {
            return Err(Falla::new(Codigo::Usage, format!("{variable} no es una cantidad: «{valor}»"),
                format!("Usa un entero con MB o GB, por ejemplo {variable}=600MB.")));
        }
        Ok(format!("{n}{}", unidad.to_ascii_uppercase()))
    }
    let temporal = vacio(temporal).map(|t| cantidad("CORRUP_TEMPORAL", t)).transpose()?.unwrap_or_else(|| "1GB".into());
    let memoria = vacio(memoria).map(|m| cantidad("CORRUP_MEMORIA", m)).transpose()?.unwrap_or_else(|| "2GB".into());
    let mut s = format!("SET max_temp_directory_size='{temporal}'; SET preserve_insertion_order=false; SET memory_limit='{memoria}';");
    if let Some(h) = vacio(hilos) {
        match h.parse::<u16>() {
            Ok(n) if n > 0 => s.push_str(&format!(" SET threads={n};")),
            _ => return Err(Falla::new(Codigo::Usage, format!("CORRUP_HILOS no es un número de hilos: «{h}»"),
                "Usa un entero positivo, por ejemplo CORRUP_HILOS=2.")),
        }
    }
    Ok(s)
}

/// Si la base es de una versión anterior: le falta una tabla o conserva el nombre antiguo de una columna.
fn es_antigua(con: &Connection) -> Resultado<bool> {
    for t in ESQUEMA.lines().filter_map(|l| l.strip_prefix("CREATE TABLE IF NOT EXISTS ")).filter_map(|l| l.split([' ', '(']).next()) {
        if con.query_row("SELECT count(*) = 0 FROM duckdb_tables() WHERE table_name = ?", [t], |r| r.get(0)).map_err(sql)? { return Ok(true); }
    }
    nombre_antiguo(con)
}

/// DT-002: las bases de antes llamaban `ofertas` a una columna que no las cuenta.
fn nombre_antiguo(con: &Connection) -> Resultado<bool> {
    con.query_row("SELECT count(*) > 0 FROM duckdb_columns() WHERE table_name = 'proceso' AND column_name = 'ofertas'", [], |r| r.get(0)).map_err(sql)
}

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
        con.execute_batch(&limites()?).map_err(sql)?;
        con.execute_batch(ESQUEMA).map_err(sql)?;
        if nombre_antiguo(&con)? {
            con.execute_batch("ALTER TABLE proceso RENAME COLUMN ofertas TO postores_oece").map_err(sql)?;
        }
        Ok(Self { con })
    }

    /// Solo lectura, sin acceso a archivos ni red: apta para SQL escrito por un agente.
    pub fn abrir_lectura(rutas: &Rutas) -> Resultado<Self> {
        let base = rutas.base_datos();
        if !base.exists() {
            return Err(Falla::new(Codigo::NotFound, "todavía no hay datos cargados",
                "Ejecuta: corrup sync --desde 2026-01  y luego: corrup analizar"));
        }
        let abrir = || Connection::open_with_flags(&base, Config::default().access_mode(AccessMode::ReadOnly).map_err(sql)?).map_err(sql);
        let mut con = abrir()?;
        // Una base de una versión anterior del programa puede no tener una tabla nueva, y de solo lectura no se crea:
        // se abre una vez para añadir las que falten, vacías, y se vuelve a la lectura.
        if es_antigua(&con)? {
            drop(con);
            drop(Self::abrir(rutas)?);
            con = abrir()?;
        }
        con.execute_batch(&limites()?).map_err(sql)?;
        con.execute_batch("SET enable_external_access=false; SET lock_configuration=true;").map_err(sql)?;
        Ok(Self { con })
    }

    fn cargar(&self, mes: Mes, archivo: &Path, huella: &str) -> Resultado<u64> {
        let m = mes.to_string();
        // DT-010: la versión que se va a reemplazar, para guardar después solo lo que cambió.
        let anterior = self.huella_cargada(mes)?;
        for tabla in TABLAS_DEL_MES {
            self.con.execute(&format!("CREATE OR REPLACE TEMP TABLE antes_{tabla} AS SELECT * FROM {tabla} WHERE mes = ?"), [&m])
                .map_err(sql)?;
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
        let habia: i64 = TABLAS_DEL_MES.iter().map(|t| self.con.query_row(&format!("SELECT count(*) FROM antes_{t}"), [], |r| r.get::<_, i64>(0)))
            .sum::<duckdb::Result<i64>>().map_err(sql)?;
        for tabla in TABLAS_DEL_MES {
            // La primera carga de un mes no tiene versión anterior: no se anota como «alta» todo lo cargado.
            if habia > 0 {
                for (cambio, de, menos) in [("baja", format!("antes_{tabla}"), tabla.to_owned()), ("alta", tabla.to_owned(), format!("antes_{tabla}"))] {
                    self.con.execute(&format!("INSERT INTO version_oece SELECT ?, '{tabla}', '{cambio}', to_json(f)::VARCHAR,
                        now()::TIMESTAMP, ?, ? FROM (SELECT * FROM {de} WHERE mes = ? EXCEPT ALL SELECT * FROM {menos} WHERE mes = ?) f"),
                        params![m, anterior, huella, m, m]).map_err(sql)?;
                }
            }
            self.con.execute(&format!("DROP TABLE antes_{tabla}"), []).map_err(sql)?;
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
            self.con.execute("DELETE FROM evaluacion WHERE regla = ?", [&r.id]).map_err(sql)?;
            self.con.execute("INSERT INTO evaluacion VALUES (?, ?, ?, now()::TIMESTAMP)", params![r.id, r.version, n as i64]).map_err(sql)?;
            Ok(n as u64)
        })
    }

    fn filas(&self, consulta: &str, parametros: &[&str]) -> Resultado<Vec<Fila>> {
        let consulta = consulta.trim().trim_end_matches(';');
        let falla = |e: duckdb::Error| Falla::new(Codigo::Usage, format!("consulta no válida: {e}"),
            "Mira las tablas y columnas con: corrup estado");
        // DT-016: el alias de la fila no puede llamarse como una columna de la consulta, o la columna lo tapa.
        // Se leen los nombres con LIMIT 0 y se elige uno libre (DuckDB no distingue mayúsculas).
        let columnas: Vec<String> = {
            let mut st = self.con.prepare(&format!("SELECT * FROM (\n{consulta}\n) LIMIT 0")).map_err(falla)?;
            let _ = st.query(params_from_iter(parametros)).map_err(falla)?; // solo para leer los nombres
            st.column_names().into_iter().map(|c| c.to_lowercase()).collect()
        };
        let alias = (0..).map(|i| if i == 0 { "fila".to_owned() } else { format!("fila_{i}") })
            .find(|a| !columnas.contains(a)).expect("siempre hay un nombre libre");
        let mut st = self.con.prepare(&format!("SELECT to_json(\"{alias}\")::VARCHAR FROM (\n{consulta}\n) \"{alias}\""))
            .map_err(falla)?;
        let filas = st.query_map(params_from_iter(parametros), |r| r.get::<_, String>(0)).map_err(falla)?;
        filas.map(|f| serde_json::from_str(&f.map_err(falla)?).map_err(Falla::interna)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn una_base_de_una_version_anterior_se_puede_leer() {
        let t = tempfile::tempdir().unwrap();
        let rutas = Rutas { base: t.path().to_owned() };
        AlmacenDuck::abrir(&rutas).unwrap().ejecutar("INSERT INTO sancion VALUES ('1','P',NULL,NULL,'R','M'); DROP TABLE evaluacion; DROP TABLE aviso_fuente; ALTER TABLE proceso RENAME COLUMN postores_oece TO ofertas;").unwrap();
        let a = AlmacenDuck::abrir_lectura(&rutas).unwrap();
        assert!(a.filas("SELECT * FROM evaluacion", &[]).unwrap().is_empty());
        assert!(a.filas("SELECT postores_oece FROM proceso", &[]).is_ok(), "DT-002: la columna se renombra al abrir");
        assert_eq!(a.filas("SELECT * FROM sancion", &[]).unwrap().len(), 1, "no se pierde nada");
        assert!(a.ejecutar("DROP TABLE sancion").is_err(), "sigue siendo de solo lectura");
    }

    /// `CORRUP_MEMORIA` y `CORRUP_HILOS` solo admiten cantidades: el valor va dentro de un `SET`.
    #[test]
    fn los_topes_de_memoria_e_hilos_se_leen_y_se_validan() {
        let s = limites_con(None, None, None).unwrap();
        assert!(s.contains("memory_limit='2GB'") && !s.contains("threads"), "{s}");
        let s = limites_con(Some(" 600mb "), Some("2"), Some("8gb")).unwrap();
        assert!(s.contains("memory_limit='600MB'") && s.contains("SET threads=2;") && s.contains("max_temp_directory_size='8GB'"), "{s}");
        assert!(limites_con(None, None, None).unwrap().contains("max_temp_directory_size='1GB'"));
        assert!(limites_con(None, None, Some("1GB'; SET x=1")).is_err() && limites_con(None, None, Some("0MB")).is_err());
        assert!(limites_con(Some(""), Some(""), Some("")).unwrap().contains("memory_limit='2GB'"));
        for malo in ["600", "MB", "0GB", "1TB", "1GB'; DROP TABLE orden; --", "-1GB", "1.5GB"] {
            assert!(limites_con(Some(malo), None, None).is_err(), "{malo}");
        }
        for malo in ["0", "-2", "dos", "2; SET x=1"] {
            assert!(limites_con(None, Some(malo), None).is_err(), "{malo}");
        }
        // Lo que sale es SQL válido para DuckDB.
        let a = AlmacenDuck::en_memoria().unwrap();
        a.con.execute_batch(&limites_con(Some("300MB"), Some("1"), None).unwrap()).unwrap();
        let (m, h): (String, i64) = a.con.query_row("SELECT current_setting('memory_limit'), current_setting('threads')", [], |f| Ok((f.get(0)?, f.get(1)?))).unwrap();
        assert!(m.contains("286") || m.contains("300"), "{m}");
        assert_eq!(h, 1);
    }

    /// DT-016: `filas` envuelve la consulta y le pone un alias a la fila; ninguna columna puede taparlo.
    #[test]
    fn filas_no_confunde_una_columna_con_la_fila() {
        let a = AlmacenDuck::en_memoria().unwrap();
        let casos: [(&str, &[&str], &str); 3] = [
            ("SELECT 'x' AS t", &[], r#"{"t":"x"}"#),
            ("SELECT ? AS t, 2 AS fila, 3 AS FILA_1", &["p"], r#"{"t":"p","fila":2,"FILA_1":3}"#),
            ("SELECT 1 AS a WHERE false", &[], ""),
        ];
        for (q, parametros, esperado) in casos {
            let f = a.filas(q, parametros).unwrap_or_else(|e| panic!("{q}: {}", e.message));
            let texto = f.iter().map(|x| serde_json::to_string(x).unwrap()).collect::<String>();
            assert_eq!(texto, esperado, "{q}");
        }
    }

    /// INV-20, segunda defensa: aunque una sentencia cruda llegara a la conexión de `abrir_lectura` (sin el
    /// `SELECT * FROM (…)` que la envuelve), la base es de solo lectura, los archivos y la red están cerrados y la
    /// configuración, bloqueada. Lo único que se admite (objetos temporales, CHECKPOINT, VACUUM) no toca el archivo.
    #[test]
    fn la_conexion_de_lectura_rechaza_escribir_leer_archivos_y_extensiones() {
        let dir = tempfile::tempdir().unwrap();
        let rutas = Rutas { base: dir.path().to_path_buf() };
        AlmacenDuck::abrir(&rutas).unwrap()
            .ejecutar("INSERT INTO proceso VALUES ('2026-01','o1','T','D','LP','goods','E1','Entidad',NULL,NULL,1,'2026-01-01',3,3);").unwrap();
        let secreto = dir.path().join("secreto.csv");
        std::fs::write(&secreto, "clave\nno-debe-verse\n").unwrap();
        let p = |x: &Path| x.display().to_string().replace('\'', "''");
        let (sec, fuera) = (p(&secreto), p(&dir.path().join("fuera")));
        let antes = std::fs::read(rutas.base_datos()).unwrap();
        let a = AlmacenDuck::abrir_lectura(&rutas).unwrap();
        let crudos = [
            "DROP TABLE proceso".to_owned(), "DELETE FROM proceso".into(), "INSERT INTO proceso SELECT * FROM proceso".into(),
            "UPDATE proceso SET titulo = 'x'".into(), "CREATE TABLE x AS SELECT 1".into(), "CREATE MACRO m() AS 1".into(),
            format!("COPY proceso TO '{fuera}.csv'"), format!("COPY proceso FROM '{sec}'"), format!("EXPORT DATABASE '{fuera}'"),
            format!("SELECT * FROM read_csv('{sec}')"), format!("SELECT * FROM read_text('{sec}')"),
            "CREATE PERSISTENT SECRET s (TYPE s3, KEY_ID 'a', SECRET 'b')".into(),
            format!("ATTACH '{fuera}.duckdb' AS otra"), "ATTACH ':memory:' AS m".into(),
            "INSTALL httpfs".into(), "LOAD httpfs".into(), format!("LOAD '{sec}'"),
            "SET enable_external_access = true".into(), "RESET enable_external_access".into(),
            "SET lock_configuration = false".into(), format!("SET temp_directory = '{fuera}'"),
        ];
        let prosperan: Vec<&String> = crudos.iter().filter(|q| a.con.execute_batch(q).is_ok()).collect();
        assert!(prosperan.is_empty(), "sentencias que la conexión de lectura dejó pasar: {prosperan:#?}");
        for q in ["CREATE TEMP TABLE x AS SELECT 1", "CREATE TEMP VIEW v AS SELECT 1", "CHECKPOINT", "VACUUM"] {
            a.con.execute_batch(q).unwrap();
        }
        assert_eq!(a.filas("SELECT count(*) AS n FROM proceso", &[]).unwrap()[0]["n"], 1, "una lectura funciona");
        drop(a);
        assert_eq!(std::fs::read(rutas.base_datos()).unwrap(), antes, "el archivo de la base no cambió");
        assert!(!std::fs::read_dir(dir.path()).unwrap().flatten().any(|e| e.file_name().to_string_lossy().starts_with("fuera")));
    }
}
