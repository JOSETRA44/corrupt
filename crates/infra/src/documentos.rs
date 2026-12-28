//! Documentos del expediente: copia local con huella y texto por página.
use crate::{hex, Cliente, Rutas};
use corrup_aplicacion::{Codigo, Falla, Resultado};
use pdfium_render::prelude::Pdfium;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fs, path::{Path, PathBuf}, time::{SystemTime, UNIX_EPOCH}};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lectura {
    pub url: String,
    pub sha256: String,
    /// Segundos desde 1970 (UTC).
    pub obtenido: u64,
    /// `descarga` o `navegador` (archivo aportado por el usuario).
    pub via: String,
    pub archivo: PathBuf,
    /// `texto`, `escaneado` (requiere OCR) o `no_pdf`.
    pub estado: String,
    pub paginas: Vec<String>,
}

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
        let pdf = bytes.starts_with(b"%PDF");
        // El nombre es la huella: una versión nueva nunca pisa a la anterior.
        let archivo = self.rutas.documentos().join(format!("{sha256}.{}", if pdf { "pdf" } else { "bin" }));
        if !archivo.exists() {
            fs::write(&archivo, &bytes).map_err(Falla::interna)?;
        }
        let paginas = if pdf { texto(&bytes)? } else { vec![] };
        let letras: usize = paginas.iter().map(|p| p.trim().chars().count()).sum();
        let estado = match (pdf, letras >= 40 * paginas.len().max(1)) {
            (false, _) => "no_pdf",
            (true, true) => "texto",
            (true, false) => "escaneado",
        };
        let l = Lectura {
            url: url.into(), sha256, archivo, estado: estado.into(), paginas,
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
        let junto = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)).unwrap_or_default();
        Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path(&junto))
            .map(Pdfium::new).map_err(|e| e.to_string())
    }).as_ref().map_err(|e| Falla::new(Codigo::Internal, format!("no pude iniciar PDFium: {e}"),
        "Ejecuta scripts/preparar.ps1 y vuelve a compilar: pdfium.dll debe estar junto al programa."))
}

fn texto(bytes: &[u8]) -> Resultado<Vec<String>> {
    let malo = |e: pdfium_render::prelude::PdfiumError| Falla::new(Codigo::Api, format!("PDF ilegible: {e}"),
        "Ábrelo en tu navegador para comprobar si está dañado o protegido.");
    let doc = motor()?.load_pdf_from_byte_slice(bytes, None).map_err(malo)?;
    doc.pages().iter().map(|p| p.text().map(|t| t.all()).map_err(malo)).collect()
}
