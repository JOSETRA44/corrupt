//! Cliente HTTP prudente: se identifica, limita su ritmo por sitio, reanuda y no insiste ante bloqueos.
use corrup_aplicacion::resiliencia::{decidir, parece_desafio, pausa_del_sitio, Cortacircuito, Decision, PAUSA_MAXIMA};
use corrup_aplicacion::{Codigo, Falla, Resultado};
use reqwest::{blocking::Client, header, StatusCode, Url};
use std::{
    collections::HashMap,
    fs::{self, File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::Mutex,
    thread::sleep,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const PAUSA: Duration = Duration::from_millis(700);
/// Un turno compartido nunca está más adelante que esto: más allá, el reloj se atrasó o el archivo se dañó.
const ADELANTO_MAXIMO: Duration = Duration::from_secs(60);
/// Cuánto vale la cuenta de fallas que dejó otro proceso desde la última falla (DT-017). Dentro de un mismo
/// proceso la pausa dura, como antes, hasta que termina.
const VIGENCIA_FALLAS: Duration = Duration::from_secs(15 * 60);
const AGENTE: &str = concat!("corrup/", env!("CARGO_PKG_VERSION"), " (open-data research tool)");

#[derive(Default)]
struct Sitio {
    ultimo: Option<Instant>,
    corte: Cortacircuito,
    /// Hasta cuándo no se pide nada al sitio tras un rechazo, y por qué (DT-018).
    rechazo: Option<(Instant, String)>,
}

pub struct Cliente {
    http: Client,
    sitios: Mutex<HashMap<String, Sitio>>,
    /// Carpeta con un archivo de turnos por sitio, común a todos los procesos del equipo (DT-001).
    ritmo: Option<PathBuf>,
}

impl Cliente {
    pub fn new() -> Resultado<Self> {
        let http = Client::builder()
            .user_agent(AGENTE)
            .connect_timeout(Duration::from_secs(15))
            .timeout(Duration::from_secs(900))
            .build()
            .map_err(Falla::interna)?;
        Ok(Self { http, sitios: Mutex::default(), ritmo: None })
    }

    /// Cliente cuyo ritmo por sitio comparten todos los procesos que usen la misma `carpeta` (DT-001).
    pub fn compartido(carpeta: &Path) -> Resultado<Self> {
        fs::create_dir_all(carpeta).map_err(Falla::interna)?;
        Ok(Self { ritmo: Some(carpeta.to_path_buf()), ..Self::new()? })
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
                        if let Some(p) = pausa_del_sitio(None, true, None) { self.rechazar(&sitio, p, "pidió una verificación humana"); }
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
                    d => return Err(self.rendirse(url, &sitio, d, estado, espera)),
                }
            }
            match decidir(None, intento, None) {
                Decision::Reintentar(d) => sleep(d),
                d => return Err(self.rendirse(url, &sitio, d, None, None)),
            }
        }
        unreachable!("el bucle siempre termina con una decisión")
    }

    /// Reserva el turno del sitio y espera fuera del candado, para no frenar a los demás sitios.
    fn turno(&self, sitio: &str) -> Resultado<()> {
        sleep(self.espera(sitio)?);
        Ok(())
    }

    /// Reserva el próximo turno del sitio y dice cuánto falta para él. Separado de `turno` para que las pruebas
    /// comprueben la espera sin medir el reloj, que en un CI cargado varía con la E/S de los archivos del equipo.
    fn espera(&self, sitio: &str) -> Resultado<Duration> {
        let espera = {
            let mut m = self.sitios.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let s = m.entry(sitio.to_owned()).or_default();
            // DT-018: tras un rechazo, visto aquí o por otro proceso del equipo, no se pide nada al sitio.
            if let Some((hasta, motivo)) = s.rechazo.as_ref().filter(|(h, _)| *h > Instant::now()) {
                return Err(en_pausa(sitio, *hasta - Instant::now(), motivo));
            }
            if let Some((queda, motivo)) = self.ritmo.as_deref().and_then(|d| rechazo_del_equipo(d, sitio, None).ok().flatten()) {
                return Err(en_pausa(sitio, queda, &motivo));
            }
            // Basta con que esté abierto el propio o el del equipo: nadie insiste más que antes.
            let equipo = self.ritmo.as_deref().and_then(|d| fallas_del_equipo(d, sitio, None).ok()).unwrap_or(0);
            if s.corte.abierto() || equipo >= Cortacircuito::LIMITE {
                return Err(Falla::new(Codigo::Network, format!("{sitio}: en pausa tras varias fallas seguidas"),
                    "La fuente parece caída. Inténtalo más tarde (la pausa compartida vence 15 minutos después de la última falla de cualquier proceso); lo ya descargado sigue disponible."));
            }
            let ahora = Instant::now();
            let turno = s.ultimo.map_or(ahora, |t| (t + PAUSA).max(ahora));
            s.ultimo = Some(turno);
            let local = turno - ahora;
            // Con carpeta compartida manda el turno del equipo; si el archivo falla, al menos el de este proceso.
            self.ritmo.as_deref().and_then(|d| turno_del_equipo(d, sitio).ok()).map_or(local, |e| e.max(local))
        };
        Ok(espera)
    }

    fn anotar(&self, sitio: &str, exito: bool) {
        let mut m = self.sitios.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        m.entry(sitio.to_owned()).or_default().corte.registrar(exito);
        if let Some(d) = self.ritmo.as_deref() {
            let _ = fallas_del_equipo(d, sitio, Some(exito));
        }
    }

    /// DT-018: deja de pedir al sitio durante `pausa`, en este proceso y en los demás del equipo.
    fn rechazar(&self, sitio: &str, pausa: Duration, motivo: &str) {
        let mut m = self.sitios.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let s = m.entry(sitio.to_owned()).or_default();
        let hasta = Instant::now() + pausa;
        if s.rechazo.as_ref().is_none_or(|(h, _)| *h < hasta) {
            s.rechazo = Some((hasta, motivo.to_owned()));
        }
        if let Some(d) = self.ritmo.as_deref() {
            let _ = rechazo_del_equipo(d, sitio, Some((pausa, motivo)));
        }
    }

    fn rendirse(&self, url: &str, sitio: &str, d: Decision, estado: Option<StatusCode>, espera: Option<u64>) -> Falla {
        if let Some(p) = pausa_del_sitio(estado.map(|s| s.as_u16()), false, espera) {
            self.rechazar(sitio, p, &format!("respondió {}", estado.map_or(0, |s| s.as_u16())));
        }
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

fn en_pausa(sitio: &str, queda: Duration, motivo: &str) -> Falla {
    let minutos = queda.as_secs().div_ceil(60).max(1);
    Falla::new(if motivo.contains("429") { Codigo::RateLimit } else { Codigo::Auth },
        format!("{sitio}: en pausa {minutos} min más porque el sitio {motivo}"),
        "Ante un rechazo, corrup se detiene en ese sitio (Constitución IV.3). Mientras tanto, abre el documento en tu navegador y regístralo con: corrup documento <URL> --archivo <RUTA>")
}

/// Rechazo vigente del sitio para todo el equipo: cuánto queda y por qué. Con `nuevo`, lo anota antes, sin acortar
/// uno que dure más. El archivo guarda «hasta_ms motivo». Uno vencido, más allá de un día (reloj atrasado) o
/// ilegible no cuenta: entonces manda lo que vio este proceso.
fn rechazo_del_equipo(carpeta: &Path, sitio: &str, nuevo: Option<(Duration, &str)>) -> io::Result<Option<(Duration, String)>> {
    let (mut f, anotado) = abrir_bloqueado(carpeta, sitio, "rechazo")?;
    let ahora = ms_desde_1970();
    let tope = ahora.saturating_add((PAUSA_MAXIMA + ADELANTO_MAXIMO).as_millis() as u64);
    let vigente = anotado.trim().split_once(' ')
        .and_then(|(h, m)| h.parse::<u64>().ok().map(|h| (h, m.to_owned())))
        .filter(|(h, _)| *h > ahora && *h <= tope);
    let (hasta, motivo) = match (nuevo, vigente) {
        (Some((p, m)), v) => {
            let propio = ahora.saturating_add(p.as_millis() as u64);
            let (h, m) = match v { Some((h, m0)) if h >= propio => (h, m0), _ => (propio, m.to_owned()) };
            reescribir(&mut f, &format!("{h} {m}"))?;
            (h, m)
        }
        (None, Some(v)) => v,
        (None, None) => return Ok(None),
    };
    Ok(Some((Duration::from_millis(hasta - ahora), motivo)))
}

fn ms_desde_1970() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// Abre y bloquea el archivo `<sitio>.<tipo>` de la carpeta compartida y devuelve lo que tenía anotado.
/// El sistema operativo suelta el bloqueo al cerrar el archivo o si el proceso muere.
fn abrir_bloqueado(carpeta: &Path, sitio: &str, tipo: &str) -> io::Result<(File, String)> {
    let nombre: String = sitio.chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' }).collect();
    let mut f = OpenOptions::new().create(true).truncate(false).read(true).write(true)
        .open(carpeta.join(format!("{nombre}.{tipo}")))?;
    f.lock()?;
    let mut anotado = String::new();
    f.read_to_string(&mut anotado)?;
    Ok((f, anotado))
}

fn reescribir(f: &mut File, texto: &str) -> io::Result<()> {
    f.seek(SeekFrom::Start(0))?;
    f.write_all(texto.as_bytes())?;
    f.set_len(texto.len() as u64)
}

/// Fallas seguidas del sitio en todo el equipo; con `cambio`, anota antes un éxito (vuelve a cero) o una falla.
/// El archivo guarda «fallas hora_de_la_última» (milisegundos desde 1970). Una cuenta vencida, con hora del futuro
/// lejano (reloj atrasado) o ilegible vale cero: entonces manda el cortacircuito del proceso, como antes de DT-017.
fn fallas_del_equipo(carpeta: &Path, sitio: &str, cambio: Option<bool>) -> io::Result<u32> {
    let (mut f, anotado) = abrir_bloqueado(carpeta, sitio, "fallas")?;
    let ahora = ms_desde_1970();
    let (vigencia, tope) = (VIGENCIA_FALLAS.as_millis() as u64, ADELANTO_MAXIMO.as_millis() as u64);
    let mut partes = anotado.split_whitespace().map(str::parse::<u64>);
    let actual = match (partes.next(), partes.next(), partes.next()) {
        (Some(Ok(n)), Some(Ok(t)), None) if t <= ahora.saturating_add(tope) && ahora.saturating_sub(t) <= vigencia =>
            u32::try_from(n).unwrap_or(u32::MAX),
        _ => 0,
    };
    let Some(exito) = cambio else { return Ok(actual) };
    let nuevo = if exito { 0 } else { actual.saturating_add(1) };
    reescribir(&mut f, &format!("{nuevo} {ahora}"))?;
    Ok(nuevo)
}

/// Reserva el siguiente turno del sitio para todo el equipo y devuelve cuánto esperar.
/// El archivo guarda el último turno reservado (milisegundos desde 1970).
fn turno_del_equipo(carpeta: &Path, sitio: &str) -> io::Result<Duration> {
    let (mut f, anotado) = abrir_bloqueado(carpeta, sitio, "turno")?;
    let (ahora, pausa, tope) = (ms_desde_1970(), PAUSA.as_millis() as u64, ADELANTO_MAXIMO.as_millis() as u64);
    let previo = anotado.trim().parse::<u64>().ok().filter(|&t| t <= ahora.saturating_add(tope));
    let turno = previo.map_or(ahora, |t| t.saturating_add(pausa).max(ahora));
    reescribir(&mut f, &turno.to_string())?;
    Ok(Duration::from_millis(turno - ahora))
}

fn bloqueo(url: &str, que: &str) -> Falla {
    Falla::new(
        Codigo::Auth,
        format!("{url}: el sitio {que}"),
        "Ábrelo en tu navegador, guarda el archivo y regístralo con: corrup documento <URL> --archivo <RUTA>",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{process::Command, time::{SystemTime, UNIX_EPOCH}};

    const SITIO: &str = "sitio.prueba";
    const HOLGURA: Duration = Duration::from_millis(60);

    fn ms() -> u128 {
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()
    }

    /// Otro proceso: lo lanzan las pruebas de abajo con el propio binario de pruebas. Sin la variable, no hace nada.
    #[test]
    fn proceso_hijo() {
        let Some(dir) = std::env::var_os("CORRUP_PRUEBA_RITMO") else { return };
        // Sin carpeta compartida, como antes de DT-001: cada proceso lleva su propio ritmo.
        let c = if std::env::var_os("CORRUP_PRUEBA_RITMO_SOLO").is_some() { Cliente::new() } else { Cliente::compartido(Path::new(&dir)) }.unwrap();
        if let Some(n) = std::env::var("CORRUP_PRUEBA_FALLAS").ok().and_then(|n| n.parse::<u32>().ok()) {
            // DT-017: este proceso ve `n` fallas seguidas y dice si aún pediría otra vez al sitio.
            (0..n).for_each(|_| c.anotar(SITIO, false));
            println!("{}", if c.turno(SITIO).is_ok() { "SIGUE" } else { "ABIERTO" });
            return;
        }
        if std::env::var_os("CORRUP_PRUEBA_RECHAZO").is_some() {
            // DT-018: este proceso recibe un rechazo del sitio y termina.
            c.rechazar(SITIO, Duration::from_secs(3600), "respondió 403");
            return;
        }
        if std::env::var_os("CORRUP_PRUEBA_RECHAZO_MUERE").is_some() {
            let f = OpenOptions::new().create(true).truncate(false).read(true).write(true)
                .open(Path::new(&dir).join(format!("{SITIO}.rechazo"))).unwrap();
            f.lock().unwrap();
            std::process::exit(3);
        }
        if std::env::var_os("CORRUP_PRUEBA_FALLAS_MUERE").is_some() {
            // Muere con el archivo de fallas bloqueado.
            let f = OpenOptions::new().create(true).truncate(false).read(true).write(true)
                .open(Path::new(&dir).join(format!("{SITIO}.fallas"))).unwrap();
            f.lock().unwrap();
            std::process::exit(3);
        }
        if std::env::var_os("CORRUP_PRUEBA_RITMO_MUERE").is_some() {
            // Muere con el archivo de turnos bloqueado, sin soltarlo a mano.
            let mut f = OpenOptions::new().create(true).truncate(false).read(true).write(true)
                .open(Path::new(&dir).join(format!("{SITIO}.turno"))).unwrap();
            f.lock().unwrap();
            io::Write::write_all(&mut f, ms().to_string().as_bytes()).unwrap();
            std::process::exit(3);
        }
        for _ in 0..4 {
            c.turno(SITIO).unwrap();
            println!("TURNO {}", ms());
        }
    }

    fn hijos(dir: &Path, n: usize, muere: bool) -> Vec<std::process::Child> {
        hijos_con(dir, n, muere, false)
    }

    fn hijos_con(dir: &Path, n: usize, muere: bool, solo: bool) -> Vec<std::process::Child> {
        (0..n).map(|_| {
            let mut c = Command::new(std::env::current_exe().unwrap());
            c.args(["--exact", "http::tests::proceso_hijo", "--nocapture", "--test-threads=1"])
                .env("CORRUP_PRUEBA_RITMO", dir).stdout(std::process::Stdio::piped());
            if muere { c.env("CORRUP_PRUEBA_RITMO_MUERE", "1"); }
            if solo { c.env("CORRUP_PRUEBA_RITMO_SOLO", "1"); }
            c.spawn().unwrap()
        }).collect()
    }

    /// Turnos de dos procesos lanzados a la vez, ordenados; y la menor separación entre dos seguidos.
    fn turnos_de_dos(solo: bool) -> (Vec<u128>, u128) {
        let dir = tempfile::tempdir().unwrap();
        let mut turnos: Vec<u128> = hijos_con(dir.path(), 2, false, solo).into_iter().flat_map(|h| {
            let salida = h.wait_with_output().unwrap();
            assert!(salida.status.success(), "un proceso hijo falló");
            String::from_utf8_lossy(&salida.stdout).lines()
                // libtest escribe «test … ...» sin salto de línea antes de la primera: se busca dentro de la línea.
                .filter_map(|l| l.split_once("TURNO ").and_then(|(_, t)| t.trim().parse().ok())).collect::<Vec<u128>>()
        }).collect();
        assert_eq!(turnos.len(), 8, "cada hijo pide cuatro turnos");
        turnos.sort_unstable();
        let minimo = turnos.windows(2).map(|w| w[1] - w[0]).min().unwrap();
        (turnos, minimo)
    }

    /// DT-001: dos procesos a la vez contra el mismo sitio no pueden ir más rápido que uno solo.
    #[test]
    fn dos_procesos_comparten_el_ritmo() {
        let (turnos, minimo) = turnos_de_dos(false);
        assert!(minimo + HOLGURA.as_millis() >= PAUSA.as_millis(),
            "entre dos solicitudes al mismo sitio pasaron {minimo} ms; el mínimo es {} ms: {turnos:?}", PAUSA.as_millis());
    }

    /// Un solo proceso se comporta como antes: el primer turno es inmediato y los siguientes, cada PAUSA.
    #[test]
    fn un_proceso_respeta_la_pausa() {
        let dir = tempfile::tempdir().unwrap();
        let c = Cliente::compartido(dir.path()).unwrap();
        // Sin reloj: el primer turno de un sitio no espera nada. Medirlo con el reloj falló dos veces en el CI de Windows
        // (ejecuciones 53060326149 y 53129766536), donde abrir los archivos del equipo llegó a tardar 1 s.
        assert_eq!(c.espera(SITIO).unwrap(), Duration::ZERO, "el primer turno no espera");
        let mut antes = Instant::now();
        for _ in 0..2 {
            c.turno(SITIO).unwrap();
            assert!(antes.elapsed() + HOLGURA >= PAUSA, "dos turnos seguidos sin pausa");
            antes = Instant::now();
        }
        assert_eq!(c.espera("otro.sitio").unwrap(), Duration::ZERO, "cada sitio lleva su propio ritmo");
    }

    /// Un proceso que muere a mitad de un turno no deja el equipo bloqueado.
    #[test]
    fn un_proceso_muerto_no_bloquea_el_equipo() {
        let dir = tempfile::tempdir().unwrap();
        for h in hijos(dir.path(), 1, true) {
            assert_eq!(h.wait_with_output().unwrap().status.code(), Some(3));
        }
        let c = Cliente::compartido(dir.path()).unwrap();
        let inicio = Instant::now();
        c.turno(SITIO).unwrap();
        assert!(inicio.elapsed() < PAUSA + Duration::from_millis(500), "esperó {:?}", inicio.elapsed());
    }

    /// Un turno anotado muy en el futuro (reloj atrasado después, o archivo dañado) no frena al equipo.
    #[test]
    fn un_reloj_atrasado_o_un_archivo_danado_no_bloquean() {
        let dir = tempfile::tempdir().unwrap();
        let c = Cliente::compartido(dir.path()).unwrap();
        for contenido in [(ms() + 3_600_000).to_string(), "basura".to_owned()] {
            fs::write(dir.path().join(format!("{SITIO}.turno")), contenido).unwrap();
            let inicio = Instant::now();
            c.turno(SITIO).unwrap();
            assert!(inicio.elapsed() < Duration::from_secs(2), "esperó {:?}", inicio.elapsed());
            std::thread::sleep(PAUSA);
        }
    }

    /// Control de la prueba anterior: sin carpeta compartida (como antes de DT-001), dos procesos a la vez sí piden
    /// más rápido que la pausa. Si la medida no viera este choque, `dos_procesos_comparten_el_ritmo` no probaría nada.
    #[test]
    fn sin_carpeta_compartida_dos_procesos_si_chocan() {
        let (turnos, minimo) = turnos_de_dos(true);
        assert!(minimo + HOLGURA.as_millis() < PAUSA.as_millis(), "sin compartir, los turnos debían chocar: {turnos:?}");
    }

    /// DT-017: un proceso hijo que ve `fallas` fallas seguidas; devuelve «SIGUE» o «ABIERTO».
    fn fallas_en_hijo(dir: &Path, fallas: u32, solo: bool) -> &'static str {
        let mut c = Command::new(std::env::current_exe().unwrap());
        c.args(["--exact", "http::tests::proceso_hijo", "--nocapture", "--test-threads=1"])
            .env("CORRUP_PRUEBA_RITMO", dir).env("CORRUP_PRUEBA_FALLAS", fallas.to_string())
            .stdout(std::process::Stdio::piped());
        if solo { c.env("CORRUP_PRUEBA_RITMO_SOLO", "1"); }
        let salida = c.output().unwrap();
        assert!(salida.status.success(), "un proceso hijo falló");
        let texto = String::from_utf8_lossy(&salida.stdout);
        match (texto.contains("ABIERTO"), texto.contains("SIGUE")) {
            (true, false) => "ABIERTO",
            (false, true) => "SIGUE",
            _ => panic!("salida inesperada del hijo: {texto}"),
        }
    }

    fn anotar_fallas(dir: &Path, contenido: &str) {
        fs::write(dir.join(format!("{SITIO}.fallas")), contenido).unwrap();
    }

    /// DT-017: si un proceso vio dos fallas y otro ve la tercera, el sitio queda en pausa para todo el equipo.
    #[test]
    fn dos_procesos_comparten_el_cortacircuito() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(fallas_en_hijo(dir.path(), 2, false), "SIGUE", "con dos fallas aún se pide, como antes");
        assert_eq!(fallas_en_hijo(dir.path(), 1, false), "ABIERTO", "la tercera falla del equipo debe pausar el sitio");
    }

    /// Control de la prueba anterior: sin carpeta compartida (como antes de DT-017), el segundo proceso sigue pidiendo.
    #[test]
    fn sin_carpeta_compartida_el_cortacircuito_no_se_comparte() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(fallas_en_hijo(dir.path(), 2, true), "SIGUE");
        assert_eq!(fallas_en_hijo(dir.path(), 1, true), "SIGUE", "sin compartir, el segundo proceso no ve las fallas del primero");
    }

    /// Un solo proceso abre su cortacircuito como antes: a la tercera falla seguida, y un éxito lo cierra.
    #[test]
    fn un_proceso_abre_su_cortacircuito_como_antes() {
        let dir = tempfile::tempdir().unwrap();
        for c in [Cliente::new().unwrap(), Cliente::compartido(dir.path()).unwrap()] {
            c.anotar(SITIO, false);
            c.anotar(SITIO, false);
            assert!(c.turno(SITIO).is_ok(), "dos fallas no bastan");
            c.anotar(SITIO, false);
            assert!(c.turno(SITIO).is_err(), "tres fallas seguidas pausan el sitio");
            assert!(c.turno("otro.sitio").is_ok(), "cada sitio lleva su propia cuenta");
        }
        let c = Cliente::compartido(dir.path()).unwrap();
        c.anotar("tercero", false);
        c.anotar("tercero", true);
        c.anotar("tercero", false);
        c.anotar("tercero", false);
        assert!(c.turno("tercero").is_ok(), "un éxito reinicia la cuenta");
    }

    /// Lo que anotó otro proceso vale mientras es reciente; vencido, del futuro lejano o dañado, no frena a nadie.
    #[test]
    fn el_cortacircuito_compartido_caduca_y_no_cree_un_archivo_danado() {
        let dir = tempfile::tempdir().unwrap();
        let ahora = ms();
        anotar_fallas(dir.path(), &format!("3 {ahora}"));
        assert!(Cliente::compartido(dir.path()).unwrap().turno(SITIO).is_err(), "tres fallas recientes de otro proceso pausan el sitio");
        for contenido in [format!("3 {}", ahora - 16 * 60_000), format!("3 {}", ahora + 3_600_000), "basura".to_owned()] {
            anotar_fallas(dir.path(), &contenido);
            assert!(Cliente::compartido(dir.path()).unwrap().turno(SITIO).is_ok(), "«{contenido}» no debía pausar el sitio");
        }
    }

    /// Un proceso que muere con el archivo de fallas bloqueado no deja al equipo esperando.
    #[test]
    fn un_proceso_muerto_no_bloquea_el_cortacircuito() {
        let dir = tempfile::tempdir().unwrap();
        let mut c = Command::new(std::env::current_exe().unwrap());
        c.args(["--exact", "http::tests::proceso_hijo", "--nocapture", "--test-threads=1"])
            .env("CORRUP_PRUEBA_RITMO", dir.path()).env("CORRUP_PRUEBA_FALLAS_MUERE", "1");
        assert_eq!(c.output().unwrap().status.code(), Some(3));
        let cliente = Cliente::compartido(dir.path()).unwrap();
        let inicio = Instant::now();
        cliente.anotar(SITIO, false);
        assert!(cliente.turno(SITIO).is_ok());
        assert!(inicio.elapsed() < Duration::from_secs(2), "esperó {:?}", inicio.elapsed());
    }

    fn hijo_con(dir: &Path, variable: &str, solo: bool) -> std::process::Output {
        let mut c = Command::new(std::env::current_exe().unwrap());
        c.args(["--exact", "http::tests::proceso_hijo", "--nocapture", "--test-threads=1"])
            .env("CORRUP_PRUEBA_RITMO", dir).env(variable, "1");
        if solo { c.env("CORRUP_PRUEBA_RITMO_SOLO", "1"); }
        c.output().unwrap()
    }

    /// DT-018: un rechazo que vio otro proceso pausa el sitio para este, y el mensaje dice por qué y cuánto dura.
    #[test]
    fn un_rechazo_pausa_el_sitio_para_todo_el_equipo() {
        let dir = tempfile::tempdir().unwrap();
        assert!(hijo_con(dir.path(), "CORRUP_PRUEBA_RECHAZO", false).status.success());
        let e = Cliente::compartido(dir.path()).unwrap().turno(SITIO).expect_err("el sitio debía quedar en pausa");
        assert!(e.message.contains("403") && e.message.contains("min"), "el mensaje debe decir por qué y cuánto: {}", e.message);
        assert!(Cliente::compartido(dir.path()).unwrap().turno("otro.sitio").is_ok(), "la pausa es de ese sitio");
    }

    /// Control de la prueba anterior: sin carpeta compartida, el rechazo que vio otro proceso no llega a este.
    #[test]
    fn sin_carpeta_compartida_el_rechazo_no_se_comparte() {
        let dir = tempfile::tempdir().unwrap();
        assert!(hijo_con(dir.path(), "CORRUP_PRUEBA_RECHAZO", true).status.success());
        assert!(Cliente::compartido(dir.path()).unwrap().turno(SITIO).is_ok());
    }

    /// Un rechazo vencido, del futuro lejano o ilegible no pausa a nadie; un proceso muerto no deja el archivo tomado.
    #[test]
    fn un_rechazo_vencido_danado_o_huerfano_no_bloquea() {
        let dir = tempfile::tempdir().unwrap();
        let ahora = ms();
        for contenido in [format!("{} 403", ahora - 1000), format!("{} 403", ahora + 30 * 3_600_000), "basura".to_owned()] {
            fs::write(dir.path().join(format!("{SITIO}.rechazo")), &contenido).unwrap();
            assert!(Cliente::compartido(dir.path()).unwrap().turno(SITIO).is_ok(), "«{contenido}» no debía pausar el sitio");
        }
        assert_eq!(hijo_con(dir.path(), "CORRUP_PRUEBA_RECHAZO_MUERE", false).status.code(), Some(3));
        let inicio = Instant::now();
        assert!(Cliente::compartido(dir.path()).unwrap().turno(SITIO).is_ok());
        assert!(inicio.elapsed() < Duration::from_secs(2), "esperó {:?}", inicio.elapsed());
    }

    /// Un servidor HTTP falso en 127.0.0.1 (sin red) que responde siempre lo mismo y cuenta las solicitudes.
    fn servidor(respuesta: &'static str) -> (String, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
        use std::{io::{BufRead, BufReader}, net::TcpListener, sync::{atomic::{AtomicUsize, Ordering}, Arc}};
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        let n = Arc::new(AtomicUsize::new(0));
        let cuenta = n.clone();
        std::thread::spawn(move || for c in l.incoming().flatten() {
            let mut r = BufReader::new(c);
            let mut linea = String::new();
            while r.read_line(&mut linea).is_ok_and(|x| x > 2) { linea.clear(); }
            cuenta.fetch_add(1, Ordering::SeqCst);
            let _ = io::Write::write_all(r.get_mut(), respuesta.as_bytes());
        });
        (base, n)
    }

    /// DT-018 por la vía real de descarga: tras un rechazo del sitio, `corrup` no le pide nada más; tras un 404, sí.
    #[test]
    fn tras_un_rechazo_no_se_pide_otra_url_del_sitio() {
        use std::sync::atomic::Ordering;
        let casos = [
            ("HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n", 1),
            ("HTTP/1.1 200 OK\r\nContent-Length: 44\r\nConnection: close\r\n\r\n<html><title>Just a moment...</title></html>", 1),
            ("HTTP/1.1 429 Too Many Requests\r\nRetry-After: 0\r\nContent-Length: 0\r\nConnection: close\r\n\r\n", 4),
            ("HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n", 2),
        ];
        for (respuesta, esperadas) in casos {
            let dir = tempfile::tempdir().unwrap();
            let (base, n) = servidor(respuesta);
            let c = Cliente::compartido(dir.path()).unwrap();
            assert!(c.texto(&format!("{base}/uno")).is_err());
            assert!(c.texto(&format!("{base}/otro")).is_err());
            assert_eq!(n.load(Ordering::SeqCst), esperadas, "solicitudes al sitio con «{}»", respuesta.lines().next().unwrap());
            if esperadas < 4 || respuesta.contains("429") {
                let otro = Cliente::compartido(dir.path()).unwrap();
                let antes = n.load(Ordering::SeqCst);
                let _ = otro.texto(&format!("{base}/tercero"));
                let pausa = !respuesta.contains("404");
                assert_eq!(n.load(Ordering::SeqCst) == antes, pausa, "otro proceso del equipo con «{}»", respuesta.lines().next().unwrap());
            }
        }
    }

    /// DT-018: el criterio de qué respuesta pausa todo el sitio y por cuánto (`resiliencia::pausa_del_sitio`).
    #[test]
    fn un_rechazo_pausa_el_sitio_y_un_404_no() {
        let h = |x: u64| Some(Duration::from_secs(x * 3600));
        let m = |x: u64| Some(Duration::from_secs(x * 60));
        assert_eq!(pausa_del_sitio(Some(403), false, None), h(6));
        assert_eq!(pausa_del_sitio(Some(401), false, None), h(6));
        assert_eq!(pausa_del_sitio(None, true, None), h(6), "una página de verificación humana es un rechazo");
        assert_eq!(pausa_del_sitio(Some(429), false, None), h(1));
        assert_eq!(pausa_del_sitio(Some(429), false, Some(0)), m(15), "nunca menos de 15 minutos");
        assert_eq!(pausa_del_sitio(Some(429), false, Some(7200)), h(2), "lo que pida el sitio");
        assert_eq!(pausa_del_sitio(Some(429), false, Some(999_999_999)), h(24), "nunca más de un día");
        for e in [Some(404), Some(410), Some(500), Some(503), Some(200), None] {
            assert_eq!(pausa_del_sitio(e, false, None), None, "{e:?} no habla del sitio");
        }
    }
}
