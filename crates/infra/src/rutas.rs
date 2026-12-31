use corrup_aplicacion::{Falla, Resultado};
use std::path::PathBuf;

/// Carpeta de datos: `CORRUP_HOME`, o la carpeta local del usuario.
#[derive(Debug, Clone)]
pub struct Rutas {
    pub base: PathBuf,
}

impl Rutas {
    pub fn del_sistema() -> Resultado<Self> {
        let var = |n: &str| std::env::var_os(n).map(PathBuf::from);
        let base = var("CORRUP_HOME")
            .or_else(|| var("LOCALAPPDATA").map(|p| p.join("corrup")))
            .or_else(|| var("HOME").map(|p| p.join(".local/share/corrup")))
            .ok_or_else(|| Falla::interna("no encuentro la carpeta del usuario; define CORRUP_HOME"))?;
        for sub in ["fuentes", "documentos"] {
            std::fs::create_dir_all(base.join(sub)).map_err(Falla::interna)?;
        }
        Ok(Self { base })
    }
    pub fn base_datos(&self) -> PathBuf {
        self.base.join("corrup.duckdb")
    }
    pub fn fuentes(&self) -> PathBuf {
        self.base.join("fuentes")
    }
    pub fn documentos(&self) -> PathBuf {
        self.base.join("documentos")
    }
    /// Turnos por sitio que comparten todos los procesos de `corrup` del equipo (DT-001).
    pub fn ritmo(&self) -> PathBuf {
        self.base.join("ritmo")
    }
}
