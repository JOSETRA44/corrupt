//! SPEC-0019, CA-7: lo que la persona concluyó de un caso. Un archivo de texto en su equipo al que solo se añaden líneas:
//! la base de datos queda de solo lectura y volver a analizar no borra el trabajo hecho.
use crate::{salida::ahora, servicio::Servicio};
use corrup_aplicacion::{Almacen, Codigo, Falla, Resultado};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, io::Write, path::PathBuf};

pub const VEREDICTOS: [&str; 3] = ["en_pie", "explicada", "dudosa"];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Revision {
    /// OCID del proceso, o `id` de la alerta si es de órdenes.
    pub clave: String,
    pub veredicto: String,
    #[serde(default)]
    pub nota: String,
    #[serde(default)]
    pub reglas: String,
    #[serde(default)]
    pub entidad: String,
    #[serde(default)]
    pub cuando: String,
}

impl Servicio {
    fn archivo_revisiones(&self) -> PathBuf {
        self.rutas.base.join("revisiones.jsonl")
    }

    /// La última revisión de cada caso. Una línea ilegible es un error: callarla sería perder trabajo de la persona.
    pub fn revisiones(&self) -> Resultado<BTreeMap<String, Revision>> {
        let ruta = self.archivo_revisiones();
        if !ruta.exists() { return Ok(BTreeMap::new()); }
        let texto = fs::read_to_string(&ruta).map_err(Falla::interna)?;
        let mut m = BTreeMap::new();
        for (i, l) in texto.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
            let r: Revision = serde_json::from_str(l).map_err(|e| Falla::new(Codigo::Internal,
                format!("{}, línea {}: {e}", ruta.display(), i + 1), "Corrige o borra esa línea con un editor de texto."))?;
            m.insert(r.clave.clone(), r);
        }
        Ok(m)
    }

    /// Anota un caso por su clave. Una clave que no existe se rechaza: sería una nota que nadie vuelve a encontrar.
    pub fn revisar_caso(&self, clave: &str, veredicto: String, nota: String) -> Resultado<Revision> {
        let f = self.db()?.filas("SELECT any_value(entidad) AS entidad, string_agg(DISTINCT regla, ', ' ORDER BY regla) AS reglas
            FROM alerta WHERE ocid = $1 OR id = $1 HAVING count(*) > 0", &[clave.trim()])?;
        let Some(f) = f.first() else {
            return Err(Falla::new(Codigo::NotFound, format!("no hay un caso con la clave «{clave}»"), "Usa la «clave» que devuelve: corrup alertas"));
        };
        let de = |k: &str| f[k].as_str().unwrap_or_default().to_owned();
        self.revisar(Revision { clave: clave.trim().to_owned(), veredicto, nota, reglas: de("reglas"), entidad: de("entidad"), cuando: String::new() })
    }

    pub fn revisar(&self, mut r: Revision) -> Resultado<Revision> {
        if !VEREDICTOS.contains(&r.veredicto.as_str()) {
            return Err(Falla::new(Codigo::Usage, format!("veredicto desconocido: «{}»", r.veredicto), "Usa en_pie, explicada o dudosa."));
        }
        r.cuando = ahora();
        let linea = serde_json::to_string(&r).map_err(Falla::interna)?;
        let mut f = fs::OpenOptions::new().create(true).append(true).open(self.archivo_revisiones()).map_err(Falla::interna)?;
        writeln!(f, "{linea}").map_err(Falla::interna)?;
        Ok(r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use corrup_infra::Rutas;

    #[test]
    fn la_ultima_revision_manda_y_una_linea_rota_no_se_calla() {
        let dir = std::env::temp_dir().join(format!("corrup-revisiones-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let s = Servicio { rutas: Rutas { base: dir.clone() }, reglas_propias: None };
        assert!(s.revisiones().unwrap().is_empty());
        let r = |v: &str, n: &str| Revision { clave: "a1".into(), veredicto: v.into(), nota: n.into(), reglas: String::new(), entidad: String::new(), cuando: String::new() };
        s.revisar(r("dudosa", "")).unwrap();
        s.revisar(r("en_pie", "leí las órdenes\n«iguales»")).unwrap();
        assert!(s.revisar(r("culpable", "")).is_err(), "el programa no ofrece un veredicto de culpa");
        let m = s.revisiones().unwrap();
        assert_eq!((m.len(), m["a1"].veredicto.as_str(), m["a1"].nota.as_str()), (1, "en_pie", "leí las órdenes\n«iguales»"));
        fs::write(dir.join("revisiones.jsonl"), "{roto\n").unwrap();
        assert!(s.revisiones().unwrap_err().message.contains("línea 1"));
        let _ = fs::remove_dir_all(&dir);
    }
}
