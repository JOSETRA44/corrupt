mod mcp;
mod salida;
mod servicio;

use clap::{Args, CommandFactory, Parser, Subcommand};
use corrup_aplicacion::{sincronizar, Almacen, Codigo, Falla, Resultado};
use corrup_dominio::Mes;
use corrup_infra::{AlmacenDuck, Cliente, Conosce, Oece};
use salida::{Formato, Respuesta, Salida};
use serde_json::{json, Value};
use servicio::{extracto, Filtro, Servicio};
use std::{path::PathBuf, process::exit};

/// Vigila las compras del Estado peruano: datos abiertos convertidos en alertas verificables.
#[derive(Parser)]
#[command(name = "corrup", version)]
struct Cli {
    #[command(flatten)]
    global: Global,
    #[command(subcommand)]
    comando: Comando,
}

#[derive(Args)]
struct Global {
    /// Formato de salida
    #[arg(short, long, global = true, value_enum, default_value_t)]
    format: Formato,
    /// Escribe el resultado en un archivo
    #[arg(short, long, global = true)]
    output: Option<PathBuf>,
    /// Sin avisos de progreso en stderr
    #[arg(short, long, global = true)]
    quiet: bool,
    /// Sin colores (corrup nunca los usa; se acepta por compatibilidad)
    #[arg(long, global = true)]
    no_color: bool,
    /// Vuelve a descargar aunque exista copia local
    #[arg(long, global = true, alias = "no-cache")]
    refresh: bool,
    /// Carpeta con reglas propias (.toml + .sql), que se suman a las incluidas
    #[arg(long, global = true, env = "CORRUP_REGLAS")]
    reglas_propias: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Comando {
    /// Descarga y carga los datos oficiales; solo baja lo que cambió
    Sync {
        /// Primer mes, AAAA-MM
        #[arg(long)]
        desde: Mes,
        /// Último mes, AAAA-MM (por defecto, el actual)
        #[arg(long)]
        hasta: Option<Mes>,
        /// Omite sanciones, socios y órdenes de compra
        #[arg(long)]
        solo_procesos: bool,
        /// Omite la lista de socios (unos 230 MB)
        #[arg(long)]
        sin_socios: bool,
    },
    /// Ejecuta las reglas sobre los datos cargados
    Analizar,
    /// Casos que merecen revisión, por prioridad
    Alertas {
        /// Id de una regla
        #[arg(long, default_value = "")]
        regla: String,
        /// Parte del nombre de la entidad
        #[arg(long, default_value = "")]
        entidad: String,
        /// Departamento exacto
        #[arg(long, default_value = "")]
        departamento: String,
        /// Fecha mínima AAAA-MM-DD
        #[arg(long, default_value = "")]
        desde: String,
        /// Monto mínimo en soles
        #[arg(long, default_value_t = 0.0)]
        monto_minimo: f64,
        #[command(flatten)]
        pag: Pagina,
    },
    /// Busca procesos por entidad, objeto, código o proveedor
    Buscar {
        texto: String,
        #[command(flatten)]
        pag: Pagina,
    },
    /// Todo sobre un proceso
    Expediente { ocid: String },
    /// Perfil y vínculos de un proveedor
    Proveedor { ruc: String },
    /// Descarga un documento y extrae su texto por página
    Documento {
        url: String,
        /// Registra un archivo que ya bajaste con tu navegador
        #[arg(long)]
        archivo: Option<PathBuf>,
        /// Solo las páginas que contienen este texto
        #[arg(long)]
        buscar: Option<String>,
    },
    /// Informe en Markdown de un proceso
    Informe { ocid: String },
    /// Borrador de solicitud de acceso a la información (no la envía)
    Solicitud {
        ocid: String,
        /// Documento que se pide; se puede repetir
        #[arg(long, required = true)]
        pedir: Vec<String>,
    },
    /// Fichas de las reglas
    Reglas,
    /// Consulta SQL de solo lectura
    Sql {
        consulta: String,
        /// Máximo de filas
        #[arg(long, default_value_t = 100)]
        max: u32,
    },
    /// Datos cargados, fuentes y tablas
    Estado,
    /// Copias locales de las descargas
    Cache {
        #[arg(value_parser = ["stats", "path", "clear"])]
        accion: String,
    },
    /// Manifiesto de comandos para agentes
    Describe { comando: Option<String>, #[arg(long)] json: bool },
    /// Servidor MCP por stdio
    Mcp,
}

#[derive(Args)]
struct Pagina {
    /// Filas por página (1 a 200)
    #[arg(long, default_value_t = 20)]
    max: u32,
    /// Página, desde 1
    #[arg(long, default_value_t = 1)]
    pagina: u32,
}

impl Comando {
    fn nombre(&self) -> &'static str {
        match self {
            Self::Sync { .. } => "sync", Self::Analizar => "analizar", Self::Alertas { .. } => "alertas",
            Self::Buscar { .. } => "buscar", Self::Expediente { .. } => "expediente", Self::Proveedor { .. } => "proveedor",
            Self::Documento { .. } => "documento", Self::Informe { .. } => "informe", Self::Solicitud { .. } => "solicitud",
            Self::Reglas => "reglas", Self::Sql { .. } => "sql", Self::Estado => "estado", Self::Cache { .. } => "cache",
            Self::Describe { .. } => "describe", Self::Mcp => "mcp",
        }
    }
}

fn main() {
    let cli = Cli::parse();
    let salida = Salida { formato: cli.global.format, archivo: cli.global.output.clone(), comando: cli.comando.nombre() };
    let r = correr(cli).and_then(|(r, parcial)| salida.emitir(&r).map(|()| parcial));
    match r {
        Ok(None) => {}
        Ok(Some(f)) => {
            eprintln!("Incompleto: {}\nSugerencia: {}", f.message, f.hint);
            exit(f.code.salida());
        }
        Err(f) => {
            salida.fallar(&f);
            exit(f.code.salida());
        }
    }
}

/// Devuelve la respuesta y, si algo quedó a medias, la primera falla.
fn correr(cli: Cli) -> Resultado<(Respuesta, Option<Falla>)> {
    let g = cli.global;
    let s = Servicio::new(g.reglas_propias)?;
    let avisar = |t: &str| if !g.quiet { eprintln!("{t}") };
    let datos = |v: Value| Respuesta { datos: v, ..Respuesta::default() };
    let r = match cli.comando {
        Comando::Sync { desde, hasta, solo_procesos, sin_socios } => {
            let hasta = match hasta { Some(m) => m, None => salida::ahora()[..7].parse()? };
            if hasta < desde {
                return Err(Falla::new(Codigo::Usage, "«hasta» es anterior a «desde»", "Invierte los meses."));
            }
            let http = Cliente::compartido(&s.rutas.ritmo())?;
            let mut a = AlmacenDuck::abrir(&s.rutas)?;
            let meses: Vec<Mes> = Mes::rango(desde, hasta).collect();
            let res = sincronizar(&Oece { http: &http, rutas: &s.rutas }, &mut a, meses.iter().copied(), g.refresh, &avisar);
            let mut falla = res.iter().find_map(|x| x.error.clone());
            let mut filas = vec![];
            for x in &res {
                if let Value::Object(f) = json!({"fuente": format!("oece-{}", x.mes), "estado": x.estado, "filas": x.procesos,
                    "error": x.error.as_ref().map(|e| &e.message)}) { filas.push(f); }
            }
            if !solo_procesos {
                let c = Conosce { http: &http, rutas: &s.rutas, refrescar: g.refresh, socios: !sin_socios };
                for (n, r) in a.complementos(&c, &meses, &avisar) {
                    let (estado, k, e) = clasificar(r);
                    if let Value::Object(f) = json!({"fuente": n, "estado": estado, "filas": k, "error": e.as_ref().map(|e| &e.message)}) { filas.push(f); }
                    falla = falla.or(e);
                }
            }
            return Ok((Respuesta::filas(filas), falla));
        }
        Comando::Analizar => {
            let reglas = s.reglas()?;
            let mut a = AlmacenDuck::abrir(&s.rutas)?;
            let (mut filas, mut falla) = (vec![], None);
            for r in &reglas {
                avisar(&format!("{}: evaluando", r.id));
                let faltan = a.faltantes(r)?;
                // Se evalúa igual, para retirar alertas de una fuente que ya no está.
                let alertas = match a.evaluar(r) {
                    Ok(n) if faltan.is_empty() => json!(n),
                    Ok(_) => json!(format!("no disponible: falta cargar {}", faltan.join(", "))),
                    Err(e) => {
                        falla = falla.or(Some(e));
                        json!("error: conserva el resultado anterior")
                    }
                };
                if let Value::Object(f) = json!({"regla": r.id, "alertas": alertas, "madurez": r.madurez, "titulo": r.titulo}) { filas.push(f); }
            }
            return Ok((Respuesta::filas(filas), falla));
        }
        Comando::Alertas { regla, entidad, departamento, desde, monto_minimo, pag } => {
            let (total, filas) = s.alertas(&Filtro { regla, entidad, departamento, desde, monto_minimo, limite: pag.max, pagina: pag.pagina })?;
            avisar(&format!("{total} casos. {}", servicio::AVISO));
            Respuesta { meta: json!({"total": total, "page": pag.pagina, "per_page": pag.max}), ..Respuesta::filas(filas) }
        }
        Comando::Buscar { texto, pag } => Respuesta::filas(s.buscar(&texto, pag.max, pag.pagina)?),
        Comando::Expediente { ocid } => datos(s.expediente(&ocid)?),
        Comando::Proveedor { ruc } => datos(s.proveedor(&ruc)?),
        Comando::Documento { url, archivo, buscar } => {
            datos(extracto(&s.documento(&url, archivo.as_deref(), g.refresh)?, None, buscar.as_deref(), 200_000))
        }
        Comando::Informe { ocid } => Respuesta { texto: Some(s.informe(&ocid)?), ..Respuesta::default() },
        Comando::Solicitud { ocid, pedir } => Respuesta { texto: Some(s.solicitud(&ocid, pedir)?), ..Respuesta::default() },
        Comando::Reglas => {
            let r = s.reglas()?;
            let filas = r.iter().filter_map(|r| match json!({"id": r.id, "peso": r.peso, "madurez": r.madurez, "titulo": r.titulo}) {
                Value::Object(f) => Some(f), _ => None }).collect();
            Respuesta { datos: json!(r), ..Respuesta::filas(filas) }
        }
        Comando::Sql { consulta, max } => Respuesta::filas(s.sql(&consulta, max)?),
        Comando::Estado => datos(s.estado()?),
        Comando::Cache { accion } => cache(&s, &accion)?,
        Comando::Describe { comando, json: _ } => datos(describir(comando.as_deref())?),
        Comando::Mcp => {
            mcp::servir(s)?;
            exit(0)
        }
    };
    Ok((r, None))
}

/// `clear` borra solo las descargas masivas, que se pueden volver a bajar; nunca los documentos.
fn cache(s: &Servicio, accion: &str) -> Resultado<Respuesta> {
    let carpeta = s.rutas.fuentes();
    let (mut n, mut bytes) = (0u64, 0u64);
    for e in std::fs::read_dir(&carpeta).map_err(Falla::interna)?.flatten() {
        n += 1;
        bytes += e.metadata().map_or(0, |m| m.len());
        if accion == "clear" { std::fs::remove_file(e.path()).map_err(Falla::interna)?; }
    }
    Ok(Respuesta { datos: json!({"carpeta": carpeta, "archivos": n, "bytes": bytes, "borrados": accion == "clear"}), ..Respuesta::default() })
}

/// Se deriva del analizador de argumentos, así que no puede quedar desactualizado.
fn describir(solo: Option<&str>) -> Resultado<Value> {
    let raiz = Cli::command();
    let red = ["sync", "documento"];
    let comandos: Vec<Value> = raiz.get_subcommands().filter(|c| solo.is_none_or(|n| n == c.get_name())).map(|c| {
        let arg = |a: &clap::Arg| json!({
            "name": a.get_long().map_or_else(|| a.get_id().to_string(), |l| format!("--{l}")),
            "required": a.is_required_set(), "help": a.get_help().map(ToString::to_string),
            "default": a.get_default_values().first().map(|d| d.to_string_lossy().into_owned())});
        json!({"name": c.get_name(), "summary": c.get_about().map(ToString::to_string), "network": red.contains(&c.get_name()),
            "arguments": c.get_positionals().map(arg).collect::<Vec<_>>(), "options": c.get_opts().map(arg).collect::<Vec<_>>()})
    }).collect();
    if comandos.is_empty() {
        return Err(Falla::new(Codigo::Usage, "ese comando no existe", "Mira la lista con: corrup describe"));
    }
    Ok(json!({"name": "corrup", "version": env!("CARGO_PKG_VERSION"),
        "source": {"api": "OECE Contrataciones Abiertas", "base_url": "https://contratacionesabiertas.oece.gob.pe", "auth": "none"},
        "formats": ["table", "json", "jsonl", "csv", "md"],
        "exit_codes": {"0": "ok", "1": "api", "2": "usage", "3": "not_found", "4": "auth", "5": "rate_limit", "6": "network"},
        "commands": comandos}))
}

/// Estado de una fuente complementaria tras `sync`.
fn clasificar(r: Resultado<Option<u64>>) -> (&'static str, u64, Option<Falla>) {
    match r {
        Ok(Some(k)) => ("cargado", k, None),
        Ok(None) => ("sin_cambios", 0, None),
        // DT-008: la fuente cambió (formato, tamaño o dirección); se conservó la foto anterior.
        Err(e) if corrup_infra::es_cambio_de_fuente(&e) => ("fuente_cambio", 0, Some(e)),
        Err(e) if matches!(e.code, Codigo::Network | Codigo::RateLimit) => ("sin_respuesta", 0, Some(e)),
        // Las órdenes del mes en curso se publican con retraso: es normal.
        Err(e) if e.code == Codigo::NotFound => ("no_publicado", 0, None),
        Err(e) => ("error", 0, Some(e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// DT-008: «la fuente cambió, revisa», «no respondió» y «cargó bien» son estados distintos.
    #[test]
    fn sync_distingue_un_cambio_de_la_fuente_de_una_caida() {
        let cambio = Falla::new(Codigo::Api, "sancion: la fuente cambió: faltan las columnas RUC. Se conserva la foto anterior.", "Revisa.");
        assert_eq!(clasificar(Err(cambio)).0, "fuente_cambio");
        assert_eq!(clasificar(Err(Falla::new(Codigo::Network, "x: sin respuesta", "Revisa tu conexión."))).0, "sin_respuesta");
        assert_eq!(clasificar(Ok(Some(9))).0, "cargado");
        assert_eq!(clasificar(Err(Falla::new(Codigo::NotFound, "ordenes-2026-12: no existe", "Espera."))).0, "no_publicado");
    }

    #[test]
    fn el_manifiesto_tiene_la_version_del_programa() {
        let m: serde_json::Value = serde_json::from_str(include_str!("../../../server.json")).unwrap();
        assert_eq!(m["version"], env!("CARGO_PKG_VERSION"));
        assert!(m["description"].as_str().unwrap().chars().count() <= 100);
    }

    #[test]
    fn el_analizador_es_coherente_y_describe_lista_todo() {
        Cli::command().debug_assert();
        let v = describir(None).unwrap();
        assert_eq!(v["commands"].as_array().unwrap().len(), Cli::command().get_subcommands().count());
        assert!(describir(Some("nada")).is_err());
    }
}
