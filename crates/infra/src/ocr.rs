//! Reconocimiento de texto en páginas escaneadas, sin subir nada a la red. En Windows, con el motor que ya trae el
//! sistema. En Linux y macOS, con Tesseract si está instalado con el idioma español (`spa`); si no, no hay OCR (DT-005).
/// Página dibujada en BGRA, 4 bytes por punto.
pub struct Imagen {
    pub ancho: i32,
    pub alto: i32,
    pub bgra: Vec<u8>,
}

/// En orden de preferencia. El inglés queda fuera: destroza tildes y eñes sin avisar.
#[cfg(all(windows, not(test)))]
const IDIOMAS: [&str; 3] = ["es-PE", "es-ES", "es-MX"];
/// Los equipos de integración continua suelen traer solo inglés.
#[cfg(all(windows, test))]
const IDIOMAS: [&str; 4] = ["es-PE", "es-ES", "es-MX", "en-US"];

/// Lee las imágenes en paralelo. `None` donde no hubo motor o falló: nunca se inventa texto.
#[cfg(windows)]
pub fn leer(imagenes: &[Imagen]) -> Vec<Option<String>> {
    std::thread::scope(|s| {
        let tareas: Vec<_> = imagenes.iter().map(|i| s.spawn(|| windows_ocr(i).ok())).collect();
        tareas.into_iter().map(|t| t.join().ok().flatten()).collect()
    })
}

#[cfg(not(windows))]
pub fn leer(imagenes: &[Imagen]) -> Vec<Option<String>> {
    if !disponible() {
        return vec![None; imagenes.len()];
    }
    std::thread::scope(|s| {
        let tareas: Vec<_> = imagenes.iter().map(|i| s.spawn(|| tesseract::leer(i))).collect();
        tareas.into_iter().map(|t| t.join().ok().flatten()).collect()
    })
}

#[cfg(windows)]
pub fn disponible() -> bool {
    motor().is_ok()
}

#[cfg(not(windows))]
pub fn disponible() -> bool {
    static HAY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *HAY.get_or_init(tesseract::con_espanol)
}

#[cfg(windows)]
fn motor() -> windows::core::Result<windows::Media::Ocr::OcrEngine> {
    use windows::{core::{Error, HSTRING}, Globalization::Language, Media::Ocr::OcrEngine};
    IDIOMAS.iter()
        .find_map(|i| OcrEngine::TryCreateFromLanguage(&Language::CreateLanguage(&HSTRING::from(*i)).ok()?).ok())
        .ok_or_else(Error::empty)
}

#[cfg(windows)]
fn windows_ocr(i: &Imagen) -> windows::core::Result<String> {
    use windows::{Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap}, Security::Cryptography::CryptographicBuffer};
    let datos = CryptographicBuffer::CreateFromByteArray(&i.bgra)?;
    let mapa = SoftwareBitmap::CreateCopyFromBuffer(&datos, BitmapPixelFormat::Bgra8, i.ancho, i.alto)?;
    let leido = motor()?.RecognizeAsync(&mapa)?.join()?;
    let mut texto = String::new();
    for linea in leido.Lines()? {
        texto += &linea.Text()?.to_string_lossy();
        texto.push('\n');
    }
    Ok(texto)
}

/// Tesseract como programa aparte: `CORRUP_TESSERACT` o `tesseract` del PATH. Cada página va en un archivo temporal
/// PPM (el formato más simple que lee) y el texto sale por la salida estándar.
#[cfg(not(windows))]
mod tesseract {
    use super::Imagen;
    use std::{ffi::{OsStr, OsString}, fs, io::Write, path::PathBuf, process::{Command, Stdio}};

    fn programa() -> OsString {
        std::env::var_os("CORRUP_TESSERACT").filter(|p| !p.is_empty()).unwrap_or_else(|| "tesseract".into())
    }

    pub(super) fn con_espanol() -> bool {
        con_espanol_en(&programa())
    }

    /// Solo español: como en Windows, el inglés destroza tildes y eñes sin avisar.
    fn con_espanol_en(programa: &OsStr) -> bool {
        Command::new(programa).arg("--list-langs").stdin(Stdio::null()).stderr(Stdio::null()).output()
            .is_ok_and(|s| s.status.success() && String::from_utf8_lossy(&s.stdout).lines().any(|l| l.trim() == "spa"))
    }

    /// BGRA → PPM binario (P6): cabecera de texto y tres bytes por punto.
    fn ppm(i: &Imagen) -> Option<Vec<u8>> {
        let (w, h) = (usize::try_from(i.ancho).ok()?, usize::try_from(i.alto).ok()?);
        if w == 0 || h == 0 || i.bgra.len() != w.checked_mul(h)?.checked_mul(4)? {
            return None;
        }
        let mut s = format!("P6\n{w} {h}\n255\n").into_bytes();
        s.reserve(w * h * 3);
        for p in i.bgra.as_chunks::<4>().0 {
            s.extend_from_slice(&[p[2], p[1], p[0]]);
        }
        Some(s)
    }

    /// Un archivo nuevo, que nadie haya creado antes: `create_new` no sigue un enlace que ya exista con ese nombre.
    fn temporal(datos: &[u8]) -> Option<PathBuf> {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        for _ in 0..8 {
            let nombre = format!("corrup-ocr-{}-{}.ppm", std::process::id(), N.fetch_add(1, Ordering::Relaxed));
            let ruta = std::env::temp_dir().join(nombre);
            if let Ok(mut f) = fs::OpenOptions::new().write(true).create_new(true).open(&ruta) {
                if f.write_all(datos).is_ok() {
                    return Some(ruta);
                }
                let _ = fs::remove_file(&ruta);
                return None;
            }
        }
        None
    }

    pub(super) fn leer(i: &Imagen) -> Option<String> {
        leer_con(&programa(), i)
    }

    fn leer_con(programa: &OsStr, i: &Imagen) -> Option<String> {
        let ruta = temporal(&ppm(i)?)?;
        // Un hilo por página: el paralelismo ya lo pone quien llama.
        let salida = Command::new(programa).arg(&ruta).args(["stdout", "-l", "spa"]).env("OMP_THREAD_LIMIT", "1")
            .stdin(Stdio::null()).stderr(Stdio::null()).output();
        let _ = fs::remove_file(&ruta);
        String::from_utf8(salida.ok().filter(|s| s.status.success())?.stdout).ok()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn ppm_pasa_de_bgra_a_rgb_y_rechaza_tamanos_que_no_cuadran() {
            let i = Imagen { ancho: 2, alto: 1, bgra: vec![1, 2, 3, 255, 10, 20, 30, 255] };
            assert_eq!(ppm(&i).unwrap(), [b"P6\n2 1\n255\n".as_slice(), &[3, 2, 1, 30, 20, 10]].concat());
            assert!(ppm(&Imagen { ancho: 2, alto: 2, bgra: vec![0; 8] }).is_none());
            assert!(ppm(&Imagen { ancho: -1, alto: 1, bgra: vec![] }).is_none());
            assert!(ppm(&Imagen { ancho: 0, alto: 0, bgra: vec![] }).is_none());
        }

        #[test]
        fn sin_tesseract_no_hay_ocr_ni_texto_inventado() {
            let nada = OsStr::new("corrup-no-existe-tesseract");
            assert!(!con_espanol_en(nada));
            assert_eq!(leer_con(nada, &Imagen { ancho: 1, alto: 1, bgra: vec![255; 4] }), None);
        }

        #[test]
        fn un_tesseract_que_falla_no_deja_texto() {
            assert_eq!(leer_con(OsStr::new("false"), &Imagen { ancho: 1, alto: 1, bgra: vec![255; 4] }), None);
        }
    }
}
