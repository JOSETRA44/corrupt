use corrup_aplicacion::{Codigo, Falla, Resultado};
use corrup_dominio::Regla;
use include_dir::{include_dir, Dir};
use std::{collections::BTreeMap, path::Path};

static INCLUIDAS: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../reglas");

/// Carga las reglas del programa y, si se indica, las de una carpeta propia (que tienen prioridad).
pub fn cargar(propias: Option<&Path>) -> Resultado<Vec<Regla>> {
    let mut archivos: BTreeMap<String, String> = INCLUIDAS
        .files()
        .filter_map(|f| Some((f.path().to_str()?.to_owned(), f.contents_utf8()?.to_owned())))
        .collect();
    if let Some(c) = propias {
        let leer = |e: std::io::Error| Falla::new(Codigo::Usage, format!("{}: {e}", c.display()), "Revisa la carpeta de reglas.");
        for e in std::fs::read_dir(c).map_err(leer)? {
            let p = e.map_err(leer)?.path();
            if p.extension().is_some_and(|x| x == "toml" || x == "sql") {
                let nombre = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
                archivos.insert(nombre, std::fs::read_to_string(&p).map_err(leer)?);
            }
        }
    }
    archivos
        .iter()
        .filter_map(|(n, t)| Some((n.strip_suffix(".toml")?, t)))
        .map(|(id, texto)| {
            let falla = |m: String| Falla::new(Codigo::Usage, format!("regla «{id}»: {m}"), "Corrige los archivos de la regla.");
            let mut r: Regla = toml::from_str(texto).map_err(|e| falla(e.to_string()))?;
            if r.id != id {
                return Err(falla("el id debe coincidir con el nombre del archivo".into()));
            }
            r.sql = archivos.get(&format!("{id}.sql")).ok_or_else(|| falla("falta su archivo .sql".into()))?.clone();
            r.validar()?;
            Ok(r)
        })
        .collect()
}
