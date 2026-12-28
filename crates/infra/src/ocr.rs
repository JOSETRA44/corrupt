//! Reconocimiento de texto en páginas escaneadas, con el motor que ya trae Windows: no sube nada a la red.
/// Página dibujada en BGRA, 4 bytes por punto.
pub struct Imagen {
    pub ancho: i32,
    pub alto: i32,
    pub bgra: Vec<u8>,
}

/// En orden de preferencia. El inglés queda fuera: destroza tildes y eñes sin avisar.
#[cfg(not(test))]
const IDIOMAS: [&str; 3] = ["es-PE", "es-ES", "es-MX"];
/// Los equipos de integración continua suelen traer solo inglés.
#[cfg(test)]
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
    vec![None; imagenes.len()]
}

#[cfg(windows)]
pub fn disponible() -> bool {
    motor().is_ok()
}

#[cfg(not(windows))]
pub fn disponible() -> bool {
    false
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
