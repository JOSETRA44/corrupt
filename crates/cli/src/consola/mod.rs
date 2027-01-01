//! SPEC-0019: consola para investigar con el teclado. Las pantallas forman una pila: Enter entra, Esc vuelve a donde estabas.
//! Las consultas corren en otro hilo, así que la pantalla responde mientras DuckDB trabaja.
mod dibujo;
mod vistas;

use crate::{revisiones::Revision, servicio::Servicio};
use corrup_aplicacion::{Falla, Resultado};
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use std::{cmp::Ordering, sync::{mpsc::{channel, Receiver, Sender}, Arc}, time::{Duration, Instant}};
use vistas::{armar, limpio, Contenido, Destino, Vista};

/// Una pantalla de la pila. Recuerda dónde estaba la persona.
struct Marco {
    destino: Destino,
    vista: Option<Vista>,
    falla: Option<Falla>,
    pestana: usize,
    fila: usize,
    desplaza: u16,
    filtro: String,
    orden: Option<(usize, bool)>,
}

impl Marco {
    fn nuevo(destino: Destino) -> Self {
        Self { destino, vista: None, falla: None, pestana: 0, fila: 0, desplaza: 0, filtro: String::new(), orden: None }
    }

    fn contenido(&self) -> Option<&Contenido> {
        self.vista.as_ref().and_then(|v| v.pestanas.get(self.pestana)).map(|p| &p.contenido)
    }

    /// Índices de las filas que pasan el filtro, en el orden elegido.
    fn visibles(&self) -> Vec<usize> {
        let Some(Contenido::Tabla { filas, .. }) = self.contenido() else { return vec![] };
        let aguja = plano(&self.filtro);
        let mut v: Vec<usize> = (0..filas.len())
            .filter(|&i| aguja.is_empty() || filas[i].celdas.iter().any(|c| plano(&c.t).contains(&aguja))).collect();
        if let Some((c, baja)) = self.orden {
            v.sort_by(|&a, &b| {
                let (x, y) = (filas[a].celdas.get(c), filas[b].celdas.get(c));
                let o = match (x.and_then(|x| x.n), y.and_then(|y| y.n)) {
                    (Some(x), Some(y)) => x.total_cmp(&y),
                    // Lo que no tiene dato queda por debajo de cualquier número.
                    (Some(_), None) => Ordering::Greater,
                    (None, Some(_)) => Ordering::Less,
                    (None, None) => x.map(|x| plano(&x.t)).cmp(&y.map(|y| plano(&y.t))),
                };
                if baja { o.reverse() } else { o }
            });
        }
        v
    }

    fn elegida(&self) -> Option<&vistas::Renglon> {
        let i = *self.visibles().get(self.fila)?;
        match self.contenido()? { Contenido::Tabla { filas, .. } => filas.get(i), Contenido::Texto(_) => None }
    }

    fn mover(&mut self, pasos: isize) {
        match self.contenido() {
            Some(Contenido::Texto(t)) => {
                let fin = t.lines().count().saturating_sub(1).min(usize::from(u16::MAX)) as isize;
                self.desplaza = (self.desplaza as isize).saturating_add(pasos).clamp(0, fin) as u16;
            }
            Some(Contenido::Tabla { .. }) => {
                let n = self.visibles().len() as isize;
                self.fila = (self.fila as isize).saturating_add(pasos).clamp(0, (n - 1).max(0)) as usize;
            }
            None => {}
        }
    }

    fn a_pestana(&mut self, n: usize) {
        (self.pestana, self.fila, self.desplaza, self.orden) = (n, 0, 0, None);
        self.filtro.clear();
    }
}

/// Minúsculas y sin acentos, para que «junin» encuentre «Junín».
fn plano(t: &str) -> String {
    t.to_lowercase().chars().map(|c| match c { 'á' => 'a', 'é' => 'e', 'í' => 'i', 'ó' => 'o', 'ú' | 'ü' => 'u', 'ñ' => 'n', c => c }).collect()
}

enum Modo {
    Normal,
    Filtro,
    Buscar(String),
    /// Primero se elige el veredicto y luego se escribe la nota.
    Veredicto(Revision),
    Nota(Revision),
    Confirmar(Destino),
    Ayuda,
}

type Respuesta = (u64, Resultado<Vista>);

struct App {
    s: Arc<Servicio>,
    pila: Vec<Marco>,
    modo: Modo,
    mensaje: String,
    color: bool,
    envia: Sender<Respuesta>,
    recibe: Receiver<Respuesta>,
    /// Cada pedido tiene su número: una respuesta vieja, de una pantalla que ya se dejó, se descarta.
    pedido: u64,
    esperando: Option<Instant>,
    analizando: bool,
}

impl App {
    fn new(s: Servicio, color: bool) -> Self {
        let (envia, recibe) = channel();
        let mut a = Self { s: Arc::new(s), pila: vec![], modo: Modo::Normal, mensaje: String::new(), color, envia, recibe, pedido: 0, esperando: None, analizando: false };
        a.abrir(Destino::Inicio);
        a
    }

    fn marco(&mut self) -> &mut Marco { self.pila.last_mut().expect("la pila nunca queda vacía") }

    fn abrir(&mut self, d: Destino) {
        self.pila.push(Marco::nuevo(d));
        self.pedir();
    }

    fn pedir(&mut self) {
        self.pedido += 1;
        let (n, d, s, tx) = (self.pedido, self.marco().destino.clone(), self.s.clone(), self.envia.clone());
        self.esperando = Some(Instant::now());
        self.analizando = d == Destino::Analizar;
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| armar(&s, &d))).unwrap_or_else(|_| Err(Falla::interna("falló la consulta")));
            let _ = tx.send((n, r));
        });
    }

    /// Recoge lo que haya llegado. Devuelve si hay algo nuevo que dibujar.
    fn recoger(&mut self) -> bool {
        let mut hubo = false;
        while let Ok((n, r)) = self.recibe.try_recv() {
            if n != self.pedido { continue; }
            (self.esperando, self.analizando, hubo) = (None, false, true);
            let m = self.marco();
            match r {
                Ok(v) => {
                    m.pestana = m.pestana.min(v.pestanas.len().saturating_sub(1));
                    (m.vista, m.falla) = (Some(v), None);
                    m.mover(0);
                }
                Err(f) => m.falla = Some(f),
            }
        }
        hubo
    }

    fn volver(&mut self) {
        let m = self.marco();
        if !m.filtro.is_empty() {
            m.filtro.clear();
            m.fila = 0;
            return;
        }
        if self.pila.len() > 1 {
            let dejado = self.pila.pop().map(|m| m.destino);
            // Lo que se estaba pidiendo era de la pantalla que se dejó.
            self.pedido += 1;
            self.esperando = None;
            if dejado == Some(Destino::Analizar) { self.pila.iter_mut().for_each(|m| m.vista = None); }
            if self.marco().vista.is_none() { self.pedir(); }
        }
    }

    fn entrar(&mut self) {
        match self.marco().elegida().and_then(|r| r.destino.clone()) {
            Some(d @ (Destino::Documento(_) | Destino::Analizar)) => self.modo = Modo::Confirmar(d),
            Some(d) => self.abrir(d),
            None => {}
        }
    }

    fn cambiar_pagina(&mut self, pasos: i64) {
        let m = self.marco();
        let Some(Contenido::Tabla { paginas: Some(p), .. }) = m.contenido() else { return };
        let ultima = (p.total + i64::from(p.por_pagina) - 1) / i64::from(p.por_pagina.max(1));
        let nueva = i64::from(p.actual) + pasos;
        if nueva < 1 || nueva > ultima { return; }
        // Solo la primera pestaña se pagina: las demás son un resumen.
        if m.pestana != 0 {
            self.mensaje = "Esta lista es un resumen. Ábrela desde «¿Qué caso miro primero?» o afina el filtro.".into();
            return;
        }
        if let Some(d) = m.destino.en_pagina(nueva as u32) {
            (m.destino, m.fila) = (d, 0);
            self.pedir();
        }
    }

    fn revisar(&mut self, r: Revision) {
        match self.s.revisar(r) {
            Ok(r) => {
                self.mensaje = format!("Anotado: {}", r.veredicto.replace('_', " "));
                // Las pantallas de abajo también muestran la revisión.
                let n = self.pila.len();
                self.pila[..n - 1].iter_mut().for_each(|m| m.vista = None);
                self.pedir();
            }
            Err(f) => self.mensaje = f.message,
        }
    }

    fn exportar(&mut self) {
        let m = self.marco();
        let (Some(v), Some(c)) = (&m.vista, m.contenido()) else { return };
        let (ext, t) = match c {
            Contenido::Texto(t) => ("md", t.clone()),
            Contenido::Tabla { columnas, filas, .. } => {
                let linea = |c: Vec<String>| c.iter().map(|x| dibujo::csv(x)).collect::<Vec<_>>().join(",");
                let mut t = linea(columnas.iter().map(|c| c.t.to_owned()).collect()) + "\n";
                for i in m.visibles() {
                    t += &(linea(filas[i].celdas.iter().map(|c| c.n.map_or_else(|| c.t.clone(), |n| n.to_string())).collect()) + "\n");
                }
                ("csv", t)
            }
        };
        let nombre: String = plano(&format!("{} {}", v.titulo, v.pestanas[m.pestana].nombre)).chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
        let nombre = nombre.split('-').filter(|x| !x.is_empty()).collect::<Vec<_>>().join("-");
        let dir = self.s.rutas.base.join("exportados");
        let ruta = dir.join(format!("{}-{}.{ext}", nombre.chars().take(60).collect::<String>(), crate::salida::ahora().replace([':', '-'], "")));
        // El BOM hace que Excel lea bien los acentos.
        let r = std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&ruta, format!("{}{t}", if ext == "csv" { "\u{feff}" } else { "" })));
        self.mensaje = match r { Ok(()) => format!("Guardado en {}", ruta.display()), Err(e) => format!("No se pudo guardar: {e}") };
    }

    /// Devuelve `false` para salir.
    fn tecla(&mut self, k: KeyEvent) -> bool {
        if k.modifiers.contains(KeyModifiers::CONTROL) && k.code == KeyCode::Char('c') { return self.puede_salir(); }
        self.mensaje.clear();
        match std::mem::replace(&mut self.modo, Modo::Normal) {
            Modo::Ayuda => {}
            Modo::Confirmar(d) => if matches!(k.code, KeyCode::Char('s' | 'S') | KeyCode::Enter) { self.abrir(d) },
            Modo::Filtro => match k.code {
                KeyCode::Enter => {}
                KeyCode::Esc => { self.marco().filtro.clear(); self.marco().fila = 0; }
                c => {
                    editar(&mut self.marco().filtro, c);
                    self.marco().fila = 0;
                    self.modo = Modo::Filtro;
                }
            },
            Modo::Buscar(mut t) => match k.code {
                KeyCode::Enter if t.trim().chars().count() >= 3 => self.abrir(Destino::Buscar(limpio(&t))),
                KeyCode::Enter => { self.mensaje = "Escribe al menos 3 letras.".into(); self.modo = Modo::Buscar(t); }
                KeyCode::Esc => {}
                c => { editar(&mut t, c); self.modo = Modo::Buscar(t); }
            },
            Modo::Veredicto(mut r) => {
                let v = match k.code { KeyCode::Char('1') => "en_pie", KeyCode::Char('2') => "explicada", KeyCode::Char('3') => "dudosa", KeyCode::Esc => return true, _ => "" };
                if v.is_empty() { self.modo = Modo::Veredicto(r); } else { r.veredicto = v.into(); self.modo = Modo::Nota(r); }
            }
            Modo::Nota(mut r) => match k.code {
                KeyCode::Enter => self.revisar(r),
                KeyCode::Esc => self.mensaje = "No se anotó nada.".into(),
                c => { editar(&mut r.nota, c); self.modo = Modo::Nota(r); }
            },
            Modo::Normal => return self.tecla_normal(k.code),
        }
        true
    }

    /// Cortar un análisis no daña la base (cada regla es una transacción), pero dejaría reglas de dos versiones.
    fn puede_salir(&mut self) -> bool {
        if self.analizando { self.mensaje = "Espera: el análisis está escribiendo las alertas.".into(); }
        self.analizando
    }

    fn tecla_normal(&mut self, c: KeyCode) -> bool {
        if self.analizando {
            self.mensaje = "Espera: el análisis está escribiendo las alertas.".into();
            return true;
        }
        match c {
            KeyCode::Char('q') => return false,
            KeyCode::Enter | KeyCode::Right => self.entrar(),
            KeyCode::Esc | KeyCode::Left | KeyCode::Backspace => self.volver(),
            KeyCode::Up | KeyCode::Char('k') => self.marco().mover(-1),
            KeyCode::Down | KeyCode::Char('j') => self.marco().mover(1),
            KeyCode::PageUp => self.marco().mover(-15),
            KeyCode::PageDown | KeyCode::Char(' ') => self.marco().mover(15),
            KeyCode::Home | KeyCode::Char('g') => self.marco().mover(isize::MIN / 2),
            KeyCode::End | KeyCode::Char('G') => self.marco().mover(isize::MAX / 2),
            KeyCode::Tab | KeyCode::BackTab => {
                let m = self.marco();
                let n = m.vista.as_ref().map_or(1, |v| v.pestanas.len().max(1));
                m.a_pestana((m.pestana + if c == KeyCode::Tab { 1 } else { n - 1 }) % n);
            }
            KeyCode::Char('/') if matches!(self.marco().contenido(), Some(Contenido::Tabla { .. })) => self.modo = Modo::Filtro,
            KeyCode::Char('b') => self.modo = Modo::Buscar(String::new()),
            KeyCode::Char('o') => {
                let m = self.marco();
                let Some(Contenido::Tabla { columnas, .. }) = m.contenido() else { return true };
                let (n, antes) = (columnas.len(), m.orden);
                // De mayor a menor en cada columna; tras la última, el orden original.
                m.orden = match antes { None => Some((0, true)), Some((c, _)) if c + 1 < n => Some((c + 1, true)), Some(_) => None };
                m.fila = 0;
            }
            KeyCode::Char('O') => { let m = self.marco(); m.orden = m.orden.map(|(c, b)| (c, !b)); m.fila = 0; }
            KeyCode::Char('>' | 'n') => self.cambiar_pagina(1),
            KeyCode::Char('<' | 'p') => self.cambiar_pagina(-1),
            KeyCode::Char('m') => {
                let m = self.marco();
                let r = m.elegida().and_then(|r| r.revisable.clone()).or_else(|| m.vista.as_ref().and_then(|v| v.revisable.clone()));
                match r { Some(r) => self.modo = Modo::Veredicto(r), None => self.mensaje = "Aquí no hay un caso que anotar.".into() }
            }
            KeyCode::Char('e') => self.exportar(),
            KeyCode::Char('r') => self.pedir(),
            KeyCode::Char('i') => { self.pila.truncate(1); self.volver_a_inicio(); }
            KeyCode::Char('?') | KeyCode::F(1) => self.modo = Modo::Ayuda,
            _ => {}
        }
        true
    }

    fn volver_a_inicio(&mut self) {
        self.pedido += 1;
        self.esperando = None;
        if self.marco().vista.is_none() { self.pedir(); }
    }
}

fn editar(t: &mut String, c: KeyCode) {
    match c {
        KeyCode::Char(c) => t.push(c),
        KeyCode::Backspace => { t.pop(); }
        _ => {}
    }
}

pub fn abrir(s: Servicio, color: bool) -> Resultado<()> {
    // Sin datos, el error con su siguiente paso se lee mejor fuera de la pantalla completa.
    drop(s.db()?);
    let mut app = App::new(s, color);
    let mut t = ratatui::try_init().map_err(Falla::interna)?;
    let r = (|| -> std::io::Result<()> {
        let mut dibujar = true;
        loop {
            dibujar |= app.recoger() || app.esperando.is_some();
            if dibujar { t.draw(|f| dibujo::pantalla(f, &app))?; }
            dibujar = false;
            if event::poll(Duration::from_millis(100))? {
                match event::read()? {
                    // Windows avisa también al soltar la tecla.
                    Event::Key(k) if k.kind != KeyEventKind::Release => if !app.tecla(k) { return Ok(()); },
                    Event::Paste(x) => x.chars().for_each(|c| if !matches!(app.modo, Modo::Normal) { app.tecla(KeyCode::Char(c).into()); }),
                    _ => {}
                }
                dibujar = true;
            }
        }
    })();
    ratatui::restore();
    r.map_err(Falla::interna)
}

#[cfg(test)]
mod tests;
