use crate::ErrorDominio;
use std::{fmt, str::FromStr};

/// Mes calendario; es la unidad de carga del OECE.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Mes {
    pub anio: u16,
    pub mes: u8,
}

impl Mes {
    pub fn siguiente(self) -> Self {
        if self.mes == 12 {
            Self { anio: self.anio + 1, mes: 1 }
        } else {
            Self { mes: self.mes + 1, ..self }
        }
    }

    pub fn rango(desde: Self, hasta: Self) -> impl Iterator<Item = Self> {
        std::iter::successors(Some(desde), |m| Some(m.siguiente())).take_while(move |m| *m <= hasta)
    }
}

impl FromStr for Mes {
    type Err = ErrorDominio;
    fn from_str(t: &str) -> Result<Self, Self::Err> {
        let error = || ErrorDominio::Mes(t.to_owned());
        let (a, m) = t.split_once('-').ok_or_else(error)?;
        let anio: u16 = a.parse().map_err(|_| error())?;
        let mes: u8 = m.parse().map_err(|_| error())?;
        if (2004..=2100).contains(&anio) && (1..=12).contains(&mes) {
            Ok(Self { anio, mes })
        } else {
            Err(error())
        }
    }
}

impl fmt::Display for Mes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{:02}", self.anio, self.mes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_rango_cruza_el_anio() {
        let r: Vec<String> = Mes::rango("2025-11".parse().unwrap(), "2026-02".parse().unwrap())
            .map(|m| m.to_string())
            .collect();
        assert_eq!(r, ["2025-11", "2025-12", "2026-01", "2026-02"]);
    }

    #[test]
    fn rechaza_meses_imposibles() {
        for t in ["2026-13", "2026", "26-01", "x-1"] {
            assert!(t.parse::<Mes>().is_err(), "{t}");
        }
    }
}
