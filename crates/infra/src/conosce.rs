//! Datos abiertos complementarios del OECE (CONOSCE): sanciones, socios y órdenes de compra.
use crate::{AlmacenDuck, Cliente, LectorHash, Rutas};
use calamine::{open_workbook_auto, Data, Reader};
use corrup_aplicacion::{Codigo, Falla, Resultado};
use corrup_dominio::Mes;
use duckdb::params;
use std::{fs, io::{Read, Write}, path::{Path, PathBuf}};

// Ruta publicada por el portal de datos abiertos del OECE. Si cambia, se corrige con CORRUP_CONOSCE.
const BASE: &str = "https://conosce.osce.gob.pe/buscador/assets/67ae6c4a/reportes";
const MESES: [&str; 12] = ["ENERO", "FEBRERO", "MARZO", "ABRIL", "MAYO", "JUNIO", "JULIO", "AGOSTO",
    "SEPTIEMBRE", "OCTUBRE", "NOVIEMBRE", "DICIEMBRE"];

pub struct Conosce<'a> {
    pub http: &'a Cliente,
    pub rutas: &'a Rutas,
    pub refrescar: bool,
    /// La lista de socios pesa unos 230 MB; se puede omitir.
    pub socios: bool,
}

impl Conosce<'_> {
    pub(crate) fn cargar(&self, a: &AlmacenDuck, meses: &[Mes], avisar: &dyn Fn(&str)) -> Vec<(String, Resultado<Option<u64>>)> {
        let mut r = vec![];
        let mut paso = |nombre: String, f: &dyn Fn() -> Resultado<Option<u64>>| {
            avisar(&format!("{nombre}: cargando"));
            r.push((nombre, f()));
        };
        paso("sanciones".into(), &|| self.sanciones(a));
        if self.socios {
            paso("socios".into(), &|| self.lista_socios(a));
        }
        for m in meses {
            paso(format!("ordenes-{m}"), &|| self.ordenes(a, *m));
        }
        r
    }

    fn bajar(&self, ruta: &str) -> Resultado<(String, PathBuf)> {
        let base = std::env::var("CORRUP_CONOSCE").unwrap_or_else(|_| BASE.into());
        let url = format!("{}/{ruta}", base.trim_end_matches('/'));
        let destino = self.rutas.fuentes().join(ruta.rsplit('/').next().unwrap_or(ruta));
        self.http.descargar(&url, &destino)?;
        Ok((url, destino))
    }

    fn csv(&self, a: &AlmacenDuck, nombre: &str, ruta: &str, columnas: &str, filtro: &str) -> Resultado<Option<u64>> {
        if !self.refrescar && a.fuente_vigente(nombre, None)? { return Ok(None); }
        let (url, archivo) = self.bajar(ruta)?;
        let utf8 = archivo.with_extension("utf8.tmp");
        let huella = a_utf8(&archivo, &utf8)?;
        let r = a.atomico(|| {
            let e = |e: duckdb::Error| Falla::new(Codigo::Api, format!("{nombre}: no pude leer el CSV: {e}"),
                "El OECE pudo cambiar las columnas; revisa el diccionario de datos.");
            a.con.execute(&format!("DELETE FROM {nombre}"), []).map_err(e)?;
            let n = a.con.execute(&format!(
                "INSERT INTO {nombre} SELECT {columnas} FROM read_csv('{}', delim='|', header=true,
                 all_varchar=true, quote='', escape='', strict_mode=false, null_padding=true) WHERE {filtro}",
                utf8.display().to_string().replace('\'', "''")), []).map_err(e)?;
            if n == 0 {
                return Err(Falla::new(Codigo::Api, format!("{nombre}: el archivo llegó vacío"), "Repite más tarde con --refresh."));
            }
            a.anotar_fuente(nombre, &url, &huella, n as u64)?;
            Ok(n as u64)
        });
        let _ = fs::remove_file(&utf8);
        self.liberar(&archivo, r)
    }

    fn sanciones(&self, a: &AlmacenDuck) -> Resultado<Option<u64>> {
        self.csv(a, "sancion", "sancionados/sancionados.csv",
            "trim(RUC), trim(NOMBRE_RAZONODENOMINACIONSOCIAL), try_strptime(FECHA_INICIO, '%Y%m%d')::DATE,
             try_strptime(FECHA_FIN, '%Y%m%d')::DATE, NUMERO_RESOLUCION, DE_MOTIVO_INFRACCION",
            "length(trim(RUC)) = 11")
    }

    fn lista_socios(&self, a: &AlmacenDuck) -> Resultado<Option<u64>> {
        self.csv(a, "socio", "conformacion/conformacion_juridica.csv",
            "trim(RUC), left(md5('corrup|' || TIPO_DOCUMENTO || '|' || trim(NUMERO_DOCUMENTO, E' \\t')), 16),
             trim(NOMBRE_RAZONODENOMINACIONSOCIAL), TIPO_CONF_JURIDICA, try_strptime(FECHA_INICIO_VIGENCIA, '%Y%m%d')::DATE",
            "length(trim(RUC)) = 11 AND length(trim(NUMERO_DOCUMENTO, E' \\t')) >= 6")
    }

    fn ordenes(&self, a: &AlmacenDuck, mes: Mes) -> Resultado<Option<u64>> {
        if !self.refrescar && a.fuente_vigente(&format!("ordenes-{mes}"), Some(mes))? { return Ok(None); }
        let (url, archivo) = self.bajar(&format!("ordenes/{}/ORDENESCOMPRA{}{}_0.xlsx",
            mes.anio, MESES[usize::from(mes.mes) - 1], mes.anio))?;
        let huella = huella(&archivo)?;
        let malo = |m: String| Falla::new(Codigo::Api, format!("órdenes {mes}: {m}"), "El OECE pudo cambiar el archivo; repite con --refresh.");
        let mut libro = open_workbook_auto(&archivo).map_err(|e| malo(e.to_string()))?;
        let hoja = libro.worksheet_range_at(0).ok_or_else(|| malo("sin hojas".into()))?.map_err(|e| malo(e.to_string()))?;
        let mut filas = hoja.rows();
        let cabecera: Vec<String> = filas.next().unwrap_or_default().iter().map(|c| c.to_string().trim().to_owned()).collect();
        // Se busca por nombre: un cambio de orden no corrompe los datos.
        let mut col = [0usize; 13];
        for (i, n) in ["RUC_ENTIDAD", "ENTIDAD", "DEPARTAMENTO_ENTIDAD", "ORDEN", "DESCRIPCION_ORDEN", "OBJETOCONTRACTUAL",
            "ESTADOCONTRATACION", "TIPODECONTRATACION", "MONTO_TOTAL_ORDEN_ORIGINAL", "MONEDA", "RUC_CONTRATISTA",
            "NOMBRE_RAZON_CONTRATISTA", "FECHA_DE_EMISION"].iter().enumerate() {
            col[i] = cabecera.iter().position(|c| c == n).ok_or_else(|| malo(format!("falta la columna {n}")))?;
        }
        let r = a.atomico(|| {
            let e = |e: duckdb::Error| malo(e.to_string());
            a.con.execute("DELETE FROM orden WHERE mes = ?", [mes.to_string()]).map_err(e)?;
            let mut ap = a.con.appender("orden").map_err(e)?;
            let mut n = 0u64;
            for f in filas {
                let t = |i: usize| f.get(col[i]).and_then(texto);
                let monto = f.get(col[8]).and_then(numero);
                ap.append_row(params![mes.to_string(), t(0), t(1), t(2), t(3), t(4), t(5), t(6), t(7), monto, t(9), t(10), t(11),
                    t(12).and_then(|x| x.get(..10).map(str::to_owned))]).map_err(e)?;
                n += 1;
            }
            ap.flush().map_err(e)?;
            drop(ap);
            a.anotar_fuente(&format!("ordenes-{mes}"), &url, &huella, n)?;
            Ok(n)
        });
        drop(libro);
        self.liberar(&archivo, r)
    }

    /// Tras cargar bien, la base conserva URL, fecha y huella; el archivo solo ocuparía disco.
    fn liberar(&self, archivo: &Path, r: Resultado<u64>) -> Resultado<Option<u64>> {
        if r.is_ok() { let _ = fs::remove_file(archivo); }
        r.map(Some)
    }
}

fn texto(c: &Data) -> Option<String> {
    let t = match c {
        Data::DateTime(d) => {
            let (a, m, d, ..) = d.to_ymd_hms_milli();
            format!("{a:04}-{m:02}-{d:02}")
        }
        otro => otro.to_string(),
    };
    let t = t.trim();
    (!t.is_empty()).then(|| t.to_owned())
}

fn numero(c: &Data) -> Option<f64> {
    match c {
        Data::Float(f) => Some(*f),
        Data::Int(i) => Some(*i as f64),
        otro => otro.to_string().replace(',', "").trim().parse().ok(),
    }
}

/// Windows-1252 difiere de latin-1 solo en 0x80..=0x9F (comillas, rayas, €).
const CP1252: [char; 32] = ['€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}',
    '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ'];

/// Convierte en flujo de Windows-1252 a UTF-8 y devuelve la huella del original.
fn a_utf8(origen: &Path, destino: &Path) -> Resultado<String> {
    let mut e = LectorHash::new(fs::File::open(origen).map_err(Falla::interna)?);
    let mut s = std::io::BufWriter::new(fs::File::create(destino).map_err(Falla::interna)?);
    let (mut buf, mut texto) = (vec![0u8; 1 << 18], String::new());
    loop {
        let n = e.read(&mut buf).map_err(Falla::interna)?;
        if n == 0 { break; }
        texto.clear();
        texto.extend(buf[..n].iter().map(|&b| if (0x80..0xA0).contains(&b) { CP1252[usize::from(b - 0x80)] } else { char::from(b) }));
        s.write_all(texto.as_bytes()).map_err(Falla::interna)?;
    }
    s.flush().map_err(Falla::interna)?;
    e.terminar().map_err(Falla::interna)
}

fn huella(p: &Path) -> Resultado<String> {
    LectorHash::new(fs::File::open(p).map_err(Falla::interna)?).terminar().map_err(Falla::interna)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn convierte_enies_y_comillas_de_windows() {
        let d = tempfile::tempdir().unwrap();
        let (a, b) = (d.path().join("a"), d.path().join("b"));
        fs::write(&a, b"\xd1A\xd1A \x93X\x94 \x96").unwrap();
        assert_eq!(a_utf8(&a, &b).unwrap(), huella(&a).unwrap());
        assert_eq!(fs::read_to_string(&b).unwrap(), "ÑAÑA “X” –");
    }
}
