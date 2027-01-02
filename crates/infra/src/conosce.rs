//! Datos abiertos complementarios del OECE (CONOSCE): sanciones, socios, ofertas, consorcios y órdenes de compra.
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
        for anio in meses.iter().map(|m| m.anio).collect::<std::collections::BTreeSet<_>>() {
            for h in [&OFERTAS, &CONSORCIOS, &COMITES, &BUENAPRO] {
                paso(format!("{}-{anio}", h.fuente), &|| self.anual(a, h, anio));
            }
        }
        // Un contrato vivo suele haberse firmado antes del primer mes pedido: se añade el año anterior.
        let anios: std::collections::BTreeSet<u16> = meses.iter().flat_map(|m| [m.anio - 1, m.anio]).collect();
        for anio in anios {
            for h in [&DIRECTAS, &CONTRATOS] {
                paso(format!("{}-{anio}", h.fuente), &|| self.anual(a, h, anio));
            }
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
        let (url, archivo) = self.bajar(lista.ruta).map_err(|e| al_bajar(a, lista, e))?;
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

    /// Un archivo anual de CONOSCE. Un año se da por cerrado como su último mes.
    fn anual(&self, a: &AlmacenDuck, h: &Hoja, anio: u16) -> Resultado<Option<u64>> {
        let nombre = format!("{}-{anio}", h.fuente);
        if !self.refrescar && a.fuente_vigente(&nombre, Some(Mes { anio, mes: 12 }))? { return Ok(None); }
        let (url, archivo) = self.bajar(&h.ruta.replace("{anio}", &anio.to_string()))?;
        let huella = huella(&archivo)?;
        let malo = |m: String| Falla::new(Codigo::Api, format!("{nombre}: {m}"), "El OECE pudo cambiar el archivo; repite con --refresh.");
        let hoja = {
            let mut libro = open_workbook_auto(&archivo).map_err(|e| malo(e.to_string()))?;
            libro.worksheet_range_at(0).ok_or_else(|| malo("sin hojas".into()))?.map_err(|e| malo(e.to_string()))?
        };
        let r = guardar_hoja(a, h, anio, &url, &huella, &hoja);
        self.liberar(&archivo, r)
    }

    /// Tras cargar bien, la base conserva URL, fecha y huella; el archivo solo ocuparía disco.
    fn liberar(&self, archivo: &Path, r: Resultado<u64>) -> Resultado<Option<u64>> {
        if r.is_ok() { let _ = fs::remove_file(archivo); }
        r.map(Some)
    }
}

/// Un archivo por año: qué fuente es, dónde está, a qué tabla va y cómo se llena cada columna (tras `anio`).
struct Hoja {
    fuente: &'static str,
    tabla: &'static str,
    ruta: &'static str,
    /// Nombre de la columna en el archivo y qué se guarda de ella.
    columnas: &'static [(&'static str, Campo)],
}

#[derive(Clone, Copy, PartialEq)]
enum Campo {
    /// Sin este dato la fila no dice nada y se descarta.
    Clave,
    /// Una clave que es un RUC o un código del SEACE; se guarda como los escribe el OECE, con `PE-RUC-`.
    Proveedor,
    /// Código de entidad del SEACE (`010247`), que el OECE escribe `PE-CONSUCODE-10247`.
    Entidad,
    Texto,
    /// Un número; lo que no lo sea queda vacío en vez de tumbar la carga.
    Numero,
    /// `2026-01-31…` o `31/01/2026`.
    Dia,
}

pub(crate) fn dia(x: &str) -> Option<String> {
    let d = x.get(..10)?;
    let iso = match d.split('/').collect::<Vec<_>>()[..] {
        [dd, mm, aaaa] => format!("{aaaa}-{mm}-{dd}"),
        _ => d.to_owned(),
    };
    let n: Vec<u32> = iso.split('-').map(str::parse).collect::<Result<_, _>>().ok()?;
    matches!(n[..], [a, m, d] if (1900..2200).contains(&a) && (1..=12).contains(&m) && (1..=31).contains(&d)).then_some(iso)
}

/// Quién ofertó en cada convocatoria e ítem (SPEC-0001).
const OFERTAS: Hoja = Hoja {
    fuente: "ofertas",
    tabla: "oferta",
    ruta: "postor/{anio}/POSTOR{anio}_0.xlsx",
    columnas: &[("CODIGO_CONVOCATORIA", Campo::Clave), ("N_ITEM", Campo::Clave), ("RUC_CODIGO_POSTOR", Campo::Proveedor),
        ("POSTOR", Campo::Texto), ("FECHA_PRESENTACION_PROPUESTA", Campo::Dia)],
};

/// Buena pro por ítem, con valor referencial y monto adjudicado (SPEC-0033 y SPEC-0034). Sirve sin el OECE.
const BUENAPRO: Hoja = Hoja {
    fuente: "buenapro",
    tabla: "buena_pro",
    ruta: "adjudicaciones/{anio}/ADJUDICACIONES{anio}_0.xlsx",
    columnas: &[("CODIGOCONVOCATORIA", Campo::Clave), ("N_ITEM", Campo::Texto), ("ENTIDAD_RUC", Campo::Proveedor), ("ENTIDAD", Campo::Texto),
        ("OBJETOCONTRACTUAL", Campo::Texto), ("TIPOPROCESOSELECCION", Campo::Texto), ("DESCRIPCION_ITEM", Campo::Texto), ("ESTADO_ITEM", Campo::Texto),
        ("MONTO_REFERENCIAL_ITEM_SOLES", Campo::Numero), ("MONTO_ADJUDICADO_ITEM_SOLES", Campo::Numero), ("RUC PROVEEDOR", Campo::Proveedor),
        ("PROVEEDOR", Campo::Texto), ("FECHA_CONVOCATORIA", Campo::Dia), ("FECHA_BUENAPRO", Campo::Dia)],
};

/// Integrantes de los consorcios que ganaron (SPEC-0026).
const CONSORCIOS: Hoja = Hoja {
    fuente: "consorcios",
    tabla: "consorcio",
    ruta: "consorcios/{anio}/CONSORCIO{anio}_0.xlsx",
    columnas: &[("RUC_CONSORCIO", Campo::Proveedor), ("CONSORCIO", Campo::Texto), ("RUC_MIEMBRO", Campo::Proveedor), ("MIEMBRO", Campo::Texto)],
};

/// Quién evaluó cada convocatoria (SPEC-0027).
const COMITES: Hoja = Hoja {
    fuente: "comites",
    tabla: "comite",
    ruta: "miembroscomite/{anio}/MIEMBROCOMITE{anio}_0.xlsx",
    columnas: &[("CODIGOCONVOCATORIA", Campo::Clave), ("MIEMBROCOMITE", Campo::Clave)],
};

/// Compras directas con la causa legal invocada (SPEC-0027).
const DIRECTAS: Hoja = Hoja {
    fuente: "directas",
    tabla: "directa",
    ruta: "adjudicaciones/{anio}/ADJUDICACIONES_CD{anio}_0.xlsx",
    columnas: &[("CODIGOCONVOCATORIA", Campo::Clave), ("N_ITEM", Campo::Texto), ("CODIGOENTIDAD", Campo::Entidad), ("ENTIDAD", Campo::Texto),
        ("CAUSAL", Campo::Texto), ("PROCESO", Campo::Texto), ("DESCRIPCION_PROCESO", Campo::Texto), ("RUC PROVEEDOR", Campo::Proveedor),
        ("PROVEEDOR", Campo::Texto), ("MONTO_ADJUDICADO_ITEM_SOLES", Campo::Numero), ("FECHA_CONVOCATORIA", Campo::Dia), ("FECHA_BUENAPRO", Campo::Dia)],
};

/// Contratos con su vigencia y si tienen resolución (SPEC-0027).
const CONTRATOS: Hoja = Hoja {
    fuente: "contratos",
    tabla: "contrato_seace",
    ruta: "contratos/{anio}/CONTRATOS{anio}_0.xlsx",
    columnas: &[("CODIGOCONVOCATORIA", Campo::Clave), ("N_COD_CONTRATO", Campo::Clave), ("NUM_CONTRATO", Campo::Texto), ("RUC_CONTRATISTA", Campo::Proveedor),
        ("MONTO_CONTRATADO_TOTAL", Campo::Numero), ("MONEDA", Campo::Texto), ("FECHA_SUSCRIPCION_CONTRATO", Campo::Dia), ("FECHA_VIGENCIA_INICIAL", Campo::Dia),
        ("FECHA_VIGENCIA_FINAL", Campo::Dia), ("FECHA_VIGENCIA_FIN_ACTUALIZADA", Campo::Dia), ("TIENERESOLUCION", Campo::Texto)],
};

/// Reemplaza un año de una hoja: o entra completo, o queda lo anterior.
fn guardar_hoja(a: &AlmacenDuck, h: &Hoja, anio: u16, url: &str, huella: &str, hoja: &calamine::Range<Data>) -> Resultado<u64> {
    let nombre = format!("{}-{anio}", h.fuente);
    let anterior = carga_anterior(a, &nombre);
    let cambio = |m: String| Falla::new(Codigo::Api, format!("{nombre}{CAMBIO}{m}. Se conserva lo anterior."),
        "Revisa el archivo en el portal de CONOSCE y su diccionario de datos; si el cambio es legítimo, hay que adaptar corrup (docs/fuentes.md).");
    let mut filas = hoja.rows();
    let cabecera: Vec<String> = filas.next().unwrap_or_default().iter().map(|c| c.to_string().trim().to_owned()).collect();
    // Se busca por nombre: un cambio de orden no corrompe los datos.
    let columnas = h.columnas.iter().map(|(n, campo)| cabecera.iter().position(|c| c == n).map(|i| (i, *campo))
        .ok_or_else(|| cambio(format!("falta la columna {n}")))).collect::<Resultado<Vec<_>>>()?;
    a.atomico(|| {
        let e = |e: duckdb::Error| Falla::new(Codigo::Api, format!("{nombre}: {e}"), "Repite con --refresh.");
        a.con.execute(&format!("DELETE FROM {} WHERE anio = ?", h.tabla), [anio]).map_err(e)?;
        let mut ap = a.con.appender(h.tabla).map_err(e)?;
        let (mut n, mut malas) = (0u64, 0u64);
        'fila: for f in filas {
            let mut fila = vec![Some(anio.to_string())];
            for &(i, campo) in &columnas {
                let v = f.get(i).and_then(texto);
                if v.is_none() && matches!(campo, Campo::Clave | Campo::Proveedor) { malas += 1; continue 'fila; }
                fila.push(match campo {
                    Campo::Proveedor => v.map(|x| format!("PE-RUC-{x}")),
                    Campo::Entidad => v.map(|x| format!("PE-CONSUCODE-{}", x.trim_start_matches('0'))),
                    Campo::Numero => v.filter(|x| x.parse::<f64>().is_ok_and(f64::is_finite)),
                    Campo::Dia => v.as_deref().and_then(dia),
                    Campo::Clave | Campo::Texto => v,
                });
            }
            ap.append_row(duckdb::appender_params_from_iter(fila)).map_err(e)?;
            n += 1;
        }
        ap.flush().map_err(e)?;
        drop(ap);
        if n == 0 { return Err(cambio("el archivo llegó vacío".into())); }
        if malas * 5 > n { return Err(cambio(format!("{malas} filas sin sus datos clave"))); }
        if let Some((filas, _)) = anterior.as_ref().filter(|(f, _)| n * 2 < *f) {
            return Err(cambio(format!("llegó con {n} filas frente a {filas} de la carga anterior (¿truncado?)")));
        }
        a.anotar_fuente(&nombre, url, huella, n)?;
        Ok(n)
    })
}

/// Una lista viva de CONOSCE: tabla, ruta en el portal, columnas que se guardan y filas válidas.
pub(crate) struct Lista {
    pub nombre: &'static str,
    /// Columnas de la tabla, para comparar fotos en `<nombre>_historia` (DT-009).
    pub campos: &'static [&'static str],
    /// DT-008: columnas del CSV que corrup usa (si falta una, la fuente cambió) y las demás que trae hoy.
    pub requeridas: &'static [&'static str],
    pub conocidas: &'static [&'static str],
    /// Columna de la tabla con una fecha que casi siempre viene, y su nombre en el CSV.
    pub fecha: (&'static str, &'static str),
    pub ruta: &'static str,
    pub columnas: &'static str,
    pub filtro: &'static str,
}

pub(crate) const SANCIONES: Lista = Lista {
    nombre: "sancion",
    campos: &["ruc", "proveedor", "inicio", "fin", "resolucion", "motivo"],
    requeridas: &["RUC", "NOMBRE_RAZONODENOMINACIONSOCIAL", "FECHA_INICIO", "FECHA_FIN", "NUMERO_RESOLUCION", "DE_MOTIVO_INFRACCION"],
    conocidas: &["FECHA_CORTE", "ID_MOTIVO_INFRACCION"],
    fecha: ("inicio", "FECHA_INICIO"),
    ruta: "sancionados/sancionados.csv",
    columnas: "trim(RUC), trim(NOMBRE_RAZONODENOMINACIONSOCIAL), try_strptime(FECHA_INICIO, '%Y%m%d')::DATE,
             try_strptime(FECHA_FIN, '%Y%m%d')::DATE, NUMERO_RESOLUCION, DE_MOTIVO_INFRACCION",
    filtro: "length(trim(RUC)) = 11",
};

pub(crate) const SOCIOS: Lista = Lista {
    nombre: "socio",
    campos: &["ruc", "persona_id", "nombre", "rol", "desde"],
    requeridas: &["RUC", "TIPO_DOCUMENTO", "NUMERO_DOCUMENTO", "NOMBRE_RAZONODENOMINACIONSOCIAL", "TIPO_CONF_JURIDICA", "FECHA_INICIO_VIGENCIA"],
    conocidas: &["FECHA_CORTE", "ID_FORMA_SOCIETARIA", "DE_FORMA_SOCIETARIA"],
    fecha: ("desde", "FECHA_INICIO_VIGENCIA"),
    ruta: "conformacion/conformacion_juridica.csv",
    columnas: "trim(RUC), left(md5('corrup|' || TIPO_DOCUMENTO || '|' || trim(NUMERO_DOCUMENTO, E' \\t')), 16),
             trim(NOMBRE_RAZONODENOMINACIONSOCIAL), TIPO_CONF_JURIDICA, try_strptime(FECHA_INICIO_VIGENCIA, '%Y%m%d')::DATE",
    filtro: "length(trim(RUC)) = 11 AND length(trim(NUMERO_DOCUMENTO, E' \\t')) >= 6",
};

/// Marca de los errores en que la fuente cambió (formato, columnas, tamaño o dirección), distintos de «no respondió».
const CAMBIO: &str = ": la fuente cambió: ";

/// DT-008: el error dice que la fuente cambió y hay que revisarla; la foto anterior se conservó.
pub fn es_cambio_de_fuente(f: &Falla) -> bool {
    f.message.contains(CAMBIO)
}

/// DT-008: un fallo al bajar una lista que antes cargaba se clasifica.
/// Si la lista ya había cargado, un 404 no es «aún no publicado»: la dirección cambió.
pub(crate) fn al_bajar(a: &AlmacenDuck, lista: &Lista, e: Falla) -> Falla {
    match (e.code, carga_anterior(a, lista.nombre)) {
        (Codigo::NotFound, Some((_, cuando))) => Falla::new(Codigo::Api,
            format!("{}{CAMBIO}{} (antes cargaba, el {cuando}). Se conserva la foto anterior.", lista.nombre, e.message),
            "La dirección pudo cambiar: búscala en el portal de CONOSCE y úsala con CORRUP_CONOSCE (docs/fuentes.md)."),
        _ => e,
    }
}

/// Filas y fecha de la última carga buena de una fuente.
fn carga_anterior(a: &AlmacenDuck, nombre: &str) -> Option<(u64, String)> {
    a.con.query_row("SELECT filas, strftime(obtenido, '%Y-%m-%d') FROM archivo_fuente WHERE nombre = ?", [nombre],
        |r| Ok((u64::try_from(r.get::<_, i64>(0)?).unwrap_or(0), r.get::<_, String>(1)?))).ok()
}

/// Nombres de columna de la primera línea del CSV, sin la marca de orden de bytes.
fn cabecera(archivo: &Path) -> Resultado<Vec<String>> {
    let mut linea = String::new();
    std::io::BufRead::read_line(&mut std::io::BufReader::new(fs::File::open(archivo).map_err(Falla::interna)?), &mut linea)
        .map_err(Falla::interna)?;
    Ok(linea.trim_start_matches('\u{feff}').trim_end().split('|').map(|c| c.trim().to_owned()).collect())
}

/// Carga un CSV ya descargado de una lista viva, en una sola operación: o queda todo, o no cambia nada.
pub(crate) fn cargar_csv(a: &AlmacenDuck, lista: &Lista, url: &str, archivo: &Path) -> Resultado<u64> {
    let Lista { nombre, columnas, filtro, campos, requeridas, conocidas, fecha: (fecha, fecha_csv), .. } = *lista;
    let utf8 = archivo.with_extension("utf8.tmp");
    let huella = a_utf8(archivo, &utf8)?;
    // DT-008: si la fuente cambió, se dice y no se toca la foto anterior.
    let anterior = carga_anterior(a, nombre);
    let cambio = |detalle: String| Falla::new(Codigo::Api,
        format!("{nombre}{CAMBIO}{detalle}. Se conserva la foto anterior{}.", anterior.as_ref().map_or(String::new(), |(_, c)| format!(", cargada el {c}"))),
        "Revisa el archivo en el portal de CONOSCE y su diccionario de datos; si el cambio es legítimo, hay que adaptar corrup (docs/fuentes.md).");
    let columnas_csv = cabecera(&utf8)?;
    let faltan: Vec<&str> = requeridas.iter().copied().filter(|c| !columnas_csv.iter().any(|x| x.as_str() == *c)).collect();
    if !faltan.is_empty() {
        let _ = fs::remove_file(&utf8);
        return Err(cambio(format!("faltan las columnas {}", faltan.join(", "))));
    }
    let nuevas: Vec<&str> = columnas_csv.iter().map(String::as_str)
        .filter(|c| !c.is_empty() && !requeridas.contains(c) && !conocidas.contains(c)).collect();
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
            return Err(cambio("el archivo llegó vacío".into()));
        }
        if let Some((filas, _)) = anterior.as_ref().filter(|(f, _)| (n as u64) * 2 < *f) {
            return Err(cambio(format!("llegó con {n} filas frente a {filas} de la carga anterior (¿truncado?)")));
        }
        let ilegibles: i64 = a.con.query_row(&format!("SELECT count(*) FROM {nombre} WHERE {fecha} IS NULL"), [], |r| r.get(0)).map_err(e)?;
        if ilegibles * 5 > n as i64 {
            return Err(cambio(format!("{ilegibles} de {n} filas traen {fecha_csv} que ya no se lee como fecha")));
        }
        // Se cierra lo que ya no está y se abre lo nuevo; lo que sigue igual no ocupa nada más.
        let igual = campos.iter().map(|c| format!("h.{c} IS NOT DISTINCT FROM s.{c}")).collect::<Vec<_>>().join(" AND ");
        a.con.execute(&format!("UPDATE {nombre}_historia h SET visto_hasta = now()::TIMESTAMP
            WHERE visto_hasta IS NULL AND NOT EXISTS (SELECT 1 FROM {nombre} s WHERE {igual})"), []).map_err(e)?;
        a.con.execute(&format!("INSERT INTO {nombre}_historia SELECT DISTINCT s.*, now()::TIMESTAMP, NULL::TIMESTAMP
            FROM {nombre} s WHERE NOT EXISTS (SELECT 1 FROM {nombre}_historia h WHERE h.visto_hasta IS NULL AND {igual})"), [])
            .map_err(e)?;
        a.anotar_fuente(nombre, url, &huella, n as u64)?;
        if !nuevas.is_empty() {
            a.con.execute("INSERT INTO aviso_fuente VALUES (?, now()::TIMESTAMP, ?)",
                params![nombre, format!("columnas nuevas en el CSV: {}. Se cargó igual; revisa si cambió el formato.", nuevas.join(", "))]).map_err(e)?;
        }
        Ok(n as u64)
    });
    let _ = fs::remove_file(&utf8);
    r
}

pub(crate) fn texto(c: &Data) -> Option<String> {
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
pub(crate) fn a_utf8(origen: &Path, destino: &Path) -> Resultado<String> {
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

pub(crate) fn huella(p: &Path) -> Resultado<String> {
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

    fn intentar(a: &AlmacenDuck, lista: &Lista, cabecera: &str, filas: &[&str]) -> Resultado<u64> {
        let d = tempfile::tempdir().unwrap();
        let archivo = d.path().join("lista.csv");
        fs::write(&archivo, format!("{cabecera}\r\n{}\r\n", filas.join("\r\n"))).unwrap();
        cargar_csv(a, lista, "https://ejemplo/lista.csv", &archivo)
    }

    fn sancion(ruc: &str, inicio: &str) -> String {
        format!("20261226|{ruc}|P|{inicio}|20271231|R-{ruc}|1|M")
    }

    /// Una foto buena de sanciones con `n` filas, para comparar contra ella.
    fn base_con_sanciones(n: usize) -> AlmacenDuck {
        let a = AlmacenDuck::en_memoria().unwrap();
        let filas: Vec<String> = (0..n).map(|i| sancion(&format!("2000000{i:04}"), "20250101")).collect();
        intentar(&a, &SANCIONES, CABECERA_SANCIONES, &filas.iter().map(String::as_str).collect::<Vec<_>>()).unwrap();
        a
    }

    fn foto(a: &AlmacenDuck) -> Vec<String> {
        valores(a, "SELECT ruc FROM sancion ORDER BY 1")
    }

    /// SPEC-0001: las ofertas de un año se reemplazan enteras, por nombre de columna, y un archivo malo no borra las buenas.
    #[test]
    fn las_ofertas_de_un_anio_se_reemplazan_o_se_conservan() {
        let hoja = |filas: &[&[&str]]| {
            let mut r = calamine::Range::new((0, 0), (filas.len() as u32 - 1, 5));
            for (i, f) in filas.iter().enumerate() {
                for (j, v) in f.iter().enumerate() { r.set_value((i as u32, j as u32), Data::String((*v).into())); }
            }
            r
        };
        // Columnas en otro orden que el del portal: se buscan por nombre.
        let cab: &[&str] = &["N_ITEM", "CODIGO_CONVOCATORIA", "FECHACONVOCATORIA", "RUC_CODIGO_POSTOR", "POSTOR", "FECHA_PRESENTACION_PROPUESTA"];
        let a = AlmacenDuck::en_memoria().unwrap();
        let carga = |anio, filas: &[&[&str]]| guardar_hoja(&a, &OFERTAS, anio, "u", "h", &hoja(filas));
        let todo = || valores(&a, "SELECT anio, convocatoria, item, proveedor_id, presentada FROM oferta ORDER BY ALL");
        carga(2024, &[cab, &["1", "900", "x", "20000000009", "N", "2024-02-01"]]).unwrap();
        carga(2025, &[cab, &["1", "1000", "x", "20000000001", "A", "2025-04-08"], &["2", "1000", "x", "1808784", "CONSORCIO", "2025-04-08"],
            &["1", "1001", "x", "20000000002", "B", "2025-04-09"]]).unwrap();
        let antes = todo();
        assert_eq!(antes.len(), 4);
        assert!(antes.iter().any(|f| f.contains("PE-RUC-1808784") && f.contains("2025-04-08")), "{antes:?}");
        for (malo, dice) in [
            (vec![&["N_ITEM", "CODIGO_CONVOCATORIA", "F", "RUC", "POSTOR", "FECHA_PRESENTACION_PROPUESTA"][..], &["1", "1", "x", "2", "A", "2025-01-01"][..]], "RUC_CODIGO_POSTOR"),
            (vec![cab], "vacío"),
            (vec![cab, &["1", "1000", "x", "20000000001", "A", "2025-04-08"][..]], "3 de la carga anterior"),
        ] {
            let e = carga(2025, &malo).expect_err("un archivo malo no debe cargarse");
            assert!(es_cambio_de_fuente(&e) && e.message.contains(dice), "{}", e.message);
            assert_eq!(todo(), antes);
        }
    }

    /// SPEC-0026: los integrantes entran con la misma forma de código que las adjudicaciones, y otra carga del año los reemplaza.
    #[test]
    fn los_integrantes_de_un_consorcio_se_cruzan_con_lo_adjudicado() {
        let hoja = |filas: &[[&str; 5]]| {
            let mut r = calamine::Range::new((0, 0), (filas.len() as u32 - 1, 4));
            for (i, f) in filas.iter().enumerate() {
                for (j, v) in f.iter().enumerate() { r.set_value((i as u32, j as u32), Data::String((*v).into())); }
            }
            r
        };
        let cab = ["AÑO", "RUC_CONSORCIO", "CONSORCIO", "RUC_MIEMBRO", "MIEMBRO"];
        let a = AlmacenDuck::en_memoria().unwrap();
        let (x, y) = (["2026", "1808784", "CONSORCIO", "20000000001", "A"], ["2026", "1808784", "CONSORCIO", "20000000002", "B"]);
        // Una fila sin integrante no dice nada: se descarta sin perder las demás.
        for _ in 0..2 {
            let filas = [cab, x, y, ["2026", "1808785", "OTRO", "20000000003", "C"], ["2026", "1808786", "OTRO", "20000000004", "D"],
                ["2026", "1808787", "OTRO", "20000000005", "E"], ["2026", "1808788", "OTRO", "", ""]];
            assert_eq!(guardar_hoja(&a, &CONSORCIOS, 2026, "u", "h", &hoja(&filas)).unwrap(), 5);
        }
        a.ejecutar("INSERT INTO adjudicacion VALUES ('2026-01','o','a','PE-RUC-1808784','CONSORCIO',1,'PEN','2026-02-01')").unwrap();
        assert_eq!(valores(&a, "SELECT c.integrante_id FROM adjudicacion a JOIN consorcio c ON c.consorcio_id = a.proveedor_id ORDER BY 1").len(), 2);
    }

    /// SPEC-0027: los dos formatos de fecha del portal entran iguales, y un valor ilegible queda vacío sin perder la fila.
    #[test]
    fn una_directa_guarda_su_causa_sus_fechas_y_su_entidad() {
        assert_eq!(dia("07/11/2023").as_deref(), Some("2023-11-07"));
        assert_eq!(dia("2023-11-07 00:00:00").as_deref(), Some("2023-11-07"));
        assert_eq!((dia("31/13/2023"), dia("pronto"), dia("sin fecha aún")), (None, None, None));
        let cab: Vec<&str> = DIRECTAS.columnas.iter().map(|c| c.0).collect();
        let fila = ["958589", "1", "010247", "E", "SITUACIÓN EMERGENCIA", "D-1", "X", "99000035391", "P", "n/d", "07/11/2023", "pronto"];
        let mut r = calamine::Range::new((0, 0), (1, 11));
        for j in 0..12 {
            r.set_value((0, j as u32), Data::String(cab[j].into()));
            r.set_value((1, j as u32), Data::String(fila[j].into()));
        }
        let a = AlmacenDuck::en_memoria().unwrap();
        guardar_hoja(&a, &DIRECTAS, 2023, "u", "h", &r).unwrap();
        let v = valores(&a, "SELECT entidad_id, causa, proveedor_id, monto_pen IS NULL, convocada, buena_pro IS NULL FROM directa").concat();
        for x in ["PE-CONSUCODE-10247", "EMERGENCIA", "PE-RUC-99000035391", "2023-11-07"] { assert!(v.contains(x), "{v}"); }
    }

    /// DT-008: una columna renombrada es un cambio de la fuente: se avisa y la foto anterior queda intacta.
    #[test]
    fn una_columna_renombrada_avisa_y_conserva_la_foto() {
        let a = base_con_sanciones(3);
        let antes = foto(&a);
        let e = intentar(&a, &SANCIONES, &CABECERA_SANCIONES.replace("|RUC|", "|NRO_RUC|"), &[&sancion("20000000099", "20250101")])
            .expect_err("una columna renombrada no debe cargarse");
        assert!(es_cambio_de_fuente(&e) && e.message.contains("RUC"), "{}", e.message);
        assert_eq!(foto(&a), antes);
        assert_eq!(valores(&a, "SELECT count(*) FROM sancion_historia WHERE visto_hasta IS NULL"), ["3"], "la historia tampoco cambia");
    }

    /// Una fecha que ya no se lee (otro formato) no se carga como vacía en silencio.
    #[test]
    fn una_fecha_que_ya_no_se_lee_avisa() {
        let a = base_con_sanciones(3);
        let filas: Vec<String> = (0..3).map(|i| sancion(&format!("2000000{i:04}"), "01/01/2025")).collect();
        let e = intentar(&a, &SANCIONES, CABECERA_SANCIONES, &filas.iter().map(String::as_str).collect::<Vec<_>>())
            .expect_err("fechas ilegibles no deben reemplazar la foto");
        assert!(es_cambio_de_fuente(&e) && e.message.contains("FECHA_INICIO"), "{}", e.message);
        assert_eq!(valores(&a, "SELECT count(*) FROM sancion WHERE inicio IS NULL"), ["0"]);
    }

    /// Una lista que llega con menos de la mitad de filas que la anterior se trata como truncada.
    #[test]
    fn una_lista_truncada_avisa_y_conserva_la_foto() {
        let a = base_con_sanciones(10);
        let e = intentar(&a, &SANCIONES, CABECERA_SANCIONES, &[&sancion("20000000001", "20250101"), &sancion("20000000002", "20250101")])
            .expect_err("2 filas frente a 10 no deben reemplazar la foto");
        assert!(es_cambio_de_fuente(&e) && e.message.contains("10"), "{}", e.message);
        assert_eq!(foto(&a).len(), 10);
    }

    /// Una columna nueva no bloquea la carga, pero queda anotada para revisarla.
    #[test]
    fn una_columna_nueva_se_anota_sin_bloquear() {
        let a = base_con_sanciones(3);
        let filas: Vec<String> = (0..3).map(|i| format!("{}|X", sancion(&format!("2000000{i:04}"), "20250101"))).collect();
        intentar(&a, &SANCIONES, &format!("{CABECERA_SANCIONES}|COLUMNA_NUEVA"), &filas.iter().map(String::as_str).collect::<Vec<_>>()).unwrap();
        let avisos = valores(&a, "SELECT aviso FROM aviso_fuente WHERE nombre = 'sancion'");
        assert!(avisos.len() == 1 && avisos[0].contains("COLUMNA_NUEVA"), "{avisos:?}");
    }

    /// Control: una carga normal, con filas nuevas, no dispara ningún aviso.
    #[test]
    fn una_carga_normal_con_filas_nuevas_no_avisa() {
        let a = base_con_sanciones(3);
        let filas: Vec<String> = (0..4).map(|i| sancion(&format!("2000000{i:04}"), "20250101")).collect();
        assert_eq!(intentar(&a, &SANCIONES, CABECERA_SANCIONES, &filas.iter().map(String::as_str).collect::<Vec<_>>()).unwrap(), 4);
        assert_eq!(foto(&a).len(), 4);
        assert_eq!(valores(&a, "SELECT count(*) FROM aviso_fuente"), ["0"]);
    }

    /// Una lista que antes cargaba y ahora responde 404 cambió de dirección: no es «aún no publicado».
    #[test]
    fn una_lista_que_desaparece_es_un_cambio_de_direccion() {
        let a = base_con_sanciones(3);
        let e = al_bajar(&a, &SANCIONES, Falla::new(Codigo::NotFound, "https://ejemplo/lista.csv: no existe", "Comprueba."));
        assert!(es_cambio_de_fuente(&e) && e.code != Codigo::NotFound, "{}", e.message);
        let nueva = AlmacenDuck::en_memoria().unwrap();
        let e = al_bajar(&nueva, &SANCIONES, Falla::new(Codigo::NotFound, "https://ejemplo/lista.csv: no existe", "Comprueba."));
        assert!(!es_cambio_de_fuente(&e), "sin carga anterior no se sabe si cambió");
    }
}
