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
    assert_eq!((f[0]["postores_oece"].as_i64(), f[0]["inscritos"].as_i64()), (Some(1), Some(2)));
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

/// DT-010 (Constitución I.3): recargar un mes con cambios conserva la versión anterior, con su fecha y sus huellas.
#[test]
fn recargar_un_mes_conserva_la_version_anterior() {
    let dir = tempfile::tempdir().unwrap();
    let mes = "2026-11".parse().unwrap();
    let mut a = AlmacenDuck::en_memoria().unwrap();
    let (p, h) = zip(&dir, JSON);
    a.cargar_mes(mes, &p, &h).unwrap();
    // La entidad corrige el título después de publicar.
    let corregido = JSON.replace(r#""title":"LP""#, r#""title":"LP corregida""#);
    let (p, h2) = zip(&dir, &corregido);
    a.cargar_mes(mes, &p, &h2).unwrap();
    assert_eq!(a.filas("SELECT titulo FROM proceso", &[]).unwrap()[0]["titulo"], "LP corregida", "las reglas leen la versión vigente");

    let cambios = |a: &AlmacenDuck| a.filas("SELECT tabla, cambio, json_extract_string(fila, '$.titulo') AS titulo, huella_anterior, huella,
        cuando IS NOT NULL AS fechado FROM version_oece ORDER BY cambio", &[]).unwrap();
    let v = cambios(&a);
    assert_eq!(v.len(), 2, "solo cambió el proceso: una baja y una alta, nada de lo que siguió igual: {v:?}");
    assert_eq!((v[1]["tabla"].as_str(), v[1]["cambio"].as_str(), v[1]["titulo"].as_str()), (Some("proceso"), Some("baja"), Some("LP")));
    assert_eq!((v[0]["cambio"].as_str(), v[0]["titulo"].as_str()), (Some("alta"), Some("LP corregida")));
    assert_eq!((v[1]["huella_anterior"].as_str(), v[1]["huella"].as_str(), v[1]["fechado"].as_bool()), (Some(h.as_str()), Some(h2.as_str()), Some(true)));

    // La versión anterior se reconstruye: la vigente, sin lo que entró, más lo que salió.
    let anterior = a.filas("SELECT titulo FROM proceso WHERE ocid NOT IN (SELECT json_extract_string(fila, '$.ocid') FROM version_oece
        WHERE tabla = 'proceso' AND cambio = 'alta') UNION ALL SELECT json_extract_string(fila, '$.titulo') FROM version_oece
        WHERE tabla = 'proceso' AND cambio = 'baja'", &[]).unwrap();
    assert_eq!(anterior.len(), 1);
    assert_eq!(anterior[0]["titulo"], "LP");

    // Recargar lo mismo no añade nada.
    a.cargar_mes(mes, &p, &h2).unwrap();
    assert_eq!(cambios(&a).len(), 2);
}

/// Una base creada antes de DT-010 se sigue abriendo y gana la tabla de versiones; su primera recarga no inventa cambios.
#[test]
fn una_base_anterior_gana_la_tabla_de_versiones() {
    let dir = tempfile::tempdir().unwrap();
    let rutas = corrup_infra::Rutas { base: dir.path().to_path_buf() };
    let mes = "2026-11".parse().unwrap();
    let (p, h) = zip(&dir, JSON);
    {
        let mut a = AlmacenDuck::abrir(&rutas).unwrap();
        a.cargar_mes(mes, &p, &h).unwrap();
        a.ejecutar("DROP TABLE IF EXISTS version_oece").unwrap();
    }
    let mut a = AlmacenDuck::abrir(&rutas).unwrap();
    a.cargar_mes(mes, &p, &h).unwrap();
    assert_eq!(a.filas("SELECT count(*) AS n FROM version_oece", &[]).unwrap()[0]["n"], 0);
}
