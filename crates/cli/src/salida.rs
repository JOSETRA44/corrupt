//! Contrato de salida ARSENAL-SPEC §1: tabla, json, jsonl, csv y md.
use clap::ValueEnum;
use corrup_aplicacion::{Falla, Fila, Resultado};
use serde_json::{json, Value};
use std::{fmt::Write as _, fs, io::{self, Write as _}, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum, Default)]
pub enum Formato { #[default] Table, Json, Jsonl, Csv, Md }

pub struct Salida {
    pub formato: Formato,
    pub archivo: Option<PathBuf>,
    pub comando: &'static str,
}

/// Lo que produce un comando: filas planas, datos completos o un texto ya redactado.
#[derive(Default)]
pub struct Respuesta {
    pub filas: Vec<Fila>,
    pub datos: Value,
    pub meta: Value,
    pub texto: Option<String>,
    pub cacheado: bool,
}

impl Respuesta {
    pub fn filas(filas: Vec<Fila>) -> Self { Self { filas, ..Self::default() } }
}

/// Fecha y hora UTC en ISO 8601 (algoritmo civil de Howard Hinnant).
pub fn ahora() -> String {
    let s = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (dias, resto) = ((s / 86400) as i64 + 719_468, s % 86400);
    let era = dias / 146_097;
    let doe = dias % 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", resto / 3600, resto % 3600 / 60, resto % 60)
}

fn celda(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Number(n) if n.is_f64() => format!("{:.2}", n.as_f64().unwrap_or(0.0)),
        Value::Array(a) => a.iter().map(celda).collect::<Vec<_>>().join(" · "),
        otro => otro.to_string(),
    }
}

impl Salida {
    pub fn render(&self, r: &Respuesta) -> String {
        if let (Some(t), Formato::Table | Formato::Md) = (&r.texto, self.formato) {
            return t.clone();
        }
        let columnas: Vec<&String> = r.filas.first().map(|f| f.keys().collect()).unwrap_or_default();
        let mut s = String::new();
        match self.formato {
            Formato::Json => {
                let datos = r.texto.as_ref().map_or_else(|| r.datos.clone(), |t| json!({"texto": t}));
                let _ = writeln!(s, "{:#}", json!({"ok": true, "command": self.comando, "source": "corrup", "fetched_at": ahora(),
                    "cached": r.cacheado, "count": r.filas.len(), "meta": r.meta, "data": datos, "rows": r.filas}));
            }
            Formato::Jsonl => {
                if r.filas.is_empty() && !r.datos.is_null() { let _ = writeln!(s, "{}", r.datos); }
                for f in &r.filas { let _ = writeln!(s, "{}", Value::Object(f.clone())); }
            }
            _ if r.filas.is_empty() => {
                if r.datos.is_null() { eprintln!("Sin resultados."); } else { let _ = writeln!(s, "{:#}", r.datos); }
            }
            Formato::Csv => {
                let c = |t: String| if t.contains([',', '"', '\n', '\r']) { format!("\"{}\"", t.replace('"', "\"\"")) } else { t };
                let _ = writeln!(s, "{}", columnas.iter().map(|x| c((*x).clone())).collect::<Vec<_>>().join(","));
                for f in &r.filas { let _ = writeln!(s, "{}", columnas.iter().map(|k| c(celda(&f[*k]))).collect::<Vec<_>>().join(",")); }
            }
            Formato::Md => {
                let _ = writeln!(s, "| {} |", columnas.iter().map(|x| x.as_str()).collect::<Vec<_>>().join(" | "));
                let _ = writeln!(s, "|{}", " --- |".repeat(columnas.len()));
                for f in &r.filas {
                    let _ = writeln!(s, "| {} |", columnas.iter().map(|k| celda(&f[*k]).replace('|', "\\|").replace('\n', " ")).collect::<Vec<_>>().join(" | "));
                }
            }
            Formato::Table => {
                // Una ficha por fila: los textos en español no caben en columnas de terminal.
                for (i, f) in r.filas.iter().enumerate() {
                    if columnas.len() > 5 {
                        let _ = writeln!(s, "── {} ──", i + 1);
                        for (k, v) in f { if !v.is_null() { let _ = writeln!(s, "{k:>14}: {}", celda(v)); } }
                    } else {
                        let _ = writeln!(s, "{}", f.values().map(celda).collect::<Vec<_>>().join("  │  "));
                    }
                }
            }
        }
        s
    }

    pub fn emitir(&self, r: &Respuesta) -> Resultado<()> {
        let t = self.render(r);
        match &self.archivo {
            Some(p) => fs::write(p, t).map_err(Falla::interna),
            // Un `| head` que cierra el tubo no es un error.
            None => match io::stdout().write_all(t.as_bytes()) {
                Err(e) if e.kind() != io::ErrorKind::BrokenPipe => Err(Falla::interna(e)),
                _ => Ok(()),
            },
        }
    }

    pub fn fallar(&self, f: &Falla) {
        if matches!(self.formato, Formato::Json | Formato::Jsonl) {
            println!("{}", json!({"ok": false, "command": self.comando, "source": "corrup", "fetched_at": ahora(), "error": f}));
        }
        eprintln!("Error: {}\nSugerencia: {}", f.message, f.hint);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn caso() -> Respuesta {
        let Value::Object(f) = json!({"n": "Ñuñoa, \"Perú\" | x", "m": 1.5, "v": null}) else { unreachable!() };
        Respuesta::filas(vec![f])
    }
    fn pinta(formato: Formato, r: &Respuesta) -> String {
        Salida { formato, archivo: None, comando: "x" }.render(r)
    }

    #[test]
    fn cada_formato_conserva_los_acentos() {
        for f in [Formato::Table, Formato::Json, Formato::Jsonl, Formato::Csv, Formato::Md] {
            assert!(pinta(f, &caso()).contains("Ñuñoa"));
        }
        assert_eq!(pinta(Formato::Csv, &caso()), "n,m,v\n\"Ñuñoa, \"\"Perú\"\" | x\",1.50,\n");
        assert!(pinta(Formato::Md, &caso()).contains("\\|"));
    }

    #[test]
    fn el_sobre_json_cumple_el_contrato_y_vacio_no_es_error() {
        for r in [caso(), Respuesta::default()] {
            let v: Value = serde_json::from_str(&pinta(Formato::Json, &r)).unwrap();
            assert_eq!(v["ok"], true);
            assert_eq!(v["count"].as_u64().unwrap() as usize, v["rows"].as_array().unwrap().len());
            for k in ["command", "source", "fetched_at", "cached", "meta", "data"] { assert!(v.get(k).is_some(), "{k}"); }
        }
    }
}
