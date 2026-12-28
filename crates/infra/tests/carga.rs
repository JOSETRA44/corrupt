//! Carga de un mes: integridad, atomicidad y reemplazo sin duplicados.
use corrup_aplicacion::Almacen;
use corrup_infra::AlmacenDuck;
use sha2::{Digest, Sha256};
use std::{fs::File, io::Write, path::PathBuf};

fn zip(dir: &tempfile::TempDir, json: &str) -> (PathBuf, String) {
    let p = dir.path().join("m.zip");
    let mut z = zip::ZipWriter::new(File::create(&p).unwrap());
    z.start_file("m.json", zip::write::SimpleFileOptions::default()).unwrap();
    z.write_all(json.as_bytes()).unwrap();
    z.finish().unwrap();
    (p, Sha256::digest(json.as_bytes()).iter().map(|b| format!("{b:02x}")).collect())
}

const JSON: &str = r#"{"records":[{"compiledRelease":{"ocid":"o1","buyer":{"id":"E","name":"Ñuñoa"},
 "tender":{"title":"LP","value":{"amount_PEN":10.5},"datePublished":"2026-11-04T18:06:00-05:00","numberOfTenderers":1,
  "tenderers":[{"id":"PE-RUC-20507634479","name":"X"},{"id":"PE-RUC-abcXYZ","name":"anon"}]},
 "awards":[{"id":"a","date":"2026-11-26T00:00:00-05:00","value":{"amount":9,"currency":"PEN"},"suppliers":[{"id":"PE-RUC-20507634479","name":"X"}]}],
 "contracts":[{"id":"c","awardID":"a","value":{"amount":9,"currency":"PEN"},"documents":[{"url":"u"}],
   "implementation":{"finalValue":{"amount":8}}}],
 "parties":[{"id":"E","additionalIdentifiers":[{"id":"20505208626","scheme":"PE-RUC"}],"address":{"department":"LIMA"}}]}}]}"#;

#[test]
fn carga_reemplaza_y_verifica() {
    let dir = tempfile::tempdir().unwrap();
    let (p, h) = zip(&dir, JSON);
    let mes = "2026-11".parse().unwrap();
    let mut a = AlmacenDuck::en_memoria().unwrap();
    assert_eq!(a.cargar_mes(mes, &p, &h).unwrap(), 1);
    assert_eq!(a.cargar_mes(mes, &p, &h).unwrap(), 1);

    let f = a.filas("SELECT * FROM proceso", &[]).unwrap();
    assert_eq!(f.len(), 1, "recargar no duplica");
    assert_eq!(f[0]["entidad"], "Ñuñoa");
    assert_eq!(f[0]["publicado"], "2026-11-04");
    assert_eq!((f[0]["ofertas"].as_i64(), f[0]["inscritos"].as_i64()), (Some(1), Some(2)));
    assert_eq!(f[0]["entidad_ruc"], "20505208626");
    assert_eq!(a.filas("SELECT * FROM postor", &[]).unwrap().len(), 1, "los anónimos no son postores");
    assert_eq!(a.filas("SELECT monto_final FROM contrato", &[]).unwrap()[0]["monto_final"], 8.0);

    // Un archivo que no coincide con la huella oficial no altera lo ya cargado.
    assert!(a.cargar_mes(mes, &p, &"0".repeat(64)).is_err());
    assert_eq!(a.filas("SELECT * FROM proceso", &[]).unwrap().len(), 1);
    assert_eq!(a.huella_cargada(mes).unwrap(), Some(h));
}

#[test]
fn una_fuente_cerrada_no_se_vuelve_a_bajar() {
    let a = AlmacenDuck::en_memoria().unwrap();
    let mes = Some("2024-03".parse().unwrap());
    let vigente = |obtenido: &str, m| {
        a.ejecutar(&format!("DELETE FROM archivo_fuente; INSERT INTO archivo_fuente VALUES ('f','u','h',{obtenido},1);")).unwrap();
        a.fuente_vigente("f", m).unwrap()
    };
    assert!(vigente("TIMESTAMP '2024-05-20'", mes), "el mes ya había cerrado");
    assert!(!vigente("TIMESTAMP '2024-04-10'", mes), "aún podía cambiar");
    assert!(!vigente("TIMESTAMP '2024-05-20'", None), "las listas vivas caducan");
    assert!(vigente("now()::TIMESTAMP", None));
    assert!(!a.fuente_vigente("otra", mes).unwrap());
}
