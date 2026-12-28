//! Casos de uso e interfaces. La infraestructura implementa estos contratos.
mod error;
mod expediente;
pub mod resiliencia;
mod sincronizar;

pub use error::{Codigo, Falla, Resultado};
pub use expediente::{informe_md, solicitud_md, DatosSolicitud};
pub use sincronizar::{sincronizar, ResumenCarga, Resumen};

use corrup_dominio::{Mes, Regla};
use serde_json::{Map, Value};

pub type Fila = Map<String, Value>;

/// Una fuente que publica contrataciones por mes.
pub trait FuenteMensual {
    /// Huella oficial del mes; `None` si el mes aún no se publica.
    fn huella(&self, mes: Mes) -> Resultado<Option<String>>;
    /// Descarga (o reutiliza) el archivo del mes.
    fn obtener(&self, mes: Mes, huella: &str) -> Resultado<std::path::PathBuf>;
}

/// Almacén analítico local.
pub trait Almacen {
    fn huella_cargada(&self, mes: Mes) -> Resultado<Option<String>>;
    /// Reemplaza el mes de forma atómica y verifica el contenido contra la huella.
    fn cargar_mes(&mut self, mes: Mes, archivo: &std::path::Path, huella: &str) -> Resultado<u64>;
    /// Ejecuta una regla y reemplaza sus alertas. Devuelve cuántas quedaron.
    fn evaluar(&mut self, regla: &Regla) -> Resultado<u64>;
    fn filas(&self, sql: &str, parametros: &[&str]) -> Resultado<Vec<Fila>>;
}
