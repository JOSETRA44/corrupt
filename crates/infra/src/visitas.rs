//! SPEC-0030: el registro de visitas, leído de un archivo que bajó la persona con su navegador.
//!
//! El registro pide un captcha por consulta y `corrup` no lo elude (Constitución IV, DEC-0004). No se conoce un
//! ejemplo del archivo: las columnas se reconocen por su nombre, con sinónimos, y si falta lo esencial no se carga
//! nada. Los números de documento se descartan al leer.
use crate::{conosce, AlmacenDuck};
use calamine::{open_workbook_auto, Reader};
use corrup_aplicacion::{Codigo, Falla, Resultado};
use serde::Serialize;
use std::{collections::BTreeMap, fs, path::Path};

/// Campo de la tabla `visita`, los nombres de columna que lo delatan (ya normalizados) y si es obligatorio.
const CAMPOS: [(&str, &[&str], bool); 8] = [
    ("fecha", &["FECHA", "FECHA DE VISITA", "FECHA VISITA", "FECHA DE INGRESO", "FECHA INGRESO", "DIA"], true),
    ("visitante", &["VISITANTE", "NOMBRE DEL VISITANTE", "NOMBRE VISITANTE", "NOMBRES Y APELLIDOS", "APELLIDOS Y NOMBRES",
        "NOMBRES Y APELLIDOS DEL VISITANTE"], true),
    ("funcionario", &["FUNCIONARIO", "FUNCIONARIO VISITADO", "EMPLEADO PUBLICO", "EMPLEADO PUBLICO VISITADO", "SERVIDOR PUBLICO",
        "PERSONA VISITADA", "A QUIEN VISITA"], true),
    ("institucion", &["ENTIDAD DEL VISITANTE", "INSTITUCION", "INSTITUCION DEL VISITANTE", "INSTITUCION VISITANTE", "ENTIDAD VISITANTE",
        "EMPRESA", "ENTIDAD O INSTITUCION", "RAZON SOCIAL"], false),
    ("cargo", &["CARGO", "OFICINA", "UNIDAD", "AREA", "OFICINA CARGO", "OFICINA O CARGO", "CARGO DEL FUNCIONARIO", "LUGAR"], false),
    ("motivo", &["MOTIVO", "MOTIVO DE LA VISITA", "ASUNTO"], false),
    ("hora", &["HORA", "HORA DE INGRESO", "HORA INGRESO"], false),
    ("entidad", &["ENTIDAD VISITADA", "ENTIDAD PUBLICA"], false),
];

/// Lo que dejó una carga: cuántas filas, qué columna dio cada campo y cuáles se dejaron fuera.
#[derive(Debug, Serialize)]
pub struct CargaVisitas {
    pub archivo: String,
    pub filas: u64,
    pub descartadas: u64,
    pub columnas: BTreeMap<String, String>,
    pub ignoradas: Vec<String>,
    /// Columnas con números de documento: se leen, pero no se guardan.
    pub documentos_descartados: Vec<String>,
}

/// `Nº  Documento de Identidad` → `N DOCUMENTO DE IDENTIDAD`: mayúsculas, sin tildes ni signos.
fn normalizar(s: &str) -> String {
    let plano: String = s.to_uppercase().chars().map(|c| match c {
        'Á' | 'À' | 'Ä' | 'Â' => 'A', 'É' | 'È' | 'Ë' | 'Ê' => 'E', 'Í' | 'Ì' | 'Ï' | 'Î' => 'I', 'Ó' | 'Ò' | 'Ö' | 'Ô' => 'O',
        'Ú' | 'Ù' | 'Ü' | 'Û' => 'U', 'Ñ' => 'N', c if c.is_ascii_alphanumeric() => c, _ => ' ',
    }).collect();
    plano.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn es_documento(cabecera: &str) -> bool {
    let n = normalizar(cabecera);
    n.split(' ').any(|p| matches!(p, "DNI" | "DOCUMENTO" | "DOC" | "PASAPORTE" | "CE"))
}

/// Un día `aaaa-mm-dd`, de `dd/mm/aaaa`, `aaaa-mm-dd…` o un número de serie de Excel (días desde 1899-12-30).
fn fecha(x: &str) -> Option<String> {
    let x = x.trim();
    if let Ok(n) = x.parse::<f64>() {
        return (20_000.0..80_000.0).contains(&n).then(|| desde_serie(n.floor() as i64));
    }
    conosce::dia(x)
}

/// Días desde 1899-12-30 a fecha civil (algoritmo de Howard Hinnant).
fn desde_serie(serie: i64) -> String {
    let z = serie - 25_569 + 719_468; // 25 569 = días de 1899-12-30 a 1970-01-01.
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let a = yoe + era * 400 + i64::from(m <= 2);
    format!("{a:04}-{m:02}-{d:02}")
}

/// La fila de cabecera (entre las 20 primeras) y, por campo, la columna que lo da.
fn cabecera(filas: &[Vec<String>]) -> Result<(usize, BTreeMap<&'static str, usize>), String> {
    let mut mejor: (usize, Vec<&str>) = (0, vec![]);
    for (i, f) in filas.iter().take(20).enumerate() {
        let mut col = BTreeMap::new();
        for (j, c) in f.iter().enumerate() {
            let n = normalizar(c);
            if let Some((campo, ..)) = CAMPOS.iter().find(|(campo, nombres, _)| !col.contains_key(campo) && nombres.contains(&n.as_str())) {
                col.insert(*campo, j);
            }
        }
        let faltan: Vec<&str> = CAMPOS.iter().filter(|(c, _, obligatorio)| *obligatorio && !col.contains_key(c)).map(|(c, ..)| *c).collect();
        if faltan.is_empty() {
            return Ok((i, col));
        }
        if col.len() > mejor.0 || mejor.1.is_empty() {
            mejor = (col.len(), faltan);
        }
    }
    Err(format!("no encontré las columnas {} en las primeras 20 filas", mejor.1.join(", ")))
}

impl AlmacenDuck {
    /// Filas del archivo como texto: xlsx, xls u ods por calamine; cualquier otro, como CSV por DuckDB.
    fn filas_de(&self, ruta: &Path) -> Result<Vec<Vec<String>>, String> {
        let ext = ruta.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        if matches!(ext.as_str(), "xlsx" | "xlsm" | "xls" | "ods") {
            let mut libro = open_workbook_auto(ruta).map_err(|e| e.to_string())?;
            let hoja = libro.worksheet_range_at(0).ok_or("el libro no tiene hojas")?.map_err(|e| e.to_string())?;
            return Ok(hoja.rows().map(|f| f.iter().map(|c| conosce::texto(c).unwrap_or_default()).collect()).collect());
        }
        // Un CSV que no es UTF-8 suele venir en Windows-1252, como los de CONOSCE.
        let bytes = fs::read(ruta).map_err(|e| e.to_string())?;
        let temporal = std::env::temp_dir().join(format!("corrup-visitas-{}.csv", std::process::id()));
        let leer = if std::str::from_utf8(&bytes).is_ok() { ruta.to_path_buf() } else {
            conosce::a_utf8(ruta, &temporal).map_err(|e| e.message)?;
            temporal.clone()
        };
        let r = self.csv_como_texto(&leer).map_err(|e| e.to_string());
        if leer == temporal { let _ = fs::remove_file(&temporal); }
        r
    }

    /// Cada fila de un CSV, con sus celdas en orden y las vacías como texto vacío. DuckDB adivina el separador.
    fn csv_como_texto(&self, ruta: &Path) -> Result<Vec<Vec<String>>, duckdb::Error> {
        let q = format!("SELECT array_to_string(list_transform(list_value(*COLUMNS(*)), lambda x: coalesce(x, '')), chr(31)) \
            FROM read_csv('{}', all_varchar = true, header = false, null_padding = true)", ruta.display().to_string().replace('\'', "''"));
        let mut st = self.con.prepare(&q)?;
        let filas = st.query_map([], |r| r.get::<_, String>(0))?;
        filas.map(|f| f.map(|t| t.split('\u{1f}').map(str::to_owned).collect())).collect()
    }

    /// SPEC-0030: carga el registro de visitas de `ruta` en la tabla `visita`. Volver a cargar el mismo archivo lo
    /// reemplaza. Si algo no cuadra, la tabla queda como estaba.
    pub fn cargar_visitas(&self, ruta: &Path, entidad: Option<&str>) -> Resultado<CargaVisitas> {
        let malo = |m: String| Falla::new(Codigo::Usage, format!("{}: {m}", ruta.display()),
            "Baja el registro con tu navegador (xlsx o CSV) y revisa que traiga fecha, visitante y funcionario (docs/specs/SPEC-0030-registro-de-visitas.md).");
        let huella = conosce::huella(ruta)?;
        let nombre = format!("visitas-{}", &huella[..12]);
        let filas = self.filas_de(ruta).map_err(malo)?;
        let (inicio, col) = cabecera(&filas).map_err(malo)?;
        let titulos = &filas[inicio];
        let usadas: Vec<usize> = col.values().copied().collect();
        let documentos: Vec<String> = titulos.iter().filter(|t| es_documento(t)).cloned().collect();
        let ignoradas = titulos.iter().enumerate()
            .filter(|(j, t)| !usadas.contains(j) && !t.trim().is_empty() && !es_documento(t)).map(|(_, t)| t.clone()).collect();
        let valor = |f: &Vec<String>, campo: &str| col.get(campo).and_then(|&j| f.get(j)).map(|t| t.trim().to_owned()).filter(|t| !t.is_empty());
        let mut buenas = Vec::new();
        let mut descartadas = 0u64;
        for (i, f) in filas.iter().enumerate().skip(inicio + 1) {
            if f.iter().all(|c| c.trim().is_empty()) { continue; }
            let (Some(dia), Some(visitante)) = (valor(f, "fecha").as_deref().and_then(fecha), valor(f, "visitante")) else {
                descartadas += 1;
                continue;
            };
            buenas.push((i + 1, dia, visitante, valor(f, "hora"), valor(f, "institucion"), valor(f, "funcionario"), valor(f, "cargo"),
                valor(f, "entidad").or_else(|| entidad.map(str::to_owned)), valor(f, "motivo")));
        }
        let n = buenas.len() as u64;
        if n == 0 { return Err(malo("no trae ninguna visita con fecha y visitante".into())); }
        if descartadas * 5 > n + descartadas {
            return Err(malo(format!("{descartadas} de {} filas no tienen una fecha válida o un visitante: no parece un registro de visitas", n + descartadas)));
        }
        self.atomico(|| {
            let e = |e: duckdb::Error| Falla::interna(format!("{nombre}: {e}"));
            self.con.execute("DELETE FROM visita WHERE archivo = ?", [&nombre]).map_err(e)?;
            let mut ap = self.con.appender("visita").map_err(e)?;
            for (fila, dia, visitante, hora, institucion, funcionario, cargo, ent, motivo) in &buenas {
                ap.append_row(duckdb::params![nombre, i64::try_from(*fila).unwrap_or(i64::MAX), dia, hora, visitante, institucion,
                    funcionario, cargo, ent, motivo]).map_err(e)?;
            }
            ap.flush().map_err(e)?;
            drop(ap);
            let origen = ruta.file_name().map_or_else(|| "archivo".into(), |f| f.to_string_lossy().into_owned());
            self.anotar_fuente(&nombre, &format!("archivo:{origen}"), &huella, n)
        })?;
        let columnas = col.iter().map(|(c, &j)| ((*c).to_owned(), titulos[j].trim().to_owned())).collect();
        Ok(CargaVisitas { archivo: nombre, filas: n, descartadas, columnas, ignoradas, documentos_descartados: documentos })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn datos(nombre: &str) -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/datos/visitas").join(nombre)
    }

    fn todo(a: &AlmacenDuck) -> String {
        let mut st = a.con.prepare("SELECT to_json(v)::VARCHAR FROM visita v ORDER BY archivo, fila").unwrap();
        st.query_map([], |r| r.get::<_, String>(0)).unwrap().map(Result::unwrap).collect::<Vec<_>>().join("\n")
    }

    #[test]
    fn reconoce_fechas_y_cabeceras() {
        assert_eq!(normalizar("  Nº de Documento "), "N DE DOCUMENTO");
        assert_eq!(normalizar("Empleado Público"), "EMPLEADO PUBLICO");
        assert_eq!(fecha("45721"), Some("2025-03-05".into()));
        assert_eq!(fecha("05/03/2025"), Some("2025-03-05".into()));
        assert_eq!(fecha("2025-03-05 09:30"), Some("2025-03-05".into()));
        assert_eq!(fecha("ayer"), None);
        assert_eq!(fecha("12"), None, "un número pequeño no es una fecha de Excel");
        assert_eq!(desde_serie(25_569), "1970-01-01");
        assert!(es_documento("DNI") && es_documento("N° Documento") && !es_documento("Motivo"));
    }

    /// SPEC-0030, CA-1 y CA-2: un CSV en Windows-1252, separado por punto y coma, con DNI.
    #[test]
    fn carga_visitas_de_un_csv_sin_guardar_el_documento() {
        let a = AlmacenDuck::en_memoria().unwrap();
        let r = a.cargar_visitas(&datos("visitas.csv"), Some("Ministerio de Prueba")).unwrap();
        assert_eq!((r.filas, r.descartadas), (3, 0), "{r:?}");
        assert_eq!(r.documentos_descartados, ["DNI"]);
        assert_eq!(r.columnas["funcionario"], "Funcionario visitado");
        let t = todo(&a);
        assert!(t.contains("\"fecha\":\"2025-03-05\"") && t.contains("VISITANTE UNO NUÑEZ") && t.contains("Ministerio de Prueba"), "{t}");
        for dni in ["40000001", "40000002", "40000003"] {
            assert!(!t.contains(dni), "el documento {dni} no debe guardarse: {t}");
        }
    }

    /// SPEC-0030, CA-1 y CA-4: un xlsx con título encima, fechas de Excel y sinónimos; cargarlo dos veces no duplica.
    #[test]
    fn carga_visitas_de_un_xlsx_con_titulo_y_no_duplica() {
        let a = AlmacenDuck::en_memoria().unwrap();
        let r = a.cargar_visitas(&datos("visitas.xlsx"), None).unwrap();
        assert_eq!((r.filas, r.descartadas), (4, 1), "una fila sin visitante se descarta: {r:?}");
        assert_eq!(r.columnas["visitante"], "Nombres y Apellidos");
        assert_eq!(r.documentos_descartados, ["N° Documento"]);
        assert!(r.ignoradas.contains(&"Observación".to_owned()), "{r:?}");
        let t = todo(&a);
        assert!(t.contains("\"fecha\":\"2025-03-06\"") && t.contains("EMPRESA INVENTADA SAC") && !t.contains("50000001"), "{t}");
        a.cargar_visitas(&datos("visitas.xlsx"), None).unwrap();
        assert_eq!(todo(&a), t, "volver a cargar el mismo archivo lo reemplaza");
        a.cargar_visitas(&datos("visitas.csv"), None).unwrap();
        assert_eq!(todo(&a).lines().count(), 7, "otro archivo se suma");
    }

    /// SPEC-0030, CA-3: sin una columna obligatoria no se carga nada, y se dice cuál falta.
    #[test]
    fn sin_funcionario_no_carga_nada() {
        let dir = tempfile::tempdir().unwrap();
        let a = AlmacenDuck::en_memoria().unwrap();
        a.cargar_visitas(&datos("visitas.csv"), None).unwrap();
        let antes = todo(&a);
        let ruta = dir.path().join("sin.csv");
        fs::write(&ruta, "Fecha,Visitante,Motivo\n05/03/2025,VISITANTE CUATRO,Reunion\n").unwrap();
        let e = a.cargar_visitas(&ruta, None).unwrap_err();
        assert!(e.message.contains("funcionario"), "{e:?}");
        let ruta = dir.path().join("fechas.csv");
        fs::write(&ruta, "Fecha,Visitante,Funcionario\nayer,A,B\nhoy,C,D\n05/03/2025,E,F\n").unwrap();
        assert!(a.cargar_visitas(&ruta, None).unwrap_err().message.contains("no parece un registro de visitas"));
        assert_eq!(todo(&a), antes, "la tabla queda como estaba");
    }
}
