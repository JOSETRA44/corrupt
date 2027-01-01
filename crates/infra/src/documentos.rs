//! Documentos del expediente: copia local con huella y texto por página.
use crate::{doc, hex, imagen, ocr, Cliente, Rutas};
use corrup_aplicacion::{Codigo, Falla, Resultado};
use pdfium_render::prelude::{PdfBitmapFormat, PdfDocument, PdfRenderConfig, Pdfium, PdfiumError};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fs, io::Read, path::{Path, PathBuf}, time::{SystemTime, UNIX_EPOCH}};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lectura {
    pub url: String,
    pub sha256: String,
    /// Segundos desde 1970 (UTC).
    pub obtenido: u64,
    /// `descarga` o `navegador` (archivo aportado por el usuario).
    pub via: String,
    pub archivo: PathBuf,
    /// `texto`, `parcial` (hay páginas sin texto), `escaneado` (requiere OCR) o `no_pdf` (ni PDF, ni DOCX, ni DOC legibles).
    pub estado: String,
    pub paginas: Vec<Pagina>,
    /// Archivos del ZIP que no se pudieron leer: deben declararse, no ignorarse.
    pub omitidos: Vec<String>,
    /// Versión del lector: si mejora, la copia local se vuelve a leer sin descargarla.
    #[serde(default)]
    pub lector: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pagina {
    /// Nombre dentro del ZIP; vacío si el documento es un PDF suelto.
    pub archivo: String,
    pub pagina: usize,
    pub texto: String,
    /// El texto se reconoció de una imagen: puede tener errores, sobre todo en cifras.
    #[serde(default)]
    pub ocr: bool,
}

/// 3: lee DOCX; 4: lee DOC de Word 97-2003; 5: OCR de las imágenes de un DOCX (DT-006). Las copias guardadas con un
/// lector anterior se releen sin descargarlas.
const LECTOR: u32 = 6;
/// Tope por documento: a unas pocas páginas por segundo, más haría esperar demasiado.
const MAX_OCR: usize = 300;
/// 200 puntos por pulgada bastan para letra de expediente.
const ESCALA_OCR: f32 = 200.0 / 72.0;
const MAX_LADO: f32 = 4000.0;

const MAX_ARCHIVOS: usize = 60;
const MAX_BYTES: u64 = 150 << 20;
/// Tope del texto XML de un DOCX ya descomprimido: protege de una bomba de compresión.
const MAX_XML: u64 = 20 << 20;
/// Tope por imagen de un DOCX, antes de decodificarla.
const MAX_IMAGEN: u64 = 20 << 20;
/// Con menos letras, la página es una imagen o solo tiene un sello.
const MINIMO_LETRAS: usize = 40;

pub struct Documentos<'a> {
    pub http: &'a Cliente,
    pub rutas: &'a Rutas,
}

impl Documentos<'_> {
    pub fn leer(&self, url: &str, aportado: Option<&Path>, refrescar: bool) -> Resultado<Lectura> {
        let clave = &hex(&Sha256::digest(url.as_bytes()))[..24];
        let ficha = self.rutas.documentos().join(format!("{clave}.json"));
        if aportado.is_none() && !refrescar
            && let Some(l) = fs::read(&ficha).ok().and_then(|b| serde_json::from_slice(&b).ok()) {
            return self.al_dia(l, &ficha);
        }
        let bytes = match aportado {
            Some(p) => fs::read(p).map_err(|e| Falla::new(Codigo::NotFound, format!("{}: {e}", p.display()), "Revisa la ruta del archivo."))?,
            None => {
                let tmp = self.rutas.documentos().join(format!("{clave}.tmp"));
                self.http.descargar(url, &tmp)?;
                let b = fs::read(&tmp).map_err(Falla::interna)?;
                fs::remove_file(&tmp).map_err(Falla::interna)?;
                b
            }
        };
        let sha256 = hex(&Sha256::digest(&bytes));
        let extension = if bytes.starts_with(b"%PDF") { "pdf" } else if es_docx(&bytes) { "docx" }
            else if bytes.starts_with(b"PK\x03\x04") { "zip" } else if doc::es_doc(&bytes) { "doc" } else { "bin" };
        // El nombre es la huella: una versión nueva nunca pisa a la anterior.
        let archivo = self.rutas.documentos().join(format!("{sha256}.{extension}"));
        if !archivo.exists() {
            fs::write(&archivo, &bytes).map_err(Falla::interna)?;
        }
        let (estado, paginas, omitidos) = interpretar(&bytes)?;
        let l = Lectura {
            url: url.into(), sha256, archivo, estado: estado.into(), paginas, omitidos, lector: LECTOR,
            obtenido: SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()),
            via: if aportado.is_some() { "navegador" } else { "descarga" }.into(),
        };
        fs::write(&ficha, serde_json::to_vec(&l).map_err(Falla::interna)?).map_err(Falla::interna)?;
        Ok(l)
    }

    fn al_dia(&self, mut l: Lectura, ficha: &Path) -> Resultado<Lectura> {
        if l.lector >= LECTOR || l.estado == "texto" { return Ok(l); }
        // Sin la copia se devuelve lo que había; `--refresh` la vuelve a bajar.
        let Ok(bytes) = fs::read(&l.archivo) else { return Ok(l) };
        let (estado, paginas, omitidos) = interpretar(&bytes)?;
        l = Lectura { estado: estado.into(), paginas, omitidos, lector: LECTOR, ..l };
        fs::write(ficha, serde_json::to_vec(&l).map_err(Falla::interna)?).map_err(Falla::interna)?;
        Ok(l)
    }
}

fn interpretar(bytes: &[u8]) -> Resultado<(&'static str, Vec<Pagina>, Vec<String>)> {
    let mut cupo = MAX_OCR;
    let (paginas, omitidos) = if bytes.starts_with(b"%PDF") {
        (texto(bytes, "", &mut cupo)?, vec![])
    } else if es_docx(bytes) {
        // Un DOCX dañado es un problema de ese documento: se declara, no se trata como fallo de la corrida.
        match del_docx(bytes, "", &mut cupo) {
            Ok(p) => (p, vec![]),
            Err(e) => (vec![], vec![format!("documento: {e}")]),
        }
    } else if bytes.starts_with(b"PK\x03\x04") {
        del_zip(bytes, &mut cupo)?
    } else if bytes.starts_with(&doc::OLE) {
        // Un contenedor OLE dañado, cifrado o que no es de Word se declara, como un DOCX roto.
        match del_doc(bytes, "") {
            Ok(p) => (p, vec![]),
            Err(e) => (vec![], vec![format!("documento: {e}")]),
        }
    } else {
        (vec![], vec![])
    };
    let estado = match paginas.iter().filter(|p| p.legible()).count() {
        _ if paginas.is_empty() => "no_pdf",
        0 => "escaneado",
        n if n == paginas.len() => "texto",
        _ => "parcial",
    };
    Ok((estado, paginas, omitidos))
}

fn motor() -> Resultado<&'static Pdfium> {
    static MOTOR: std::sync::OnceLock<Result<Pdfium, String>> = std::sync::OnceLock::new();
    MOTOR.get_or_init(|| {
        #[cfg(test)]
        let junto = PathBuf::from(env!("OUT_DIR"));
        #[cfg(not(test))]
        let junto = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)).unwrap_or_default();
        Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path(&junto))
            .map(Pdfium::new).map_err(|e| e.to_string())
    }).as_ref().map_err(|e| Falla::new(Codigo::Internal, format!("no pude iniciar PDFium: {e}"),
        "Ejecuta scripts/preparar.ps1 (Windows) o scripts/preparar.sh (Linux) y vuelve a compilar: PDFium debe estar junto al programa."))
}

impl Pagina {
    pub fn legible(&self) -> bool {
        self.texto.trim().chars().count() >= MINIMO_LETRAS
    }
}

/// Lee los PDF de un ZIP en memoria, con topes para no caer en una bomba de compresión.
fn del_zip(bytes: &[u8], cupo: &mut usize) -> Resultado<(Vec<Pagina>, Vec<String>)> {
    let malo = |e: zip::result::ZipError| Falla::new(Codigo::Api, format!("ZIP ilegible: {e}"), "Ábrelo en tu equipo para comprobar si está dañado.");
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(malo)?;
    // Sin motor, cada PDF parecería dañado: es un fallo del programa y debe decirse.
    if z.file_names().any(|n| n.as_ref().is_ok_and(|n| n.to_lowercase().ends_with(".pdf"))) {
        motor()?;
    }
    let (mut paginas, mut omitidos, mut quedan) = (vec![], vec![], MAX_BYTES);
    for i in 0..z.len() {
        let Ok(f) = z.by_index(i) else {
            omitidos.push(format!("archivo {}: cifrado o dañado", i + 1));
            continue;
        };
        if f.is_dir() { continue; }
        let nombre = f.name().map_or_else(|_| format!("archivo {}", i + 1), |n| n.into_owned());
        let minusculas = nombre.to_lowercase();
        let (es_word, es_doc) = (minusculas.ends_with(".docx"), minusculas.ends_with(".doc"));
        if !minusculas.ends_with(".pdf") && !es_word && !es_doc {
            omitidos.push(format!("{nombre}: no es PDF, DOCX ni DOC"));
            continue;
        }
        if i >= MAX_ARCHIVOS || f.size() > quedan {
            omitidos.push(format!("{nombre}: supera el límite de tamaño"));
            continue;
        }
        let mut b = vec![];
        // `take` protege aunque el ZIP mienta sobre su tamaño.
        if let Err(e) = f.take(quedan).read_to_end(&mut b) {
            omitidos.push(format!("{nombre}: {e}"));
            continue;
        }
        quedan -= b.len() as u64;
        if es_word || es_doc {
            match if es_word { del_docx(&b, &nombre, cupo) } else { del_doc(&b, &nombre) } {
                Ok(p) => paginas.extend(p),
                Err(e) => omitidos.push(format!("{nombre}: {e}")),
            }
            continue;
        }
        match texto(&b, &nombre, cupo) {
            Ok(p) => paginas.extend(p),
            Err(e) => omitidos.push(format!("{nombre}: {}", e.message)),
        }
    }
    Ok((paginas, omitidos))
}

/// DT-006: un `.doc` de Word 97-2003, por páginas donde Word marcó un salto.
fn del_doc(bytes: &[u8], archivo: &str) -> Result<Vec<Pagina>, String> {
    Ok(doc::del_doc(bytes)?.into_iter().enumerate().map(|(i, texto)| Pagina { archivo: archivo.to_owned(), pagina: i + 1, texto, ocr: false }).collect())
}

/// Un DOCX es un ZIP con `word/document.xml`.
fn es_docx(bytes: &[u8]) -> bool {
    bytes.starts_with(b"PK\x03\x04") && zip::ZipArchive::new(std::io::Cursor::new(bytes))
        .is_ok_and(|mut z| z.by_name("word/document.xml").is_ok())
}

/// DT-006: texto de un DOCX, por páginas donde Word marcó un salto. Se leen `word/document.xml` y, desde el lector 6,
/// los encabezados, pies de página y notas (`anadir_partes`): ni macros, ni plantillas, ni enlaces externos, y del
/// XML solo las entidades predefinidas y las numéricas (nunca un DTD).
fn del_docx(bytes: &[u8], archivo: &str, cupo: &mut usize) -> Result<Vec<Pagina>, String> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| format!("DOCX ilegible: {e}"))?;
    let xml = leer_parte(&mut z, "word/document.xml", MAX_XML)?.ok_or_else(|| "DOCX sin word/document.xml".to_owned())?;
    let xml = String::from_utf8(xml).map_err(|e| format!("DOCX ilegible: {e}"))?;
    let mut paginas: Vec<Pagina> = Vec::new();
    let (mut con_imagenes, mut llamadas) = (Vec::new(), Vec::new());
    for (i, (texto, imagenes, notas)) in paginas_de_word(&xml).into_iter().enumerate() {
        paginas.push(Pagina { archivo: archivo.to_owned(), pagina: i + 1, texto, ocr: false });
        con_imagenes.push(imagenes);
        llamadas.push(notas);
    }
    // Una página sin texto legible que trae imágenes (un acta escaneada pegada en Word) pasa por OCR, como un PDF.
    let faltan: Vec<usize> = (0..paginas.len()).filter(|&i| !paginas[i].legible() && !con_imagenes[i].is_empty()).take(*cupo).collect();
    if !faltan.is_empty() && ocr::disponible() {
        ocr_de_imagenes(&mut z, &mut paginas, &con_imagenes, faltan, cupo)?;
    }
    // Después del OCR: un encabezado no debe volver legible una página escaneada y quitarle su OCR.
    anadir_partes(&mut z, &mut paginas, &llamadas);
    Ok(paginas)
}

/// El OCR de las imágenes de las páginas `faltan`, que no tienen texto legible.
fn ocr_de_imagenes(z: &mut zip::ZipArchive<std::io::Cursor<&[u8]>>, paginas: &mut [Pagina], con_imagenes: &[Vec<String>],
                   faltan: Vec<usize>, cupo: &mut usize) -> Result<(), String> {
    let rels = leer_parte(z, "word/_rels/document.xml.rels", MAX_XML)?.map(|b| relaciones(&String::from_utf8_lossy(&b))).unwrap_or_default();
    let mut quedan = MAX_BYTES;
    for i in faltan {
        *cupo -= 1;
        let mut imagenes = Vec::new();
        for id in &con_imagenes[i] {
            let Some(destino) = rels.get(id) else { continue };
            let Ok(Some(b)) = leer_parte(z, destino, quedan.min(MAX_IMAGEN)) else { continue };
            quedan = quedan.saturating_sub(b.len() as u64);
            imagenes.extend(imagen::decodificar(&b));
        }
        let leido: String = ocr::leer(&imagenes).into_iter().flatten().collect::<Vec<_>>().join("\n");
        if leido.trim().len() > paginas[i].texto.trim().len() {
            let p = &mut paginas[i];
            p.texto = if p.texto.trim().is_empty() { leido } else { format!("{}\n{leido}", p.texto) };
            p.ocr = true;
        }
    }
    Ok(())
}

/// DT-006: lo que Word guarda fuera del cuerpo. Los encabezados y pies de página, sin repetir, van al final de la
/// primera página; cada nota al pie, al final de la página donde se la llama (o de la última, si no se la llama);
/// las notas al final, en la última. Una parte que no se puede leer o supera el tope se salta: el cuerpo ya vale.
/// Todas juntas no pasan de `MAX_XML`, aunque el DOCX traiga cientos de encabezados.
fn anadir_partes(z: &mut zip::ZipArchive<std::io::Cursor<&[u8]>>, paginas: &mut [Pagina], llamadas: &[Vec<String>]) {
    let Some(ultima) = paginas.len().checked_sub(1) else { return };
    let mut nombres: Vec<String> = z.file_names().filter_map(Result::ok).filter(|n| es_encabezado_o_pie(n)).map(std::borrow::Cow::into_owned).collect();
    nombres.sort();
    let (mut vistos, mut quedan): (Vec<String>, u64) = (Vec::new(), MAX_XML);
    for n in nombres {
        let Ok(Some(b)) = leer_parte(z, &n, quedan) else { continue };
        quedan = quedan.saturating_sub(b.len() as u64);
        let texto = texto_de_parte(&String::from_utf8_lossy(&b));
        if texto.is_empty() || vistos.contains(&texto) { continue; }
        let rotulo = if n.starts_with("word/header") { "Encabezado" } else { "Pie de página" };
        paginas[0].texto.push_str(&format!("\n[{rotulo}] {texto}"));
        vistos.push(texto);
    }
    for (parte, etiqueta, rotulo) in [("word/footnotes.xml", "w:footnote", "Nota al pie"), ("word/endnotes.xml", "w:endnote", "Nota al final")] {
        let Ok(Some(b)) = leer_parte(z, parte, quedan) else { continue };
        quedan = quedan.saturating_sub(b.len() as u64);
        for (id, texto) in notas_de(&String::from_utf8_lossy(&b), etiqueta) {
            let i = if etiqueta == "w:footnote" { llamadas.iter().position(|l| l.contains(&id)).unwrap_or(ultima) } else { ultima };
            paginas[i].texto.push_str(&format!("\n[{rotulo} {id}] {texto}"));
        }
    }
}

/// `word/header3.xml` o `word/footer1.xml`, y nada más.
fn es_encabezado_o_pie(nombre: &str) -> bool {
    let Some(r) = nombre.strip_prefix("word/header").or_else(|| nombre.strip_prefix("word/footer")) else { return false };
    r.strip_suffix(".xml").is_some_and(|d| d.chars().all(|c| c.is_ascii_digit()))
}

/// El texto de una parte de Word (un encabezado, un pie o una nota), en una pieza y sin espacios sobrantes.
fn texto_de_parte(xml: &str) -> String {
    let t: Vec<String> = paginas_de_word(xml).into_iter().map(|p| p.0).collect();
    t.join("\n").lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ")
}

/// Cada nota de `footnotes.xml` o `endnotes.xml`, con su `w:id`. Los separadores que Word guarda como notas
/// (`w:type="separator"` y afines) no son notas; `w:type="normal"` sí.
fn notas_de(xml: &str, etiqueta: &str) -> Vec<(String, String)> {
    let (abre, cierra) = (format!("<{etiqueta} "), format!("</{etiqueta}>"));
    let mut notas = Vec::new();
    let mut resto = xml;
    while let Some(i) = resto.find(&abre) {
        resto = &resto[i + abre.len()..];
        let Some(fin_etiqueta) = resto.find('>') else { break };
        let atributos = &resto[..fin_etiqueta];
        if atributos.ends_with('/') {
            resto = &resto[fin_etiqueta..];
            continue;
        }
        let fin = resto.find(&cierra).unwrap_or(resto.len()).max(fin_etiqueta);
        let cuerpo = &resto[fin_etiqueta..fin];
        resto = &resto[fin..];
        if atributos.contains("w:type=") && !atributos.contains(r#"w:type="normal""#) { continue; }
        let Some(a) = atributos.find(r#"w:id=""#) else { continue };
        let id = &atributos[a + 6..];
        let Some(f) = id.find('"') else { continue };
        let texto = texto_de_parte(cuerpo);
        if !texto.is_empty() { notas.push((decodificar(&id[..f]), texto)); }
    }
    notas
}

/// Una parte del ZIP, con un tope: `take` protege aunque el ZIP mienta sobre el tamaño. `None` si no está.
fn leer_parte(z: &mut zip::ZipArchive<std::io::Cursor<&[u8]>>, nombre: &str, tope: u64) -> Result<Option<Vec<u8>>, String> {
    let Ok(f) = z.by_name(nombre) else { return Ok(None) };
    if f.size() > tope {
        return Err("supera el límite de tamaño".into());
    }
    let mut b = Vec::new();
    f.take(tope + 1).read_to_end(&mut b).map_err(|e| format!("DOCX ilegible: {e}"))?;
    if b.len() as u64 > tope {
        return Err("supera el límite de tamaño".into());
    }
    Ok(Some(b))
}

/// `Id` → parte del ZIP, de `word/_rels/document.xml.rels`. Solo las internas bajo `word/`: ni enlaces externos ni
/// rutas que suban de carpeta.
fn relaciones(xml: &str) -> std::collections::HashMap<String, String> {
    let atributo = |etiqueta: &str, nombre: &str| {
        let i = etiqueta.find(&format!(" {nombre}=\""))? + nombre.len() + 3;
        etiqueta[i..].find('"').map(|f| decodificar(&etiqueta[i..i + f]))
    };
    xml.split('<').filter(|e| e.starts_with("Relationship ")).filter_map(|e| {
        if atributo(e, "TargetMode").is_some_and(|m| m == "External") { return None; }
        let (id, destino) = (atributo(e, "Id")?, atributo(e, "Target")?);
        let destino = destino.strip_prefix("/word/").map_or_else(|| format!("word/{destino}"), |d| format!("word/{d}"));
        (!destino.contains("..") && !destino.contains(':')).then_some((id, destino))
    }).collect()
}

/// Recorre el XML de Word y devuelve el texto de cada página, al menos una. Párrafos y filas terminan en salto de
/// línea; las celdas, en tabulación. El texto borrado en control de cambios (`w:delText`) no se toma.
///
/// Una página sin texto (por ejemplo, solo una imagen) se conserva vacía, para que las siguientes no cambien de
/// número y la lectura la declare. Un salto explícito siempre abre página; el `lastRenderedPageBreak` que Word escribe
/// al empezar cada página la abre solo si la actual ya tiene algo, porque tras un salto explícito es su eco.
/// Lo que Word repite para programas antiguos (`mc:Fallback`, como el texto de un cuadro de texto) no se lee.
/// … y, por cada página, los `r:embed` de sus imágenes, para su OCR, y los `w:id` de las notas al pie que llama.
fn paginas_de_word(xml: &str) -> Vec<(String, Vec<String>, Vec<String>)> {
    // El texto de cada página, si tiene algo (texto visible o una imagen), sus imágenes y sus llamadas a notas.
    let mut paginas = vec![(String::new(), false, Vec::new(), Vec::new())];
    let mut resto = xml;
    let mut repetido = 0usize;
    while let Some(i) = resto.find('<') {
        let Some(j) = resto[i..].find('>') else { break };
        let etiqueta = &resto[i + 1..i + j];
        resto = &resto[i + j + 1..];
        let (cierre, cuerpo) = etiqueta.strip_prefix('/').map_or((false, etiqueta), |t| (true, t));
        let nombre = cuerpo.split(|c: char| c.is_whitespace() || c == '/').next().unwrap_or_default();
        if nombre == "mc:Fallback" && !etiqueta.ends_with('/') {
            repetido = if cierre { repetido.saturating_sub(1) } else { repetido + 1 };
            continue;
        }
        if repetido > 0 { continue; }
        let tiene_algo = paginas.last().is_some_and(|p| p.1);
        let (actual, algo, imagenes, notas) = paginas.last_mut().expect("siempre hay una página");
        match (cierre, nombre) {
            (false, "w:t") if !etiqueta.ends_with('/') => {
                let fin = resto.find("</w:t>").unwrap_or(resto.len());
                let t = decodificar(&resto[..fin]);
                *algo |= !t.trim().is_empty();
                actual.push_str(&t);
                resto = &resto[fin..];
            }
            (false, "w:drawing" | "w:pict") => *algo = true,
            (false, "a:blip") => if let Some(i) = cuerpo.find(r#"r:embed=""#) {
                let id = &cuerpo[i + 9..];
                imagenes.extend(id.find('"').map(|f| id[..f].to_owned()));
            },
            (false, "w:footnoteReference") => if let Some(i) = cuerpo.find(r#"w:id=""#) {
                let id = &cuerpo[i + 6..];
                notas.extend(id.find('"').map(|f| decodificar(&id[..f])));
            },
            (false, "w:tab") => actual.push('\t'),
            (false, "w:br") if cuerpo.contains(r#"w:type="page""#) => paginas.push((String::new(), false, Vec::new(), Vec::new())),
            (false, "w:lastRenderedPageBreak") => if tiene_algo { paginas.push((String::new(), false, Vec::new(), Vec::new())) },
            (false, "w:br" | "w:cr") | (true, "w:p") => actual.push('\n'),
            (true, "w:tc") => {
                if actual.ends_with('\n') { actual.pop(); }
                actual.push('\t');
            }
            (true, "w:tr") => {
                if actual.ends_with('\t') { actual.pop(); }
                actual.push('\n');
            }
            _ => {}
        }
    }
    // Lo que queda tras el último salto no es una página con contenido.
    while paginas.len() > 1 && paginas.last().is_some_and(|p| !p.1) { paginas.pop(); }
    paginas.into_iter().map(|(t, _, i, n)| (t, i, n)).collect()
}

/// Solo las cinco entidades predefinidas de XML y las referencias numéricas; cualquier otra queda tal cual.
fn decodificar(s: &str) -> String {
    let (mut out, mut r) = (String::with_capacity(s.len()), s);
    while let Some(i) = r.find('&') {
        out.push_str(&r[..i]);
        r = &r[i..];
        let c = r.find(';').filter(|&f| f <= 10).and_then(|f| {
            let e = &r[1..f];
            let c = match e {
                "amp" => Some('&'), "lt" => Some('<'), "gt" => Some('>'), "quot" => Some('"'), "apos" => Some('\''),
                _ => e.strip_prefix("#x").or_else(|| e.strip_prefix("#X")).and_then(|h| u32::from_str_radix(h, 16).ok())
                    .or_else(|| e.strip_prefix('#').and_then(|d| d.parse().ok())).and_then(char::from_u32),
            };
            c.map(|c| (c, f))
        });
        match c {
            Some((c, f)) => { out.push(c); r = &r[f + 1..]; }
            None => { out.push('&'); r = &r[1..]; }
        }
    }
    out.push_str(r);
    out
}

fn texto(bytes: &[u8], archivo: &str, cupo: &mut usize) -> Resultado<Vec<Pagina>> {
    let malo = |e: PdfiumError| Falla::new(Codigo::Api, format!("PDF ilegible: {e}"),
        "Ábrelo en tu navegador para comprobar si está dañado o protegido.");
    let doc = motor()?.load_pdf_from_byte_slice(bytes, None).map_err(malo)?;
    let mut paginas = doc.pages().iter().enumerate().map(|(i, p)| {
        let texto = p.text().map_err(malo)?.all();
        Ok(Pagina { archivo: archivo.to_owned(), pagina: i + 1, texto, ocr: false })
    }).collect::<Resultado<Vec<_>>>()?;
    let faltan: Vec<usize> = (0..paginas.len()).filter(|&i| !paginas[i].legible()).take(*cupo).collect();
    if faltan.is_empty() || !ocr::disponible() { return Ok(paginas); }
    *cupo -= faltan.len();
    // Por tandas: cada página ocupa unos 15 MB dibujada.
    let tanda = std::thread::available_parallelism().map_or(4, |n| n.get().clamp(1, 8));
    for grupo in faltan.chunks(tanda) {
        let imagenes = grupo.iter().map(|&i| imagen(&doc, i)).collect::<Result<Vec<_>, _>>().map_err(malo)?;
        for (&i, leido) in grupo.iter().zip(ocr::leer(&imagenes)) {
            // Un sello con texto propio vale más que un reconocimiento vacío.
            if let Some(t) = leido.filter(|t| t.trim().len() > paginas[i].texto.trim().len()) {
                (paginas[i].texto, paginas[i].ocr) = (t, true);
            }
        }
    }
    Ok(paginas)
}

fn imagen(doc: &PdfDocument, i: usize) -> Result<ocr::Imagen, PdfiumError> {
    let p = doc.pages().get(i as _)?;
    let (w, h) = (p.width().value, p.height().value);
    let escala = ESCALA_OCR.min(MAX_LADO / w.max(h).max(1.0));
    let m = p.render_with_config(&PdfRenderConfig::new().set_format(PdfBitmapFormat::BGRA)
        .set_target_size((w * escala) as _, (h * escala) as _))?;
    Ok(ocr::Imagen { ancho: m.width() as _, alto: m.height() as _, bgra: m.as_raw_bytes() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    /// PDF mínimo de una página con el texto dado.
    fn pdf(t: &str) -> Vec<u8> {
        let flujo = format!("BT /F1 12 Tf 20 100 Td ({t}) Tj ET");
        let objetos = ["<</Type/Catalog/Pages 2 0 R>>".to_owned(), "<</Type/Pages/Kids[3 0 R]/Count 1>>".into(),
            "<</Type/Page/Parent 2 0 R/MediaBox[0 0 900 200]/Contents 4 0 R/Resources<</Font<</F1 5 0 R>>>>>>".into(),
            format!("<</Length {}>>stream\n{flujo}\nendstream", flujo.len()), "<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>".into()];
        let (mut s, mut pos) = ("%PDF-1.4\n".to_owned(), vec![]);
        for (i, o) in objetos.iter().enumerate() {
            pos.push(s.len());
            s += &format!("{} 0 obj{o}endobj\n", i + 1);
        }
        let x = s.len();
        s += "xref\n0 6\n0000000000 65535 f \n";
        for p in pos { s += &format!("{p:010} 00000 n \n"); }
        (s + &format!("trailer<</Size 6/Root 1 0 R>>\nstartxref\n{x}\n%%EOF")).into_bytes()
    }

    #[test]
    fn reconoce_una_pagina_dibujada() {
        if !ocr::disponible() {
            // En el CI de Linux, con Tesseract instalado, omitirla sería un falso verde (DT-005).
            assert!(std::env::var_os("CORRUP_EXIGIR_OCR").is_none(), "CORRUP_EXIGIR_OCR: no encuentro el motor de OCR");
            eprintln!("sin motor de OCR en este equipo: prueba omitida");
            return;
        }
        let bytes = pdf("Acta de evaluacion de ofertas del comite de seleccion");
        let doc = motor().unwrap().load_pdf_from_byte_slice(&bytes, None).unwrap();
        let t = ocr::leer(&[imagen(&doc, 0).unwrap()]).remove(0).unwrap().to_lowercase();
        assert!(t.contains("ofertas del comite"), "{t}");
    }

    #[test]
    fn una_ficha_antigua_se_relee_de_la_copia_local() {
        let dir = tempfile::tempdir().unwrap();
        let rutas = Rutas { base: dir.path().into() };
        fs::create_dir_all(rutas.documentos()).unwrap();
        let ruta = dir.path().join("a.pdf");
        fs::write(&ruta, pdf("Acta de evaluacion de ofertas del comite de seleccion")).unwrap();
        let http = Cliente::new().unwrap();
        let d = Documentos { http: &http, rutas: &rutas };
        let mut l = d.leer("https://x.pe/a", Some(&ruta), false).unwrap();
        (l.estado, l.lector, l.obtenido) = ("escaneado".into(), 0, 7);
        l.paginas.clear();
        let ficha = dir.path().join("f.json");
        let l = d.al_dia(l, &ficha).unwrap();
        assert_eq!((l.estado.as_str(), l.lector, l.obtenido, l.paginas.len()), ("texto", LECTOR, 7, 1));
        assert!(ficha.exists());
    }

    #[test]
    fn lee_pdf_dentro_de_zip_y_declara_lo_omitido() {
        let dir = tempfile::tempdir().unwrap();
        let rutas = Rutas { base: dir.path().into() };
        fs::create_dir_all(rutas.documentos()).unwrap();
        let ruta = dir.path().join("a.zip");
        let mut z = zip::ZipWriter::new(fs::File::create(&ruta).unwrap());
        let largo = "Acta de evaluacion de ofertas del comite de seleccion";
        for (n, b) in [("acta.pdf", pdf(largo)), ("sello.pdf", pdf("x")), ("cuadro.docx", vec![1]), ("roto.pdf", vec![2])] {
            z.start_file(n, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(&b).unwrap();
        }
        z.finish().unwrap();
        let http = Cliente::new().unwrap();
        let l = Documentos { http: &http, rutas: &rutas }.leer("https://x.pe/a", Some(&ruta), false).unwrap();
        assert_eq!((l.estado.as_str(), l.via.as_str()), ("parcial", "navegador"));
        assert_eq!((l.paginas[0].archivo.as_str(), l.paginas[0].pagina), ("acta.pdf", 1));
        assert!(l.paginas[0].texto.contains(largo));
        assert_eq!(l.omitidos.len(), 2, "{:?}", l.omitidos);
        assert!(l.archivo.exists());
    }

    /// DOCX mínimo: cada elemento es un párrafo; «\u{c}» marca un salto de página como el que escribe Word.
    fn docx(parrafos: &[&str]) -> Vec<u8> {
        let cuerpo: String = parrafos.iter().map(|p| if *p == "\u{c}" { SALTO.to_owned() } else { parrafo(p) }).collect();
        docx_con(&format!(r#"{cuerpo}<w:tbl><w:tr><w:tc><w:p><w:r><w:t>Postor A</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>S/ 1 000</w:t></w:r></w:p></w:tc></w:tr></w:tbl>"#))
    }

    const SALTO: &str = r#"<w:p><w:r><w:br w:type="page"/></w:r></w:p>"#;

    fn parrafo(t: &str) -> String {
        format!(r#"<w:p><w:pPr><w:jc w:val="left"/></w:pPr><w:r><w:rPr><w:b/></w:rPr><w:t xml:space="preserve">{t}</w:t></w:r></w:p>"#)
    }

    /// DOCX con el cuerpo XML dado, tal cual.
    fn docx_con(cuerpo: &str) -> Vec<u8> {
        docx_partes(cuerpo, &[])
    }

    /// DOCX con el cuerpo dado y otras partes (encabezados, notas…), tal cual.
    fn docx_partes(cuerpo: &str, partes: &[(&str, String)]) -> Vec<u8> {
        let xml = format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>{cuerpo}</w:body></w:document>"#);
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
        let o = zip::write::SimpleFileOptions::default();
        z.start_file("[Content_Types].xml", o).unwrap();
        z.write_all(br#"<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"/>"#).unwrap();
        z.start_file("word/document.xml", o).unwrap();
        z.write_all(xml.as_bytes()).unwrap();
        for (nombre, contenido) in partes {
            z.start_file(*nombre, o).unwrap();
            z.write_all(contenido.as_bytes()).unwrap();
        }
        z.finish().unwrap().into_inner()
    }

    fn leer_aportado(dir: &tempfile::TempDir, nombre: &str, bytes: &[u8]) -> Resultado<Lectura> {
        let rutas = Rutas { base: dir.path().into() };
        fs::create_dir_all(rutas.documentos()).unwrap();
        let ruta = dir.path().join(nombre);
        fs::write(&ruta, bytes).unwrap();
        let http = Cliente::new().unwrap();
        Documentos { http: &http, rutas: &rutas }.leer(&format!("https://x.pe/{nombre}"), Some(&ruta), false)
    }

    const ACTA: &str = "Acta de otorgamiento de la buena pro a Constructora &amp; Asociados &#8212; postor &lt;unico&gt;";

    /// DT-006: un DOCX suelto se lee por páginas, con las entidades del XML decodificadas y sin perder las tablas.
    #[test]
    fn lee_un_docx_suelto_por_paginas() {
        let dir = tempfile::tempdir().unwrap();
        let l = leer_aportado(&dir, "bases.docx", &docx(&[ACTA, "\u{c}", "Segunda pagina: requisitos de calificacion del postor"])).unwrap();
        assert_eq!(l.estado, "texto", "{l:?}");
        assert_eq!(l.paginas.len(), 2, "{:?}", l.paginas);
        assert!(l.paginas[0].texto.contains("Constructora & Asociados \u{2014} postor <unico>"), "{:?}", l.paginas[0].texto);
        assert!(l.paginas[1].texto.contains("requisitos de calificacion") && l.paginas[1].texto.contains("Postor A\tS/ 1 000"), "{:?}", l.paginas[1].texto);
        assert_eq!(l.paginas[1].pagina, 2);
        assert!(l.omitidos.is_empty(), "{:?}", l.omitidos);
    }

    /// Dentro de un ZIP, el DOCX se lee como un PDF; uno dañado y un .doc antiguo se declaran, no tumban la lectura.
    #[test]
    fn lee_docx_dentro_de_zip_y_declara_los_ilegibles() {
        let dir = tempfile::tempdir().unwrap();
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
        for (n, b) in [("acta.docx", docx(&[ACTA])), ("roto.docx", b"PK\x03\x04esto no es un zip".to_vec()), ("viejo.doc", vec![0xD0, 0xCF, 0x11])] {
            z.start_file(n, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(&b).unwrap();
        }
        let l = leer_aportado(&dir, "expediente.zip", &z.finish().unwrap().into_inner()).unwrap();
        assert_eq!((l.estado.as_str(), l.paginas.len()), ("texto", 1), "{l:?}");
        assert_eq!(l.paginas[0].archivo, "acta.docx");
        assert!(l.paginas[0].texto.contains("Constructora & Asociados"));
        assert_eq!(l.omitidos.len(), 2, "{:?}", l.omitidos);
        assert!(l.omitidos.iter().any(|o| o.starts_with("roto.docx")) && l.omitidos.iter().any(|o| o.starts_with("viejo.doc")), "{:?}", l.omitidos);
    }

    /// Una página que solo tiene una imagen (un acta escaneada pegada en Word) sigue contando: las siguientes conservan
    /// su número, y la lectura declara que hay una página sin texto, como con un PDF.
    #[test]
    fn una_pagina_sin_texto_no_corre_la_numeracion_del_docx() {
        let imagen = r#"<w:p><w:r><w:drawing><wp:inline><a:graphic><a:graphicData><pic:pic><pic:blipFill><a:blip r:embed="rId5"/></pic:blipFill></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r></w:p>"#;
        let tercera = "Tercera pagina: cuadro comparativo de las ofertas recibidas";
        let dir = tempfile::tempdir().unwrap();
        let l = leer_aportado(&dir, "acta.docx", &docx_con(&[parrafo(ACTA), SALTO.into(), imagen.into(), SALTO.into(), parrafo(tercera)].concat())).unwrap();
        let donde = l.paginas.iter().find(|p| p.texto.contains(tercera)).map(|p| p.pagina);
        assert_eq!(donde, Some(3), "la tercera página de Word debe citarse como la 3: {:?}", l.paginas);
        assert_eq!(l.estado, "parcial", "la página de la imagen no tiene texto y debe declararse: {l:?}");
        // Control: Word repite el salto explícito con un lastRenderedPageBreak al empezar la página siguiente.
        let eco = r#"<w:p><w:r><w:lastRenderedPageBreak/><w:t>Segunda pagina: requisitos de calificacion del postor</w:t></w:r></w:p>"#;
        let l = leer_aportado(&dir, "eco.docx", &docx_con(&[parrafo(ACTA), SALTO.into(), eco.into()].concat())).unwrap();
        assert_eq!((l.estado.as_str(), l.paginas.len()), ("texto", 2), "el eco no es otra página: {:?}", l.paginas);
    }

    /// Word guarda cada cuadro de texto dos veces (mc:Choice y mc:Fallback, para programas antiguos): se lee una.
    #[test]
    fn un_cuadro_de_texto_de_word_se_lee_una_vez() {
        let texto = "<w:txbxContent><w:p><w:r><w:t>Monto ofertado por el postor: S/ 2 000</w:t></w:r></w:p></w:txbxContent>";
        let cuadro = format!(r#"<w:p><w:r><mc:AlternateContent><mc:Choice Requires="wps"><w:drawing><wp:anchor><a:graphic><a:graphicData><wps:wsp><wps:txbx>{texto}</wps:txbx></wps:wsp></a:graphicData></a:graphic></wp:anchor></w:drawing></mc:Choice><mc:Fallback><w:pict><v:shape><v:textbox>{texto}</v:textbox></v:shape></w:pict></mc:Fallback></mc:AlternateContent></w:r></w:p>"#);
        let dir = tempfile::tempdir().unwrap();
        let l = leer_aportado(&dir, "cuadro.docx", &docx_con(&[parrafo(ACTA), cuadro].concat())).unwrap();
        let todo: String = l.paginas.iter().map(|p| p.texto.as_str()).collect();
        assert_eq!(todo.matches("Monto ofertado").count(), 1, "{todo:?}");
        assert!(todo.contains("Constructora & Asociados"), "{todo:?}");
    }

    /// DT-006: los encabezados y pies de página se leen una vez, en la página 1; cada nota al pie, en la página que
    /// la llama; las notas al final, en la última. Los separadores que Word guarda como notas no se leen.
    #[test]
    fn lee_encabezados_pies_y_notas_de_un_docx() {
        let w = r#"xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main""#;
        let encabezado = format!("<w:hdr {w}><w:p><w:r><w:t>Proceso AS-SM-7-2025-CS</w:t></w:r></w:p></w:hdr>");
        let partes = [
            ("word/header1.xml", encabezado.clone()),
            ("word/header2.xml", encabezado),
            ("word/footer1.xml", format!("<w:ftr {w}><w:p><w:r><w:t>Comite de seleccion</w:t></w:r></w:p></w:ftr>")),
            ("word/footnotes.xml", format!(r#"<w:footnotes {w}><w:footnote w:type="separator" w:id="-1"><w:p><w:r><w:separator/></w:r></w:p></w:footnote><w:footnote w:id="0"/><w:footnote w:id="2"><w:p><w:r><w:footnoteRef/></w:r><w:r><w:t xml:space="preserve"> Segun el articulo 49 del reglamento</w:t></w:r></w:p></w:footnote></w:footnotes>"#)),
            ("word/endnotes.xml", format!(r#"<w:endnotes {w}><w:endnote w:id="1"><w:p><w:r><w:t>Fin de las bases</w:t></w:r></w:p></w:endnote></w:endnotes>"#)),
            ("word/headerx.xml", format!("<w:hdr {w}><w:p><w:r><w:t>no es un encabezado</w:t></w:r></w:p></w:hdr>")),
        ];
        let segunda = r#"<w:p><w:r><w:t>Requisitos de calificacion del postor</w:t></w:r><w:r><w:footnoteReference w:id="2"/></w:r></w:p>"#;
        let dir = tempfile::tempdir().unwrap();
        let l = leer_aportado(&dir, "partes.docx", &docx_partes(&[parrafo(ACTA), SALTO.into(), segunda.into()].concat(), &partes)).unwrap();
        assert_eq!(l.paginas.len(), 2, "{:?}", l.paginas);
        let (p1, p2) = (&l.paginas[0].texto, &l.paginas[1].texto);
        assert!(p1.contains("Constructora & Asociados"), "{p1:?}");
        assert_eq!(p1.matches("[Encabezado] Proceso AS-SM-7-2025-CS").count(), 1, "el encabezado repetido va una vez: {p1:?}");
        assert!(p1.contains("[Pie de página] Comite de seleccion") && !p1.contains("no es un encabezado"), "{p1:?}");
        assert!(p2.contains("[Nota al pie 2] Segun el articulo 49 del reglamento") && !p1.contains("articulo 49"), "{p2:?}");
        assert!(p2.contains("[Nota al final 1] Fin de las bases") && !p2.contains("[Nota al pie -1]"), "{p2:?}");
    }

    /// Un archivo disfrazado de ZIP falla como error de ese documento, y el siguiente se lee igual.
    #[test]
    fn un_docx_disfrazado_falla_solo_ese_documento() {
        let dir = tempfile::tempdir().unwrap();
        assert!(leer_aportado(&dir, "falso.docx", b"PK\x03\x04no es un zip").is_err());
        assert_eq!(leer_aportado(&dir, "bueno.docx", &docx(&[ACTA])).unwrap().estado, "texto");
    }

    fn de_poi(nombre: &str) -> Vec<u8> {
        fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/datos/doc").join(nombre)).unwrap()
    }

    /// DT-006: un .doc de Word 97-2003 real (de las pruebas de Apache POI) se lee por páginas, en cp1252 y en UTF-16,
    /// con las tablas separadas por tabulación y, de un campo, solo su resultado.
    #[test]
    fn lee_un_doc_de_word_97_por_paginas() {
        let dir = tempfile::tempdir().unwrap();
        let l = leer_aportado(&dir, "muestra.doc", &de_poi("SampleDoc.doc")).unwrap();
        assert_eq!((l.estado.as_str(), l.paginas.len()), ("texto", 2), "{l:?}");
        assert!(l.paginas[0].texto.contains("This is page 1") && l.paginas[1].texto.contains("It\u{2019}s Arial Black"), "{:?}", l.paginas);
        assert_eq!((l.paginas[1].pagina, l.archivo.extension().and_then(|e| e.to_str())), (2, Some("doc")));
        assert!(l.omitidos.is_empty(), "{:?}", l.omitidos);
        let texto = |n: &str| leer_aportado(&dir, n, &de_poi(n)).unwrap().paginas.iter().map(|p| p.texto.clone()).collect::<String>();
        assert!(texto("Bug47286.doc").contains("АНКЕТА ДЛЯ ПОЛУЧЕНИЯ"));
        assert!(texto("innertable.doc").starts_with("A\tB\tC"));
        assert_eq!(texto("hyperlink.doc").trim_end(), "Before text; Hyperlink text; after text");
    }

    /// Un .doc cifrado, de Word 6 o con el contenedor dañado se declara; no se adivina texto ni se cae la lectura.
    /// Dentro de un ZIP, el .doc se lee como un DOCX.
    #[test]
    fn un_doc_cifrado_antiguo_o_danado_se_declara() {
        let dir = tempfile::tempdir().unwrap();
        for (n, motivo) in [("password_tika_binaryrc4.doc", "cifrado"), ("Word6.doc", "Word 6"), ("clusterfuzz-5832867957309440.doc", "ilegible")] {
            let l = leer_aportado(&dir, n, &de_poi(n)).unwrap();
            assert!(l.paginas.is_empty() && l.omitidos.iter().any(|o| o.contains(motivo)), "{n}: {l:?}");
        }
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
        for n in ["SampleDoc.doc", "Word6.doc"] {
            z.start_file(n, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(&de_poi(n)).unwrap();
        }
        let l = leer_aportado(&dir, "bases.zip", &z.finish().unwrap().into_inner()).unwrap();
        assert_eq!(l.paginas.iter().map(|p| p.archivo.as_str()).collect::<Vec<_>>(), ["SampleDoc.doc", "SampleDoc.doc"], "{l:?}");
        assert!(l.omitidos.len() == 1 && l.omitidos[0].starts_with("Word6.doc"), "{:?}", l.omitidos);
    }

    /// DT-006: un acta escaneada pegada en Word. La página sin texto que trae la imagen pasa por OCR, como un PDF
    /// escaneado, y la lectura lo marca. La imagen es de `tests/datos/imagenes/acta.png`.
    #[test]
    fn lee_el_texto_de_las_imagenes_de_un_docx() {
        let imagen = r#"<w:p><w:r><w:drawing><wp:inline><a:graphic><a:graphicData><pic:pic><pic:blipFill><a:blip r:embed="rId5"/></pic:blipFill></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r></w:p>"#;
        let xml = format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>{}{SALTO}{imagen}</w:body></w:document>"#, parrafo(ACTA));
        let rels = r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId5" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="media/image1.png"/></Relationships>"#;
        let png = fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/datos/imagenes/acta.png")).unwrap();
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
        let o = zip::write::SimpleFileOptions::default();
        for (n, b) in [("word/document.xml", xml.as_bytes()), ("word/_rels/document.xml.rels", rels.as_bytes()), ("word/media/image1.png", png.as_slice())] {
            z.start_file(n, o).unwrap();
            z.write_all(b).unwrap();
        }
        let dir = tempfile::tempdir().unwrap();
        let l = leer_aportado(&dir, "acta.docx", &z.finish().unwrap().into_inner()).unwrap();
        assert_eq!(l.paginas.len(), 2, "{l:?}");
        if !ocr::disponible() {
            assert!(std::env::var_os("CORRUP_EXIGIR_OCR").is_none(), "CORRUP_EXIGIR_OCR: no encuentro el motor de OCR");
            assert!(l.paginas[1].texto.trim().is_empty() && l.estado == "parcial", "sin OCR, la página de la imagen queda sin texto: {l:?}");
            return;
        }
        let t = l.paginas[1].texto.to_lowercase();
        assert!(l.paginas[1].ocr && t.contains("ofertas del comite"), "{t:?}");
        assert!(!l.paginas[0].ocr, "la página con texto no pasa por OCR");
    }

    /// Una bomba de descompresión no se infla en memoria: se declara que supera el límite.
    #[test]
    fn un_docx_enorme_se_declara_sin_leerlo_entero() {
        let dir = tempfile::tempdir().unwrap();
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
        z.start_file("word/document.xml", zip::write::SimpleFileOptions::default()).unwrap();
        let bloque = vec![b' '; 1 << 20];
        for _ in 0..40 { z.write_all(&bloque).unwrap(); }
        let bytes = z.finish().unwrap().into_inner();
        assert!(bytes.len() < 1 << 20, "la prueba necesita un ZIP pequeño que se infle mucho");
        let l = leer_aportado(&dir, "bomba.docx", &bytes).unwrap();
        assert!(l.paginas.is_empty() && l.omitidos.iter().any(|o| o.contains("límite")), "{l:?}");
    }
}
