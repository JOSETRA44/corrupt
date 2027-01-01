//! Pone DuckDB y PDFium (`.dll` en Windows, `.so` en Linux) junto al ejecutable y al alcance de las pruebas.
use std::{env, fs, path::Path};

fn main() {
    let raiz = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../..");
    let salida = env::var("OUT_DIR").unwrap();
    let perfil = env::var("PROFILE").unwrap();
    let salida = Path::new(&salida);
    // `cargo test` y `cargo run` añaden al PATH las rutas de enlace que están dentro de target/.
    println!("cargo:rustc-link-search=native={}", salida.display());
    println!("cargo:rerun-if-changed=../../reglas");
    let junto_al_exe = salida.ancestors().find(|p| p.file_name().is_some_and(|n| n == perfil.as_str()));
    for dll in ["vendor/duckdb/duckdb.dll", "vendor/pdfium/bin/pdfium.dll", "vendor/duckdb/libduckdb.so", "vendor/pdfium/lib/libpdfium.so"] {
        let origen = raiz.join(dll);
        println!("cargo:rerun-if-changed={}", origen.display());
        if origen.exists() {
            for destino in [Some(salida), junto_al_exe].into_iter().flatten() {
                let copia = destino.join(origen.file_name().unwrap());
                // Windows no deja sobrescribir una DLL en uso: si ya es la misma, no se toca.
                if !iguales(&origen, &copia) {
                    fs::copy(&origen, &copia).expect("copiar motor nativo (¿hay un corrup abierto?)");
                }
            }
        }
    }
}

/// `fs::copy` conserva la fecha en Windows, así que basta con tamaño y fecha.
fn iguales(a: &Path, b: &Path) -> bool {
    let ficha = |p: &Path| fs::metadata(p).and_then(|m| Ok((m.len(), m.modified()?))).ok();
    ficha(a).is_some() && ficha(a) == ficha(b)
}
