//! Adaptadores: red, archivos, DuckDB y PDFium.
mod almacen;
mod conosce;
mod doc;
mod documentos;
mod http;
mod imagen;
mod ocds;
mod ocr;
mod oece;
mod reglas;
mod rutas;
mod visitas;

pub use almacen::AlmacenDuck;
pub use conosce::{es_cambio_de_fuente, Conosce};
pub use documentos::{Documentos, Lectura};
pub use http::Cliente;
pub use oece::Oece;
pub use reglas::cargar as cargar_reglas;
pub use rutas::Rutas;
pub use visitas::CargaVisitas;

use sha2::{Digest, Sha256};
use std::io::{Read, Result};

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Lector que calcula el SHA-256 de lo que pasa por él, sin guardar el contenido.
pub(crate) struct LectorHash<R> {
    interior: R,
    hash: Sha256,
}

impl<R: Read> LectorHash<R> {
    pub fn new(interior: R) -> Self {
        Self { interior, hash: Sha256::new() }
    }
    /// Consume lo que quede y devuelve la huella del flujo completo.
    pub fn terminar(mut self) -> Result<String> {
        std::io::copy(&mut self, &mut std::io::sink())?;
        Ok(hex(&self.hash.finalize()))
    }
}

impl<R: Read> Read for LectorHash<R> {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        let n = self.interior.read(buf)?;
        self.hash.update(&buf[..n]);
        Ok(n)
    }
}
