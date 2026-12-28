//! Lectura en flujo del paquete OCDS mensual: cada proceso se convierte y se suelta.
use serde::de::{DeserializeSeed, Deserializer, Error, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::Deserialize;
use std::{fmt, io::Read};

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Valor {
    pub amount: Option<f64>,
    #[serde(rename = "amount_PEN")]
    pub amount_pen: Option<f64>,
    pub currency: Option<String>,
}
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Ref {
    pub id: String,
    pub name: Option<String>,
}
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Clase {
    pub id: String,
    pub scheme: Option<String>,
}
#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Item {
    pub description: Option<String>,
    pub status_details: Option<String>,
    pub classification: Option<Clase>,
    pub additional_classifications: Vec<Clase>,
    pub quantity: Option<f64>,
    pub unit: Option<Ref>,
    pub total_value: Option<Valor>,
}
#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Documento {
    pub document_type: Option<String>,
    pub title: Option<String>,
    pub url: Option<String>,
    pub format: Option<String>,
    pub date_published: Option<String>,
}
#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Convocatoria {
    pub title: Option<String>,
    pub description: Option<String>,
    pub procurement_method_details: Option<String>,
    pub main_procurement_category: Option<String>,
    pub date_published: Option<String>,
    pub value: Option<Valor>,
    pub items: Vec<Item>,
    pub documents: Vec<Documento>,
    pub tenderers: Vec<Ref>,
    pub number_of_tenderers: Option<i32>,
}
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Adjudicacion {
    pub id: String,
    pub value: Option<Valor>,
    pub date: Option<String>,
    pub suppliers: Vec<Ref>,
}
#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Periodo {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}
#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Ejecucion {
    pub final_value: Option<Valor>,
}
#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Contrato {
    pub id: String,
    #[serde(rename = "awardID")]
    pub award_id: Option<String>,
    pub title: Option<String>,
    pub value: Option<Valor>,
    pub date_signed: Option<String>,
    pub period: Option<Periodo>,
    pub documents: Vec<Documento>,
    pub implementation: Option<Ejecucion>,
}
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Direccion {
    pub department: Option<String>,
}
#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Parte {
    pub id: String,
    pub additional_identifiers: Vec<Clase>,
    pub address: Option<Direccion>,
}
#[derive(Deserialize)]
pub struct Proceso {
    pub ocid: String,
    #[serde(default)]
    pub buyer: Ref,
    #[serde(default)]
    pub tender: Convocatoria,
    #[serde(default)]
    pub awards: Vec<Adjudicacion>,
    #[serde(default)]
    pub contracts: Vec<Contrato>,
    #[serde(default)]
    pub parties: Vec<Parte>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Registro {
    compiled_release: Proceso,
}

/// Llama a `usar` por cada proceso, sin acumularlos en memoria.
pub fn leer<R: Read, F: FnMut(Proceso) -> Result<(), String>>(r: R, mut usar: F) -> serde_json::Result<u64> {
    let mut d = serde_json::Deserializer::from_reader(r);
    let n = d.deserialize_map(Paquete(&mut usar))?;
    d.end()?;
    Ok(n)
}

struct Paquete<'a, F>(&'a mut F);
impl<'de, F: FnMut(Proceso) -> Result<(), String>> Visitor<'de> for Paquete<'_, F> {
    type Value = u64;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("un paquete OCDS con «records»")
    }
    fn visit_map<M: MapAccess<'de>>(self, mut m: M) -> Result<u64, M::Error> {
        let mut n = None;
        while let Some(clave) = m.next_key::<String>()? {
            if clave == "records" {
                n = Some(m.next_value_seed(Registros(&mut *self.0))?);
            } else {
                m.next_value::<IgnoredAny>()?;
            }
        }
        // Un cambio de formato debe notarse, no pasar como un mes vacío.
        n.ok_or_else(|| M::Error::missing_field("records"))
    }
}

struct Registros<'a, F>(&'a mut F);
impl<'de, F: FnMut(Proceso) -> Result<(), String>> DeserializeSeed<'de> for Registros<'_, F> {
    type Value = u64;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<u64, D::Error> {
        d.deserialize_seq(self)
    }
}
impl<'de, F: FnMut(Proceso) -> Result<(), String>> Visitor<'de> for Registros<'_, F> {
    type Value = u64;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("una lista de registros")
    }
    fn visit_seq<S: SeqAccess<'de>>(self, mut s: S) -> Result<u64, S::Error> {
        let mut n = 0;
        while let Some(r) = s.next_element::<Registro>()? {
            (self.0)(r.compiled_release).map_err(S::Error::custom)?;
            n += 1;
        }
        Ok(n)
    }
}

/// El OECE reemplaza la identidad de quien se inscribió y no ofertó por texto al azar.
pub fn identificado(id: &str) -> bool {
    id.strip_prefix("PE-RUC-").is_some_and(|r| {
        let r = r.strip_prefix('L').unwrap_or(r);
        r.len() >= 5 && r.bytes().all(|b| b.is_ascii_digit())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_registros_e_ignora_lo_demas() {
        let j = br#"{"uri":"x","records":[{"ocid":"a","releases":[],"compiledRelease":{"ocid":"a",
            "tender":{"numberOfTenderers":2,"nuevo":{"x":1}}}}],"z":[1]}"#;
        let mut v = vec![];
        assert_eq!(leer(&j[..], |p| { v.push((p.ocid, p.tender.number_of_tenderers)); Ok(()) }).unwrap(), 1);
        assert_eq!(v, [("a".to_owned(), Some(2))]);
    }

    #[test]
    fn un_formato_desconocido_es_un_error() {
        assert!(leer(&br#"{"datos":[]}"#[..], |_| Ok(())).is_err());
    }

    #[test]
    fn separa_postores_de_inscritos_anonimos() {
        assert!(identificado("PE-RUC-20507634479") && identificado("PE-RUC-L01234"));
        assert!(!identificado("PE-RUC-qmFMKBWwFc"));
    }
}
