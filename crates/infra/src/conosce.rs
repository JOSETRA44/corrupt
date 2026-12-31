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

    fn csv(&self, a: &AlmacenDuck, lista: &Lista) -> Resultado<Option<u64>> {
        if !self.refrescar && a.fuente_vigente(lista.nombre, None)? { return Ok(None); }
        let (url, archivo) = self.bajar(lista.ruta)?;
        let r = cargar_csv(a, lista, &url, &archivo);
        self.liberar(&archivo, r)
    }

    fn sanciones(&self, a: &AlmacenDuck) -> Resultado<Option<u64>> {
        self.csv(a, &SANCIONES)
    }

    fn lista_socios(&self, a: &AlmacenDuck) -> Resultado<Option<u64>> {
        self.csv(a, &SOCIOS)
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

/// Una lista viva de CONOSCE: tabla, ruta en el portal, columnas que se guardan y filas válidas.
pub(crate) struct Lista {
    pub nombre: &'static str,
    /// Columnas de la tabla, para comparar fotos en `<nombre>_historia` (DT-009).
    pub campos: &'static [&'static str],
    pub ruta: &'static str,
    pub columnas: &'static str,
    pub filtro: &'static str,
}

pub(crate) const SANCIONES: Lista = Lista {
    nombre: "sancion",
    campos: &["ruc", "proveedor", "inicio", "fin", "resolucion", "motivo"],
    ruta: "sancionados/sancionados.csv",
    columnas: "trim(RUC), trim(NOMBRE_RAZONODENOMINACIONSOCIAL), try_strptime(FECHA_INICIO, '%Y%m%d')::DATE,
             try_strptime(FECHA_FIN, '%Y%m%d')::DATE, NUMERO_RESOLUCION, DE_MOTIVO_INFRACCION",
    filtro: "length(trim(RUC)) = 11",
};

pub(crate) const SOCIOS: Lista = Lista {
    nombre: "socio",
    campos: &["ruc", "persona_id", "nombre", "rol", "desde"],
    ruta: "conformacion/conformacion_juridica.csv",
    columnas: "trim(RUC), left(md5('corrup|' || TIPO_DOCUMENTO || '|' || trim(NUMERO_DOCUMENTO, E' \\t')), 16),
             trim(NOMBRE_RAZONODENOMINACIONSOCIAL), TIPO_CONF_JURIDICA, try_strptime(FECHA_INICIO_VIGENCIA, '%Y%m%d')::DATE",
    filtro: "length(trim(RUC)) = 11 AND length(trim(NUMERO_DOCUMENTO, E' \\t')) >= 6",
};

/// Carga un CSV ya descargado de una lista viva, en una sola operación: o queda todo, o no cambia nada.
pub(crate) fn cargar_csv(a: &AlmacenDuck, lista: &Lista, url: &str, archivo: &Path) -> Resultado<u64> {
    let Lista { nombre, columnas, filtro, campos, .. } = *lista;
    let utf8 = archivo.with_extension("utf8.tmp");
    let huella = a_utf8(archivo, &utf8)?;
    let r = a.atomico(|| {
        let e = |e: duckdb::Error| Falla::new(Codigo::Api, format!("{nombre}: no pude leer el CSV: {e}"),
            "El OECE pudo cambiar las columnas; revisa el diccionario de datos.");
        // DT-009: una base de antes de la historia la empieza con su foto, fechada cuando se cargó.
        a.con.execute(&format!("INSERT INTO {nombre}_historia SELECT DISTINCT *,
            coalesce((SELECT max(obtenido) FROM archivo_fuente WHERE nombre = '{nombre}'), now()::TIMESTAMP), NULL::TIMESTAMP
            FROM {nombre} WHERE NOT EXISTS (SELECT 1 FROM {nombre}_historia)"), []).map_err(e)?;
        a.con.execute(&format!("DELETE FROM {nombre}"), []).map_err(e)?;
        let n = a.con.execute(&format!(
            "INSERT INTO {nombre} SELECT {columnas} FROM read_csv('{}', delim='|', header=true,
             all_varchar=true, quote='', escape='', strict_mode=false, null_padding=true) WHERE {filtro}",
            utf8.display().to_string().replace('\'', "''")), []).map_err(e)?;
        if n == 0 {
            return Err(Falla::new(Codigo::Api, format!("{nombre}: el archivo llegó vacío"), "Repite más tarde con --refresh."));
        }
        // Se cierra lo que ya no está y se abre lo nuevo; lo que sigue igual no ocupa nada más.
        let igual = campos.iter().map(|c| format!("h.{c} IS NOT DISTINCT FROM s.{c}")).collect::<Vec<_>>().join(" AND ");
        a.con.execute(&format!("UPDATE {nombre}_historia h SET visto_hasta = now()::TIMESTAMP
            WHERE visto_hasta IS NULL AND NOT EXISTS (SELECT 1 FROM {nombre} s WHERE {igual})"), []).map_err(e)?;
        a.con.execute(&format!("INSERT INTO {nombre}_historia SELECT DISTINCT s.*, now()::TIMESTAMP, NULL::TIMESTAMP
            FROM {nombre} s WHERE NOT EXISTS (SELECT 1 FROM {nombre}_historia h WHERE h.visto_hasta IS NULL AND {igual})"), [])
            .map_err(e)?;
        a.anotar_fuente(nombre, url, &huella, n as u64)?;
        Ok(n as u64)
    });
    let _ = fs::remove_file(&utf8);
    r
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

    use corrup_aplicacion::Almacen;

    const CABECERA_SANCIONES: &str = "FECHA_CORTE|RUC|NOMBRE_RAZONODENOMINACIONSOCIAL|FECHA_INICIO|FECHA_FIN|NUMERO_RESOLUCION|ID_MOTIVO_INFRACCION|DE_MOTIVO_INFRACCION";
    const CABECERA_SOCIOS: &str = "FECHA_CORTE|TIPO_DOCUMENTO|NUMERO_DOCUMENTO|NOMBRE_RAZONODENOMINACIONSOCIAL|RUC|TIPO_CONF_JURIDICA|FECHA_INICIO_VIGENCIA|ID_FORMA_SOCIETARIA|DE_FORMA_SOCIETARIA";

    /// Carga una foto inventada de la lista por la misma vía que `sync`, ya descargada.
    fn cargar(a: &AlmacenDuck, lista: &Lista, cabecera: &str, filas: &[&str]) {
        let d = tempfile::tempdir().unwrap();
        let archivo = d.path().join("lista.csv");
        fs::write(&archivo, format!("{cabecera}\r\n{}\r\n", filas.join("\r\n"))).unwrap();
        cargar_csv(a, lista, "https://ejemplo/lista.csv", &archivo).unwrap();
    }

    fn valores(a: &AlmacenDuck, consulta: &str) -> Vec<String> {
        a.filas(consulta, &[]).unwrap().iter().map(|f| f.values().map(ToString::to_string).collect::<Vec<_>>().join(" ")).collect()
    }

    /// DT-009: lo que una carga deja de publicar sigue consultable, con la fecha en que dejó de estar.
    #[test]
    fn una_carga_conserva_lo_que_la_anterior_publicaba() {
        let a = AlmacenDuck::en_memoria().unwrap();
        let s = |ruc: &str, r: &str| format!("20261226|{ruc}|P|20250101|20271231|{r}|1|M");
        cargar(&a, &SANCIONES, CABECERA_SANCIONES, &[&s("20000000001", "R-1"), &s("20000000002", "R-2")]);
        cargar(&a, &SANCIONES, CABECERA_SANCIONES, &[&s("20000000002", "R-2"), &s("20000000003", "R-3")]);
        assert_eq!(valores(&a, "SELECT resolucion FROM sancion ORDER BY 1"), ["\"R-2\"", "\"R-3\""], "las reglas ven la foto vigente");
        // Qué estaba publicado en la primera carga, y qué cambió en la segunda.
        let primera = "(SELECT min(visto_desde) FROM sancion_historia)";
        assert_eq!(valores(&a, &format!("SELECT resolucion FROM sancion_historia WHERE visto_desde <= {primera}
            AND (visto_hasta IS NULL OR visto_hasta > {primera}) ORDER BY 1")), ["\"R-1\"", "\"R-2\""]);
        assert_eq!(valores(&a, "SELECT resolucion FROM sancion_historia WHERE visto_hasta IS NOT NULL"), ["\"R-1\""], "la baja");
        assert_eq!(valores(&a, &format!("SELECT resolucion FROM sancion_historia WHERE visto_desde > {primera}")), ["\"R-3\""], "el alta");
        // Volver a cargar lo mismo no hace crecer la historia.
        cargar(&a, &SANCIONES, CABECERA_SANCIONES, &[&s("20000000002", "R-2"), &s("20000000003", "R-3")]);
        assert_eq!(valores(&a, "SELECT count(*) FROM sancion_historia"), ["3"]);
    }

    /// DT-009: un socio que sale de la lista sigue en la historia de la empresa, con su seudónimo y sus fechas.
    #[test]
    fn un_socio_que_sale_sigue_en_la_historia() {
        let a = AlmacenDuck::en_memoria().unwrap();
        let s = |doc: &str, desde: &str| format!("20261226|1|{doc}|N|20000000009|SOCIO|{desde}|1|SAC");
        cargar(&a, &SOCIOS, CABECERA_SOCIOS, &[&s("11111111", "20100101"), &s("22222222", "20250601")]);
        cargar(&a, &SOCIOS, CABECERA_SOCIOS, &[&s("22222222", "20250601")]);
        assert_eq!(valores(&a, "SELECT min(desde) FROM socio WHERE ruc = '20000000009'"), ["\"2025-06-01\""], "la foto vigente");
        assert_eq!(valores(&a, "SELECT min(desde) FROM socio_historia WHERE ruc = '20000000009'"), ["\"2010-01-01\""],
            "el registro más antiguo, aunque ya no figure");
        assert_eq!(valores(&a, "SELECT count(*) FROM socio_historia WHERE visto_hasta IS NOT NULL"), ["1"]);
    }

    /// Una base creada antes de DT-009 se sigue abriendo, y lo que ya tenía cargado entra en la historia con su fecha.
    #[test]
    fn una_base_anterior_se_abre_y_conserva_su_foto() {
        let d = tempfile::tempdir().unwrap();
        let rutas = Rutas { base: d.path().to_path_buf() };
        {
            let a = AlmacenDuck::abrir(&rutas).unwrap();
            a.ejecutar("DROP TABLE IF EXISTS sancion_historia; DROP TABLE IF EXISTS socio_historia;
                INSERT INTO sancion VALUES ('20000000001','P','2025-01-01','2027-12-31','R-1','M');
                INSERT INTO archivo_fuente VALUES ('sancion','u','h',TIMESTAMP '2026-12-20 10:00:00',1);").unwrap();
        }
        let a = AlmacenDuck::abrir(&rutas).unwrap();
        let s = |ruc: &str, r: &str| format!("20261226|{ruc}|P|20250101|20271231|{r}|1|M");
        cargar(&a, &SANCIONES, CABECERA_SANCIONES, &[&s("20000000002", "R-2")]);
        assert_eq!(valores(&a, "SELECT resolucion, visto_desde = TIMESTAMP '2026-12-20 10:00:00', visto_hasta IS NOT NULL
            FROM sancion_historia ORDER BY 1"), ["\"R-1\" true true", "\"R-2\" false false"],
            "la foto anterior entra con la fecha en que se cargó y se cierra al no estar en la nueva");
    }
}
