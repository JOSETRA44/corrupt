use crate::ErrorDominio;
use std::{fmt, str::FromStr};

/// RUC peruano con dígito verificador comprobado.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Ruc(String);

impl Ruc {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for Ruc {
    type Err = ErrorDominio;

    /// Acepta también el prefijo que usa el OECE: `PE-RUC-20507634479`.
    fn from_str(texto: &str) -> Result<Self, Self::Err> {
        let limpio = texto.trim();
        let limpio = limpio.strip_prefix("PE-RUC-").unwrap_or(limpio);
        let error = || ErrorDominio::Ruc(texto.to_owned());
        if limpio.len() != 11 || !limpio.bytes().all(|b| b.is_ascii_digit()) {
            return Err(error());
        }
        let digitos: Vec<u32> = limpio.bytes().map(|b| u32::from(b - b'0')).collect();
        const PESOS: [u32; 10] = [5, 4, 3, 2, 7, 6, 5, 4, 3, 2];
        let suma: u32 = PESOS.iter().zip(&digitos).map(|(p, d)| p * d).sum();
        let verificador = (11 - suma % 11) % 10;
        if verificador == digitos[10] {
            Ok(Self(limpio.to_owned()))
        } else {
            Err(error())
        }
    }
}

impl fmt::Display for Ruc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acepta_ruc_reales_con_y_sin_prefijo() {
        for r in ["20507634479", "PE-RUC-20505208626", " 20131312955 "] {
            assert!(r.parse::<Ruc>().is_ok(), "{r}");
        }
    }

    #[test]
    fn rechaza_digito_errado_longitud_y_codigos_de_consorcio() {
        for r in ["20507634478", "2050763447", "PE-RUC-L000123", ""] {
            assert!(r.parse::<Ruc>().is_err(), "{r}");
        }
    }
}
