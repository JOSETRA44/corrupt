//! Cómo se ve cada pantalla.
use super::{App, Marco, Modo, vistas::{miles, Contenido}};
use ratatui::{layout::{Alignment, Constraint, Layout, Rect}, style::{Color, Modifier, Style}, text::{Line, Span},
    widgets::{Block, Borders, Cell, Clear, Paragraph, Row, Table, TableState, Wrap}, Frame};

const AYUDA: &str = "\
Enter  abrir lo elegido          Esc  volver a donde estabas
↑ ↓    moverse                   Re Pág / Av Pág  de 15 en 15
Tab    siguiente pestaña         i    ir al inicio
/      filtrar esta lista        b    buscar en todo
o      ordenar por otra columna  O    invertir el orden
>  <   página siguiente, anterior
m      anotar qué concluiste de un caso
e      guardar lo que ves (CSV o texto)
r      recargar                  q    salir

Una alerta es una pregunta, no una acusación. Antes de concluir,
lee las explicaciones inocentes y abre los documentos.";

/// Un CSV que Excel no interprete como fórmula.
pub fn csv(t: &str) -> String {
    let t = if t.starts_with(['=', '+', '@', '\t']) || (t.starts_with('-') && t.parse::<f64>().is_err()) { format!("'{t}") } else { t.to_owned() };
    if t.contains([',', '"', '\n', '\r']) { format!("\"{}\"", t.replace('"', "\"\"")) } else { t }
}

struct Tema(bool);
impl Tema {
    fn de(&self, c: Color) -> Style { if self.0 { Style::new().fg(c) } else { Style::new() } }
    fn tenue(&self) -> Style { if self.0 { Style::new().fg(Color::DarkGray) } else { Style::new() } }
    fn acento(&self) -> Style { self.de(Color::Cyan).add_modifier(Modifier::BOLD) }
}

pub fn pantalla(f: &mut Frame, a: &App) {
    let t = Tema(a.color);
    let Some(m) = a.pila.last() else { return };
    let ancho = usize::from(f.area().width).max(1);
    // Cada línea del resumen ocupa las que necesite, sin comerse la pantalla.
    let resumen = m.vista.as_ref().map_or(0, |v| v.resumen.iter().map(|l| (l.chars().count() + 12) / ancho + 1).sum::<usize>() as u16).min(f.area().height / 4);
    let pestanas = u16::from(m.vista.is_some());
    let [cabeza, res, pes, cuerpo, pie] = Layout::vertical([Constraint::Length(1), Constraint::Length(resumen), Constraint::Length(pestanas),
        Constraint::Min(3), Constraint::Length(1)]).areas(f.area());

    let camino = a.pila.iter().map(|m| m.vista.as_ref().map_or("…", |v| &v.titulo)).collect::<Vec<_>>();
    // Del camino se conserva el final, que es donde se está.
    let mut texto = camino.join(" › ");
    let cabe = usize::from(cabeza.width).saturating_sub(10);
    let largo = texto.chars().count();
    if largo > cabe { texto = format!("…{}", texto.chars().skip(largo - cabe + 1).collect::<String>()); }
    f.render_widget(Line::from(vec![Span::styled(" corrup  ", t.acento()), Span::raw(texto)]), cabeza);

    if let Some(v) = &m.vista {
        f.render_widget(Paragraph::new(v.resumen.iter().map(|l| Line::styled(format!(" {l}"), if l.starts_with('⚠') { t.de(Color::Yellow) } else { t.tenue() })).collect::<Vec<_>>()).wrap(Wrap { trim: false }), res);
        let mut s = vec![Span::raw(" ")];
        for (i, p) in v.pestanas.iter().enumerate() {
            s.push(Span::styled(format!(" {} ", p.nombre), if i == m.pestana { t.acento().add_modifier(Modifier::REVERSED) } else { Style::new() }));
            s.push(Span::raw(" "));
        }
        f.render_widget(Line::from(s), pes);
    }
    if let Some(e) = &m.falla {
        f.render_widget(Paragraph::new(vec![Line::styled(e.message.clone(), t.de(Color::Yellow)), Line::raw(""), Line::raw(e.hint.clone()), Line::raw(""), Line::styled("Esc vuelve, r reintenta", t.tenue())])
            .wrap(Wrap { trim: false }).block(Block::new().borders(Borders::ALL).title(" No se pudo ")), cuerpo);
    } else if m.vista.is_some() {
        contenido(f, m, cuerpo, &t);
    }
    pie_de_pagina(f, a, m, pie, &t);
    match &a.modo {
        Modo::Ayuda => cuadro(f, " Teclas ", AYUDA, 68, 16),
        Modo::Veredicto(r) => cuadro(f, " ¿Qué concluiste? ", &format!("{}\n\n1  En pie: la pregunta sigue abierta\n2  Explicada: hay una razón normal\n3  Dudosa: no alcanza para decidir\n\nEsc cancela. Queda solo en este equipo.", r.entidad), 62, 10),
        Modo::Confirmar(super::Destino::Analizar) => cuadro(f, " Volver a analizar ", "Reemplaza las alertas guardadas con las reglas de esta versión.\nPuede tardar un minuto o más. No toca los datos ni tus revisiones.\n\ns  sí      cualquier otra tecla  no", 70, 6),
        Modo::Confirmar(_) => cuadro(f, " Abrir documento ", "Si no hay copia local, se descarga del sitio oficial (10 a 60 s).\n\ns  sí      cualquier otra tecla  no", 70, 5),
        _ => {}
    }
}

fn contenido(f: &mut Frame, m: &Marco, area: Rect, t: &Tema) {
    match m.contenido() {
        Some(Contenido::Texto(x)) => f.render_widget(Paragraph::new(con_formato(x, t)).wrap(Wrap { trim: false }).scroll((m.desplaza, 0))
            .block(Block::new().borders(Borders::TOP).border_style(t.tenue())), area),
        Some(Contenido::Tabla { columnas, filas, .. }) => {
            let vis = m.visibles();
            let detalle = vis.get(m.fila).map(|&i| filas[i].detalle.as_str()).filter(|d| !d.is_empty());
            // En pantallas anchas el detalle va al lado; en las angostas, debajo.
            let (lista, lado) = match detalle {
                None => (area, None),
                Some(d) if area.width >= 110 => { let [a, b] = Layout::horizontal([Constraint::Fill(3), Constraint::Fill(2)]).areas(area); (a, Some((d, b, Borders::LEFT))) }
                Some(d) if area.height >= 14 => { let [a, b] = Layout::vertical([Constraint::Fill(3), Constraint::Fill(2)]).areas(area); (a, Some((d, b, Borders::TOP))) }
                Some(_) => (area, None),
            };
            let anchos: Vec<Constraint> = columnas.iter().map(|c| if c.ancho == 0 { Constraint::Min(16) } else { Constraint::Length(c.ancho) }).collect();
            let celda = |s: String, der: bool| Cell::from(Line::raw(s).alignment(if der { Alignment::Right } else { Alignment::Left }));
            let cabecera = Row::new(columnas.iter().enumerate().map(|(i, c)| celda(match m.orden {
                Some((x, baja)) if x == i => format!("{}{}", c.t, if baja { "↓" } else { "↑" }), _ => c.t.to_owned() }, c.derecha))).style(t.tenue().add_modifier(Modifier::BOLD));
            // Solo se arman las filas que caben alrededor de la elegida.
            let alto = usize::from(lista.height).max(1);
            let desde = m.fila.saturating_sub(alto);
            let filas = vis.iter().skip(desde).take(alto * 2).map(|&i| Row::new(columnas.iter().zip(&filas[i].celdas).map(|(c, x)| celda(x.t.clone(), c.derecha))));
            let mut estado = TableState::new().with_selected((!vis.is_empty()).then_some(m.fila - desde)).with_offset(m.fila.saturating_sub(alto / 2) - desde);
            f.render_stateful_widget(Table::new(filas, anchos).header(cabecera).row_highlight_style(Style::new().add_modifier(Modifier::REVERSED))
                .block(Block::new().borders(Borders::TOP).border_style(t.tenue())), lista, &mut estado);
            if vis.is_empty() {
                let r = Rect { y: lista.y + 2.min(lista.height.saturating_sub(1)), height: 1.min(lista.height), ..lista };
                f.render_widget(Line::styled(if m.filtro.is_empty() { "  Nada que mostrar. Puede faltar la fuente: no significa que todo esté bien." } else { "  Nada coincide con el filtro." }, t.tenue()), r);
            }
            if let Some((d, r, borde)) = lado {
                f.render_widget(Paragraph::new(con_formato(d, t)).wrap(Wrap { trim: false }).block(Block::new().borders(borde).border_style(t.tenue())), r);
            }
        }
        None => {}
    }
}

fn con_formato<'a>(x: &'a str, t: &Tema) -> Vec<Line<'a>> {
    x.lines().map(|l| match l.trim_start_matches('#') {
        r if r.len() < l.len() => Line::styled(r.trim_start(), t.acento()),
        r if r.ends_with(':') && !r.starts_with(['-', ' ']) => Line::styled(r, Style::new().add_modifier(Modifier::BOLD)),
        r => Line::raw(r),
    }).collect()
}

fn pie_de_pagina(f: &mut Frame, a: &App, m: &Marco, area: Rect, t: &Tema) {
    let entrada = |rotulo: &str, x: &str| Line::from(vec![Span::styled(format!(" {rotulo} "), t.acento()), Span::raw(format!("{x}▏"))]);
    let linea = match &a.modo {
        Modo::Filtro => entrada("Filtrar:", &m.filtro),
        Modo::Buscar(x) => entrada("Buscar en todo (nombre, objeto, código o RUC):", x),
        Modo::Nota(r) => entrada(&format!("{} · nota (opcional), Enter guarda:", r.veredicto.replace('_', " ")), &r.nota),
        _ if !a.mensaje.is_empty() => Line::styled(format!(" {}", a.mensaje), t.de(Color::Yellow)),
        _ if a.esperando.is_some() => Line::styled(format!(" {} {} s", if a.analizando { "Analizando…" } else { "Consultando…" }, a.esperando.map_or(0, |x| x.elapsed().as_secs())), t.de(Color::Yellow)),
        _ => {
            let mut s = String::from(" ");
            if let Some(Contenido::Tabla { paginas, filas, .. }) = m.contenido() {
                let n = m.visibles().len();
                s += &match paginas {
                    Some(p) if p.total > filas.len() as i64 => format!("{} de {} · página {} (> <)", miles(n as f64), miles(p.total as f64), p.actual),
                    _ => format!("{} filas", miles(n as f64)),
                };
                if !m.filtro.is_empty() { s += &format!(" · filtro «{}»", m.filtro); }
                s += "  │  ";
            }
            Line::styled(s + "Enter abrir · Esc volver · Tab pestaña · / filtrar · b buscar · m anotar · ? ayuda · q salir", t.tenue())
        }
    };
    f.render_widget(linea, area);
}

fn cuadro(f: &mut Frame, titulo: &str, x: &str, ancho: u16, alto: u16) {
    let a = f.area();
    let (w, h) = (ancho.min(a.width), (alto + 2).min(a.height));
    let r = Rect { x: (a.width - w) / 2, y: (a.height - h) / 2, width: w, height: h };
    f.render_widget(Clear, r);
    f.render_widget(Paragraph::new(x).wrap(Wrap { trim: false }).block(Block::new().borders(Borders::ALL).title(titulo.to_owned())), r);
}
