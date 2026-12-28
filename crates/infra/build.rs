//! Pone duckdb.dll y pdfium.dll junto al ejecutable y al alcance de las pruebas.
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
    for dll in ["vendor/duckdb/duckdb.dll", "vendor/pdfium/bin/pdfium.dll"] {
        let origen = raiz.join(dll);
        println!("cargo:rerun-if-changed={}", origen.display());
        if origen.exists() {
            for destino in [Some(salida), junto_al_exe].into_iter().flatten() {
                fs::copy(&origen, destino.join(origen.file_name().unwrap())).expect("copiar motor nativo");
            }
        }
    }
}
