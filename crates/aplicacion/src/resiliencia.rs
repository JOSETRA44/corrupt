//! Política ante caídas y bloqueos. Es pura: decide, pero no espera ni descarga.
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Reintentar(Duration),
    /// La fuente rechaza al programa: insistir sería irrespetuoso e inútil.
    Bloqueado,
    NoExiste,
    Rendirse,
}

pub const INTENTOS: u32 = 4;
const ESPERA_MAXIMA: u64 = 60;

/// `estado` es el código HTTP, o `None` si no hubo respuesta.
pub fn decidir(estado: Option<u16>, intento: u32, retry_after: Option<u64>) -> Decision {
    match estado {
        Some(401 | 403) => return Decision::Bloqueado,
        Some(404 | 410) => return Decision::NoExiste,
        Some(429 | 500..=599) | None => {}
        Some(_) => return Decision::Rendirse,
    }
    if intento + 1 >= INTENTOS {
        return Decision::Rendirse;
    }
    match retry_after {
        // Si piden esperar demasiado, es mejor volver otro día que dejar colgado al usuario.
        Some(s) if s > ESPERA_MAXIMA => Decision::Rendirse,
        Some(s) => Decision::Reintentar(Duration::from_secs(s)),
        None => Decision::Reintentar(Duration::from_secs(2u64.pow(intento + 1))),
    }
}

/// DT-018: cuánto se deja de pedir a **todo el sitio** tras una respuesta, o `None` si la respuesta habla solo de
/// esa URL o es pasajera. El criterio:
/// - 401, 403 o una página de verificación humana: el sitio rechaza al programa. Pausa de `PAUSA_POR_BLOQUEO`.
/// - 429 que sigue tras los reintentos (o pide esperar más de un minuto): lo que pida el sitio, entre
///   `PAUSA_MINIMA_POR_RITMO` y `PAUSA_MAXIMA`; si no lo dice, `PAUSA_POR_RITMO`.
/// - 404 y 410 son de ese documento; 5xx y la falta de respuesta, de una caída pasajera: los cuenta el cortacircuito.
pub fn pausa_del_sitio(estado: Option<u16>, desafio: bool, retry_after: Option<u64>) -> Option<Duration> {
    if desafio {
        return Some(PAUSA_POR_BLOQUEO);
    }
    match estado {
        Some(401 | 403) => Some(PAUSA_POR_BLOQUEO),
        Some(429) => Some(retry_after.map_or(PAUSA_POR_RITMO,
            |s| Duration::from_secs(s).clamp(PAUSA_MINIMA_POR_RITMO, PAUSA_MAXIMA))),
        _ => None,
    }
}

/// No se sabe cuánto dura un rechazo (el del SEACE de 2026-12-30 seguía horas después): se vuelve otro día o, mientras
/// tanto, se usa el navegador de la persona.
pub const PAUSA_POR_BLOQUEO: Duration = Duration::from_secs(6 * 3600);
pub const PAUSA_POR_RITMO: Duration = Duration::from_secs(3600);
pub const PAUSA_MINIMA_POR_RITMO: Duration = Duration::from_secs(15 * 60);
pub const PAUSA_MAXIMA: Duration = Duration::from_secs(24 * 3600);

/// Corta el acceso a un sitio tras varias fallas seguidas.
#[derive(Debug, Default, Clone)]
pub struct Cortacircuito {
    fallas: u32,
}

impl Cortacircuito {
    /// Fallas seguidas que pausan un sitio; vale también para la cuenta compartida entre procesos (DT-017).
    pub const LIMITE: u32 = 3;
    pub fn abierto(&self) -> bool {
        self.fallas >= Self::LIMITE
    }
    pub fn registrar(&mut self, exito: bool) {
        self.fallas = if exito { 0 } else { self.fallas + 1 };
    }
}

/// Reconoce una página de verificación humana servida en lugar del archivo pedido.
pub fn parece_desafio(inicio: &[u8]) -> bool {
    let t = String::from_utf8_lossy(&inicio[..inicio.len().min(4096)]).to_lowercase();
    t.contains("<html")
        && ["captcha", "cf-challenge", "just a moment", "are you human", "_incapsula_"]
            .iter()
            .any(|m| t.contains(m))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_insiste_ante_un_bloqueo() {
        assert_eq!(decidir(Some(403), 0, None), Decision::Bloqueado);
    }

    #[test]
    fn la_espera_crece_y_termina() {
        assert_eq!(decidir(Some(503), 0, None), Decision::Reintentar(Duration::from_secs(2)));
        assert_eq!(decidir(None, 1, None), Decision::Reintentar(Duration::from_secs(4)));
        assert_eq!(decidir(None, INTENTOS - 1, None), Decision::Rendirse);
    }

    #[test]
    fn respeta_retry_after_razonable() {
        assert_eq!(decidir(Some(429), 0, Some(7)), Decision::Reintentar(Duration::from_secs(7)));
        assert_eq!(decidir(Some(429), 0, Some(9999)), Decision::Rendirse);
    }

    #[test]
    fn el_cortacircuito_abre_y_se_repone() {
        let mut c = Cortacircuito::default();
        (0..3).for_each(|_| c.registrar(false));
        assert!(c.abierto());
        c.registrar(true);
        assert!(!c.abierto());
    }

    #[test]
    fn distingue_un_captcha_de_un_pdf() {
        assert!(parece_desafio(b"<html><title>Just a moment...</title>"));
        assert!(!parece_desafio(b"%PDF-1.7 captcha"));
    }
}
