//! Cliente HTTP prudente: se identifica, limita su ritmo por sitio, reanuda y no insiste ante bloqueos.
use corrup_aplicacion::resiliencia::{decidir, parece_desafio, Cortacircuito, Decision};
use corrup_aplicacion::{Codigo, Falla, Resultado};
use reqwest::{blocking::Client, header, StatusCode, Url};
use std::{
    collections::HashMap,
    fs::{self, File, OpenOptions},
    io::{self, Read},
    path::Path,
    sync::Mutex,
    thread::sleep,
    time::{Duration, Instant},
};

const PAUSA: Duration = Duration::from_millis(700);
const AGENTE: &str = concat!("corrup/", env!("CARGO_PKG_VERSION"), " (open-data research tool)");

#[derive(Default)]
struct Sitio {
    ultimo: Option<Instant>,
    corte: Cortacircuito,
}

pub struct Cliente {
    http: Client,
    sitios: Mutex<HashMap<String, Sitio>>,
}

impl Cliente {
    pub fn new() -> Resultado<Self> {
        let http = Client::builder()
            .user_agent(AGENTE)
            .connect_timeout(Duration::from_secs(15))
            .timeout(Duration::from_secs(900))
            .build()
            .map_err(Falla::interna)?;
        Ok(Self { http, sitios: Mutex::default() })
    }

    pub fn texto(&self, url: &str) -> Resultado<String> {
        let mut cuerpo = String::new();
        self.pedir(url, 0, &mut |r, _| r.read_to_string(&mut cuerpo).map(drop))?;
        Ok(cuerpo)
    }

    /// Descarga a `destino`. Un corte deja un `.part` que el siguiente intento continúa.
    pub fn descargar(&self, url: &str, destino: &Path) -> Resultado<()> {
        let parcial = destino.with_extension("part");
        if let Some(c) = destino.parent() {
            fs::create_dir_all(c).map_err(Falla::interna)?;
        }
        let mut hecho = 0;
        for _ in 0..3 {
            hecho = fs::metadata(&parcial).map_or(0, |m| m.len());
            let r = self.pedir(url, hecho, &mut |r, continua| {
                let mut f: File = OpenOptions::new()
                    .create(true).write(true).append(continua).truncate(!continua)
                    .open(&parcial)?;
                io::copy(r, &mut f).map(drop)
            });
            match r {
                Ok(()) => return fs::rename(&parcial, destino).map_err(Falla::interna),
                // Solo vale la pena repetir si el corte dejó algún avance.
                Err(e) if e.code == Codigo::Network
                    && fs::metadata(&parcial).map_or(0, |m| m.len()) > hecho => {}
                Err(e) => return Err(e),
            }
        }
        Err(Falla::new(
            Codigo::Network,
            format!("{url}: la conexión se cortó varias veces ({hecho} bytes guardados)"),
            "Repite el comando: continuará donde quedó.",
        ))
    }

    fn pedir(
        &self,
        url: &str,
        desde: u64,
        usar: &mut dyn FnMut(&mut dyn Read, bool) -> io::Result<()>,
    ) -> Resultado<()> {
        let u = Url::parse(url).map_err(|e| {
            Falla::new(Codigo::Usage, format!("URL inválida «{url}»: {e}"), "Usa una URL https completa.")
        })?;
        let sitio = u.host_str().unwrap_or_default().to_owned();
        for intento in 0.. {
            self.turno(&sitio)?;
            let mut p = self.http.get(u.clone());
            if desde > 0 {
                p = p.header(header::RANGE, format!("bytes={desde}-"));
            }
            let r = p.send();
            let estado = r.as_ref().ok().map(reqwest::blocking::Response::status);
            if let Ok(mut r) = r {
                if r.status().is_success() {
                    let continua = r.status() == StatusCode::PARTIAL_CONTENT;
                    let mut inicio = Vec::new();
                    let leido = (&mut r).take(4096).read_to_end(&mut inicio);
                    if leido.is_ok() && parece_desafio(&inicio) {
                        return Err(bloqueo(url, "pidió una verificación humana"));
                    }
                    let fin = leido
                        .and_then(|_| usar(&mut inicio.as_slice().chain(&mut r), continua));
                    self.anotar(&sitio, fin.is_ok());
                    return fin.map_err(|e| {
                        Falla::new(Codigo::Network, format!("{url}: descarga interrumpida: {e}"),
                            "Repite el comando: continuará donde quedó.")
                    });
                }
                if r.status() == StatusCode::RANGE_NOT_SATISFIABLE && desde > 0 {
                    // El parcial ya estaba completo.
                    return Ok(());
                }
                let espera = r.headers().get(header::RETRY_AFTER)
                    .and_then(|v| v.to_str().ok()).and_then(|v| v.parse().ok());
                match decidir(estado.map(|s| s.as_u16()), intento, espera) {
                    Decision::Reintentar(d) => { sleep(d); continue }
                    d => return Err(self.rendirse(url, &sitio, d, estado)),
                }
            }
            match decidir(None, intento, None) {
                Decision::Reintentar(d) => sleep(d),
                d => return Err(self.rendirse(url, &sitio, d, None)),
            }
        }
        unreachable!("el bucle siempre termina con una decisión")
    }

    /// Reserva el turno del sitio y espera fuera del candado, para no frenar a los demás sitios.
    fn turno(&self, sitio: &str) -> Resultado<()> {
        let espera = {
            let mut m = self.sitios.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let s = m.entry(sitio.to_owned()).or_default();
            if s.corte.abierto() {
                return Err(Falla::new(Codigo::Network, format!("{sitio}: en pausa tras varias fallas seguidas"),
                    "La fuente parece caída. Inténtalo más tarde; lo ya descargado sigue disponible."));
            }
            let ahora = Instant::now();
            let turno = s.ultimo.map_or(ahora, |t| (t + PAUSA).max(ahora));
            s.ultimo = Some(turno);
            turno - ahora
        };
        sleep(espera);
        Ok(())
    }

    fn anotar(&self, sitio: &str, exito: bool) {
        let mut m = self.sitios.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        m.entry(sitio.to_owned()).or_default().corte.registrar(exito);
    }

    fn rendirse(&self, url: &str, sitio: &str, d: Decision, estado: Option<StatusCode>) -> Falla {
        match d {
            Decision::Bloqueado => bloqueo(url, "rechazó al programa"),
            Decision::NoExiste => Falla::new(Codigo::NotFound, format!("{url}: no existe"),
                "Comprueba la fecha o el enlace; puede que aún no se haya publicado."),
            _ => {
                self.anotar(sitio, false);
                match estado {
                    Some(StatusCode::TOO_MANY_REQUESTS) => Falla::new(Codigo::RateLimit,
                        format!("{sitio}: demasiadas solicitudes"), "Espera unos minutos y repite."),
                    Some(s) => Falla::new(Codigo::Api, format!("{url}: respondió {s}"), "Inténtalo más tarde."),
                    None => Falla::new(Codigo::Network, format!("{sitio}: sin respuesta"),
                        "Revisa tu conexión; si otras páginas abren, la fuente está caída."),
                }
            }
        }
    }
}

fn bloqueo(url: &str, que: &str) -> Falla {
    Falla::new(
        Codigo::Auth,
        format!("{url}: el sitio {que}"),
        "Ábrelo en tu navegador, guarda el archivo y regístralo con: corrup documento <URL> --archivo <RUTA>",
    )
}
