//! La documentación guía a quien continúa el proyecto: si cita algo que ya no existe, falla aquí.
use std::{fs, path::{Path, PathBuf}};

fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn archivos(carpeta: &Path, ext: &str) -> Vec<PathBuf> {
    fs::read_dir(carpeta).unwrap().map(|e| e.unwrap().path()).flat_map(|p| {
        if p.is_dir() { archivos(&p, ext) } else if p.extension().is_some_and(|x| x == ext) { vec![p] } else { vec![] }
    }).collect()
}

fn documentos() -> Vec<PathBuf> {
    let mut v = archivos(&raiz().join("docs"), "md");
    v.extend(fs::read_dir(raiz()).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "md")));
    v
}

#[test]
fn los_enlaces_llevan_a_un_archivo() {
    let (mut rotos, mut vistos) = (vec![], 0);
    for doc in documentos() {
        for destino in fs::read_to_string(&doc).unwrap().split("](").skip(1).filter_map(|r| r.split(')').next()) {
            let archivo = destino.split('#').next().unwrap();
            if archivo.is_empty() || destino.contains("://") { continue; }
            vistos += 1;
            if !doc.parent().unwrap().join(archivo).exists() { rotos.push(format!("{} -> {destino}", doc.display())); }
        }
    }
    assert!(rotos.is_empty(), "enlaces rotos: {rotos:#?}");
    assert!(vistos > 30, "solo encontré {vistos} enlaces: ¿cambió la forma de escribirlos?");
}

#[test]
fn las_pruebas_citadas_existen() {
    let codigo: String = archivos(&raiz().join("crates"), "rs").iter().map(|p| fs::read_to_string(p).unwrap()).collect();
    let texto = fs::read_to_string(raiz().join("docs/invariantes.md")).unwrap();
    let mut vistas = 0;
    // La última columna de cada fila con prueba automática.
    for fila in texto.split("## Sin prueba").next().unwrap().lines().filter(|l| l.starts_with("| INV-")) {
        for nombre in fila.trim_end_matches(" |").rsplit(" | ").next().unwrap().split('`').skip(1).step_by(2) {
            vistas += 1;
            assert!(codigo.contains(&format!("fn {nombre}()")), "{nombre} no existe: {fila}");
        }
    }
    assert!(vistas >= 14, "solo encontré {vistas} pruebas citadas");
}

#[test]
fn el_readme_nombra_todas_las_reglas() {
    let readme = fs::read_to_string(raiz().join("README.md")).unwrap();
    let reglas = archivos(&raiz().join("reglas"), "toml");
    assert!(!reglas.is_empty());
    for r in reglas {
        let id = r.file_stem().unwrap().to_string_lossy().into_owned();
        assert!(readme.contains(&format!("| `{id}` |")), "falta {id} en el README");
    }
}
