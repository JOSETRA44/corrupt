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
    /// El archivo ya se cargó y puede borrarse.
    fn liberar(&self, _archivo: &std::path::Path) {}
}

/// Almacén analítico local.
pub trait Almacen {
    fn huella_cargada(&self, mes: Mes) -> Resultado<Option<String>>;
    /// Reemplaza el mes de forma atómica y verifica el contenido contra la huella.
    fn cargar_mes(&mut self, mes: Mes, archivo: &std::path::Path, huella: &str) -> Resultado<u64>;
    /// Ejecuta una regla y reemplaza sus alertas. Devuelve cuántas quedaron.
    fn evaluar(&mut self, regla: &Regla) -> Resultado<u64>;
    /// Fuentes que la regla necesita y no están cargadas: sin ellas, «0 alertas» sería engañoso.
    fn faltantes(&self, regla: &Regla) -> Resultado<Vec<String>> {
        let mut faltan = vec![];
        // Solo lo que la regla declara: fraccionamiento corre con órdenes sin el OECE (DT-003).
        for f in &regla.requiere {
            if self.filas("SELECT 1 AS x FROM archivo_fuente WHERE split_part(nombre, '-', 1) = $1 LIMIT 1", &[f.as_str()])?.is_empty() {
                faltan.push(f.clone());
            }
        }
        Ok(faltan)
    }
    fn filas(&self, sql: &str, parametros: &[&str]) -> Resultado<Vec<Fila>>;
}
