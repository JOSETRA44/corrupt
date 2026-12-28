use crate::{Cliente, Rutas};
use corrup_aplicacion::{Codigo, Falla, FuenteMensual, Resultado};
use corrup_dominio::Mes;
use std::path::{Path, PathBuf};

const API: &str = "https://contratacionesabiertas.oece.gob.pe/api/v1/file/seace_v3";

/// Descarga masiva oficial del Portal de Contrataciones Abiertas.
pub struct Oece<'a> {
    pub http: &'a Cliente,
    pub rutas: &'a Rutas,
}

impl Oece<'_> {
    pub fn url(mes: Mes) -> String {
        format!("{API}/json/{}/{:02}/", mes.anio, mes.mes)
    }
}

impl FuenteMensual for Oece<'_> {
    fn huella(&self, mes: Mes) -> Resultado<Option<String>> {
        match self.http.texto(&format!("{API}/sha/{}/{:02}/", mes.anio, mes.mes)) {
            Ok(t) => {
                let h = t.split_whitespace().next().unwrap_or_default().to_lowercase();
                if h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()) {
                    Ok(Some(h))
                } else {
                    Err(Falla::new(Codigo::Api, format!("{mes}: el OECE devolvió una huella irreconocible"),
                        "La fuente pudo cambiar de formato: revisa el portal."))
                }
            }
            Err(e) if e.code == Codigo::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }

    fn obtener(&self, mes: Mes, huella: &str) -> Resultado<PathBuf> {
        // La huella en el nombre evita mezclar versiones y continuar un parcial ajeno.
        let destino = self.rutas.fuentes().join(format!("oece-{mes}-{}.zip", &huella[..12]));
        if !destino.exists() {
            self.http.descargar(&Self::url(mes), &destino)?;
        }
        Ok(destino)
    }

    /// La base ya guarda los datos con su URL, fecha y huella; el ZIP solo ocuparía disco.
    fn liberar(&self, archivo: &Path) {
        let _ = std::fs::remove_file(archivo);
    }
}
