use serde::Serialize;

pub type Resultado<T> = Result<T, Falla>;

/// Códigos del contrato ARSENAL-SPEC §1 y §2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Codigo {
    Usage,
    NotFound,
    Auth,
    RateLimit,
    Network,
    Api,
    Internal,
}

impl Codigo {
    pub fn salida(self) -> i32 {
        match self {
            Self::Api | Self::Internal => 1,
            Self::Usage => 2,
            Self::NotFound => 3,
            Self::Auth => 4,
            Self::RateLimit => 5,
            Self::Network => 6,
        }
    }
}

/// Todo error dice qué pasó y cuál es el siguiente paso.
#[derive(Debug, Clone, Serialize, thiserror::Error)]
#[error("{message}")]
pub struct Falla {
    pub code: Codigo,
    pub message: String,
    pub hint: String,
}

impl Falla {
    pub fn new(code: Codigo, message: impl Into<String>, hint: impl Into<String>) -> Self {
        Self { code, message: message.into(), hint: hint.into() }
    }
    pub fn interna(e: impl std::fmt::Display) -> Self {
        Self::new(Codigo::Internal, e.to_string(), "Es un fallo del programa: repórtalo con el comando usado.")
    }
}

impl From<corrup_dominio::ErrorDominio> for Falla {
    fn from(e: corrup_dominio::ErrorDominio) -> Self {
        Self::new(Codigo::Usage, e.to_string(), "Corrige el valor y vuelve a intentar.")
    }
}
