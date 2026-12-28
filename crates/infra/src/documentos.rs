//! Documentos del expediente: copia local con huella y texto por página.
use crate::{hex, Cliente, Rutas};
use corrup_aplicacion::{Codigo, Falla, Resultado};
use pdfium_render::prelude::Pdfium;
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
    /// `texto`, `parcial` (hay páginas sin texto), `escaneado` (requiere OCR) o `no_pdf`.
    pub estado: String,
    pub paginas: Vec<Pagina>,
    /// Archivos del ZIP que no se pudieron leer: deben declararse, no ignorarse.
    pub omitidos: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pagina {
    /// Nombre dentro del ZIP; vacío si el documento es un PDF suelto.
    pub archivo: String,
    pub pagina: usize,
    pub texto: String,
}

const MAX_ARCHIVOS: usize = 60;
const MAX_BYTES: u64 = 150 << 20;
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
            return Ok(l);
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
        let extension = if bytes.starts_with(b"%PDF") { "pdf" } else if bytes.starts_with(b"PK\x03\x04") { "zip" } else { "bin" };
        // El nombre es la huella: una versión nueva nunca pisa a la anterior.
        let archivo = self.rutas.documentos().join(format!("{sha256}.{extension}"));
        if !archivo.exists() {
            fs::write(&archivo, &bytes).map_err(Falla::interna)?;
        }
        let (paginas, omitidos) = match extension {
            "pdf" => (texto(&bytes, "")?, vec![]),
            "zip" => del_zip(&bytes)?,
            _ => (vec![], vec![]),
        };
        let con_texto = paginas.iter().filter(|p| p.legible()).count();
        let estado = match con_texto {
            _ if paginas.is_empty() => "no_pdf",
            0 => "escaneado",
            n if n == paginas.len() => "texto",
            _ => "parcial",
        };
        let l = Lectura {
            url: url.into(), sha256, archivo, estado: estado.into(), paginas, omitidos,
            obtenido: SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()),
            via: if aportado.is_some() { "navegador" } else { "descarga" }.into(),
        };
        fs::write(&ficha, serde_json::to_vec(&l).map_err(Falla::interna)?).map_err(Falla::interna)?;
        Ok(l)
    }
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
        "Ejecuta scripts/preparar.ps1 y vuelve a compilar: pdfium.dll debe estar junto al programa."))
}

impl Pagina {
    pub fn legible(&self) -> bool {
        self.texto.trim().chars().count() >= MINIMO_LETRAS
    }
}

/// Lee los PDF de un ZIP en memoria, con topes para no caer en una bomba de compresión.
fn del_zip(bytes: &[u8]) -> Resultado<(Vec<Pagina>, Vec<String>)> {
    // Sin motor, cada PDF parecería dañado: es un fallo del programa y debe decirse.
    motor()?;
    let malo = |e: zip::result::ZipError| Falla::new(Codigo::Api, format!("ZIP ilegible: {e}"), "Ábrelo en tu equipo para comprobar si está dañado.");
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(malo)?;
    let (mut paginas, mut omitidos, mut quedan) = (vec![], vec![], MAX_BYTES);
    for i in 0..z.len() {
        let Ok(f) = z.by_index(i) else {
            omitidos.push(format!("archivo {}: cifrado o dañado", i + 1));
            continue;
        };
        if f.is_dir() { continue; }
        let nombre = f.name().map_or_else(|_| format!("archivo {}", i + 1), |n| n.into_owned());
        if !nombre.to_lowercase().ends_with(".pdf") {
            omitidos.push(format!("{nombre}: no es PDF"));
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
        match texto(&b, &nombre) {
            Ok(p) => paginas.extend(p),
            Err(e) => omitidos.push(format!("{nombre}: {}", e.message)),
        }
    }
    Ok((paginas, omitidos))
}

fn texto(bytes: &[u8], archivo: &str) -> Resultado<Vec<Pagina>> {
    let malo = |e: pdfium_render::prelude::PdfiumError| Falla::new(Codigo::Api, format!("PDF ilegible: {e}"),
        "Ábrelo en tu navegador para comprobar si está dañado o protegido.");
    let doc = motor()?.load_pdf_from_byte_slice(bytes, None).map_err(malo)?;
    doc.pages().iter().enumerate().map(|(i, p)| {
        let texto = p.text().map_err(malo)?.all();
        Ok(Pagina { archivo: archivo.to_owned(), pagina: i + 1, texto })
    }).collect()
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
}
