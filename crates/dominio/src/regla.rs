use crate::ErrorDominio;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Madurez {
    /// Sin precisión medida todavía.
    Experimental,
    /// Precisión medida sobre casos revisados a mano.
    Validada,
}

/// Umbral de una regla. Solo tipos simples: se insertan en SQL ya escapados.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Parametro {
    Entero(i64),
    Decimal(f64),
    Texto(String),
    Lista(Vec<String>),
}

impl Parametro {
    fn sql(&self) -> String {
        let texto = |t: &str| format!("'{}'", t.replace('\'', "''"));
        match self {
            Self::Entero(n) => n.to_string(),
            Self::Decimal(n) => n.to_string(),
            Self::Texto(t) => texto(t),
            Self::Lista(l) => {
                format!("({})", l.iter().map(|t| texto(t)).collect::<Vec<_>>().join(", "))
            }
        }
    }
}

/// Ficha pública de una regla. La consulta vive en un archivo `.sql` contiguo.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Regla {
    pub id: String,
    pub version: u32,
    pub titulo: String,
    /// La alerta, formulada como pregunta.
    pub pregunta: String,
    pub madurez: Madurez,
    /// Aporte de la señal al orden de revisión, de 1 a 5.
    pub peso: u8,
    /// Norma de la Ley 32069, que rige los procedimientos convocados desde el 22-04-2025.
    pub norma: String,
    /// DT-020: la misma norma en el TUO de la Ley 30225, que rige lo convocado antes (Cuarta Disposición
    /// Complementaria Transitoria de la Ley 32069).
    #[serde(default)]
    pub norma_anterior: Option<String>,
    pub referencia: String,
    pub explicaciones_inocentes: Vec<String>,
    pub como_verificar: Vec<String>,
    /// Fuentes sin las cuales la regla no puede opinar: todas las que lee, `oece` incluida si toca sus tablas.
    #[serde(default)]
    pub requiere: Vec<String>,
    #[serde(default)]
    pub limites: Vec<String>,
    #[serde(default)]
    pub parametros: BTreeMap<String, Parametro>,
    #[serde(skip)]
    pub sql: String,
}

/// Primer día de vigencia de la Ley 32069 (DT-007).
pub const VIGENCIA_LEY_32069: &str = "2025-04-22";

impl Regla {
    /// DT-020: la norma que corresponde a un procedimiento convocado en `convocatoria` (AAAA-MM-DD).
    pub fn norma_para(&self, convocatoria: Option<&str>) -> &str {
        match (convocatoria, self.norma_anterior.as_deref()) {
            // Las fechas AAAA-MM-DD se ordenan como texto.
            (Some(f), Some(anterior)) if f < VIGENCIA_LEY_32069 => anterior,
            _ => &self.norma,
        }
    }

    /// Sustituye `{{parametro}}` y exige que todo lo declarado se use, y viceversa.
    pub fn consulta(&self) -> Result<String, ErrorDominio> {
        let error = |motivo: String| ErrorDominio::Regla { regla: self.id.clone(), motivo };
        let mut sql = self.sql.clone();
        for (nombre, valor) in &self.parametros {
            let marca = format!("{{{{{nombre}}}}}");
            if !sql.contains(&marca) {
                return Err(error(format!("el parámetro «{nombre}» no se usa")));
            }
            sql = sql.replace(&marca, &valor.sql());
        }
        if let Some(i) = sql.find("{{") {
            let resto: String = sql[i..].chars().take(30).collect();
            return Err(error(format!("parámetro sin definir cerca de «{resto}»")));
        }
        Ok(sql)
    }

    pub fn validar(&self) -> Result<(), ErrorDominio> {
        let error = |m: &str| Err(ErrorDominio::Regla { regla: self.id.clone(), motivo: m.into() });
        if !(1..=5).contains(&self.peso) {
            return error("el peso va de 1 a 5");
        }
        if self.explicaciones_inocentes.is_empty() || self.como_verificar.is_empty() {
            return error("faltan explicaciones inocentes o pasos de verificación (Constitución II.3)");
        }
        if self.requiere.is_empty() {
            return error("declara en «requiere» las fuentes que lee: sin ellas diría «sin alerta» en vez de «no disponible» (Constitución I.2)");
        }
        if !self.pregunta.trim_end().ends_with('?') {
            return error("la pregunta debe terminar en «?» (Constitución II.2)");
        }
        self.consulta().map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn regla(sql: &str, parametros: &[(&str, Parametro)]) -> Regla {
        Regla {
            id: "x".into(), version: 1, titulo: "t".into(), pregunta: "¿p?".into(),
            madurez: Madurez::Experimental, peso: 1, norma: "n".into(), norma_anterior: None, referencia: "r".into(),
            explicaciones_inocentes: vec!["e".into()], como_verificar: vec!["v".into()],
            requiere: vec!["oece".into()], limites: vec![], sql: sql.into(),
            parametros: parametros.iter().map(|(k, v)| ((*k).to_owned(), v.clone())).collect(),
        }
    }

    /// DT-020: lo convocado antes del 22-04-2025 se rige por la ley anterior, y su ficha debe citarla.
    #[test]
    fn la_norma_depende_de_la_fecha_de_convocatoria() {
        let mut r = regla("SELECT 1", &[]);
        r.norma = "Ley 32069, artículo 34".into();
        r.norma_anterior = Some("TUO de la Ley 30225, artículo 5.1.a".into());
        assert_eq!(r.norma_para(Some("2024-06-01")), "TUO de la Ley 30225, artículo 5.1.a");
        assert_eq!(r.norma_para(Some("2025-04-21")), "TUO de la Ley 30225, artículo 5.1.a", "el último día de la ley anterior");
        assert_eq!(r.norma_para(Some("2025-04-22")), "Ley 32069, artículo 34", "el primer día de la ley nueva");
        assert_eq!(r.norma_para(None), "Ley 32069, artículo 34", "sin fecha, la vigente");
        r.norma_anterior = None;
        assert_eq!(r.norma_para(Some("2024-06-01")), "Ley 32069, artículo 34");
    }

    #[test]
    fn escapa_textos_y_listas() {
        let r = regla(
            "a > {{n}} AND b IN {{l}}",
            &[("n", Parametro::Entero(3)), ("l", Parametro::Lista(vec!["O'Higgins".into(), "b".into()]))],
        );
        assert_eq!(r.consulta().unwrap(), "a > 3 AND b IN ('O''Higgins', 'b')");
    }

    #[test]
    fn detecta_parametros_sobrantes_y_faltantes() {
        assert!(regla("SELECT 1", &[("n", Parametro::Entero(3))]).consulta().is_err());
        assert!(regla("SELECT {{n}}", &[]).consulta().is_err());
    }

    #[test]
    fn la_constitucion_exige_explicaciones_y_pregunta() {
        let mut r = regla("SELECT 1", &[]);
        assert!(r.validar().is_ok());
        r.pregunta = "Es corrupto".into();
        assert!(r.validar().is_err());
        r.pregunta = "¿p?".into();
        r.explicaciones_inocentes.clear();
        assert!(r.validar().is_err());
    }

    /// Sin fuentes declaradas, la regla correría aunque faltaran sus datos (Constitución I.2).
    #[test]
    fn toda_regla_declara_al_menos_una_fuente() {
        let mut r = regla("SELECT 1", &[]);
        assert!(r.validar().is_ok());
        r.requiere.clear();
        assert!(r.validar().is_err());
    }
}
