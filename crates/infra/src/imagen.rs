//! DT-006: las imágenes que trae un DOCX (un acta escaneada pegada en Word), decodificadas para el OCR. PNG y JPEG,
//! en Rust puro. Lo que no se reconoce o no cuadra devuelve `None`: la página queda sin texto y se declara.
use crate::ocr::Imagen;

/// Más de 40 millones de puntos (unos 160 MB en BGRA) no se decodifican: una imagen así no es un acta.
const MAX_PUNTOS: u64 = 40_000_000;

pub(crate) fn decodificar(bytes: &[u8]) -> Option<Imagen> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        de_png(bytes)
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        de_jpeg(bytes)
    } else {
        None
    }
}

fn a_bgra(ancho: u32, alto: u32, datos: &[u8], canales: usize) -> Option<Imagen> {
    let puntos = usize::try_from(u64::from(ancho) * u64::from(alto)).ok()?;
    let datos = datos.get(..puntos.checked_mul(canales)?)?;
    let mut bgra = Vec::with_capacity(puntos.checked_mul(4)?);
    for p in datos.chunks_exact(canales) {
        let (r, g, b, a) = match canales {
            1 => (p[0], p[0], p[0], 255),
            2 => (p[0], p[0], p[0], p[1]),
            3 => (p[0], p[1], p[2], 255),
            4 => (p[0], p[1], p[2], p[3]),
            _ => return None,
        };
        bgra.extend_from_slice(&[b, g, r, a]);
    }
    Some(Imagen { ancho: i32::try_from(ancho).ok()?, alto: i32::try_from(alto).ok()?, bgra })
}

fn de_png(bytes: &[u8]) -> Option<Imagen> {
    let mut d = png::Decoder::new(std::io::Cursor::new(bytes));
    // Paleta a RGB y 16 bits a 8: quedan de 1 a 4 canales de 8 bits.
    d.set_transformations(png::Transformations::normalize_to_color8());
    let mut r = d.read_info().ok()?;
    let (ancho, alto) = (r.info().width, r.info().height);
    if u64::from(ancho) * u64::from(alto) > MAX_PUNTOS {
        return None;
    }
    let mut buf = vec![0; r.output_buffer_size()?];
    let marco = r.next_frame(&mut buf).ok()?;
    a_bgra(ancho, alto, buf.get(..marco.buffer_size())?, marco.color_type.samples())
}

fn de_jpeg(bytes: &[u8]) -> Option<Imagen> {
    use zune_jpeg::zune_core::{bytestream::ZCursor, colorspace::ColorSpace, options::DecoderOptions};
    let opciones = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGB);
    let mut d = zune_jpeg::JpegDecoder::new_with_options(ZCursor::new(bytes), opciones);
    d.decode_headers().ok()?;
    let (ancho, alto) = d.dimensions()?;
    let (ancho, alto) = (u32::try_from(ancho).ok()?, u32::try_from(alto).ok()?);
    if u64::from(ancho) * u64::from(alto) > MAX_PUNTOS {
        return None;
    }
    a_bgra(ancho, alto, &d.decode().ok()?, 3)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_de(ancho: u32, alto: u32, color: png::ColorType, datos: &[u8]) -> Vec<u8> {
        let mut salida = Vec::new();
        let mut e = png::Encoder::new(&mut salida, ancho, alto);
        e.set_color(color);
        e.set_depth(png::BitDepth::Eight);
        e.write_header().unwrap().write_image_data(datos).unwrap();
        salida
    }

    #[test]
    fn decodifica_png_y_jpeg_a_bgra() {
        let i = decodificar(&png_de(2, 1, png::ColorType::Rgb, &[10, 20, 30, 40, 50, 60])).unwrap();
        assert_eq!((i.ancho, i.alto, i.bgra), (2, 1, vec![30, 20, 10, 255, 60, 50, 40, 255]));
        let i = decodificar(&png_de(1, 1, png::ColorType::Grayscale, &[7])).unwrap();
        assert_eq!(i.bgra, [7, 7, 7, 255]);
        let jpeg = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/datos/imagenes/acta.jpg")).unwrap();
        let i = decodificar(&jpeg).unwrap();
        assert_eq!((i.ancho, i.alto, i.bgra.len()), (900, 120, 900 * 120 * 4));
        // La esquina es blanca (el JPEG pierde un poco).
        assert!(i.bgra[..3].iter().all(|&c| c > 240), "{:?}", &i.bgra[..4]);
    }

    #[test]
    fn rechaza_lo_que_no_es_imagen_o_es_demasiado_grande() {
        assert!(decodificar(b"no es una imagen").is_none());
        assert!(decodificar(&[0xFF, 0xD8, 0xFF, 0xE0, 0, 0]).is_none());
        let mut png = png_de(1, 1, png::ColorType::Rgb, &[0, 0, 0]);
        png.truncate(png.len() - 20);
        assert!(decodificar(&png).is_none(), "un PNG truncado");
        // La cabecera dice 100 000 × 100 000 (y su CRC ya no cuadra): no se decodifica.
        let mut enorme = png_de(1, 1, png::ColorType::Rgb, &[0, 0, 0]);
        enorme[16..24].copy_from_slice(&[0, 1, 0x86, 0xA0, 0, 1, 0x86, 0xA0]);
        assert!(decodificar(&enorme).is_none());
    }
}
