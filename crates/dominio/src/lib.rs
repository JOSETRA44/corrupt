//! Conceptos del negocio. No conoce red, disco ni base de datos.
mod mes;
mod regla;
mod ruc;

pub use mes::Mes;
pub use regla::{Madurez, Parametro, Regla};
pub use ruc::Ruc;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ErrorDominio {
    #[error("«{0}» no es un RUC válido: deben ser 11 dígitos con dígito verificador correcto")]
    Ruc(String),
    #[error("«{0}» no es un mes válido: usa AAAA-MM, por ejemplo 2026-11")]
    Mes(String),
    #[error("regla «{regla}»: {motivo}")]
    Regla { regla: String, motivo: String },
}
