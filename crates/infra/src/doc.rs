//! DT-006: texto de un Word 97-2003 (`.doc`, [MS-DOC]) dentro de un contenedor OLE ([MS-CFB]), sin código nativo.
//! Solo se leen los flujos `WordDocument` y `0Table`/`1Table`: ni macros, ni objetos incrustados, ni el resumen.
//! Un archivo cifrado, de Word 6 o 95, o con una cabecera que no cuadra se declara ilegible; nunca se adivina texto.
use std::io::{Cursor, Read};

pub(crate) const OLE: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
const MAX_FLUJO: u64 = 20 * 1024 * 1024;

fn u16_en(b: &[u8], i: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?))
}
fn u32_en(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?))
}

/// ¿Es un contenedor OLE con un flujo `WordDocument`?
pub(crate) fn es_doc(bytes: &[u8]) -> bool {
    bytes.starts_with(&OLE) && cfb::CompoundFile::open(Cursor::new(bytes)).is_ok_and(|c| c.is_stream("/WordDocument"))
}

fn flujo(c: &mut cfb::CompoundFile<Cursor<&[u8]>>, ruta: &str) -> Result<Vec<u8>, String> {
    let f = c.open_stream(ruta).map_err(|_| format!("DOC sin {}", ruta.trim_start_matches('/')))?;
    if f.len() > MAX_FLUJO {
        return Err("supera el límite de tamaño".into());
    }
    let mut b = Vec::new();
    f.take(MAX_FLUJO + 1).read_to_end(&mut b).map_err(|e| format!("DOC ilegible: {e}"))?;
    Ok(b)
}

/// cp1252 → char: igual que Latin-1 salvo 0x80–0x9F.
fn cp1252(b: u8) -> char {
    const ALTOS: [char; 32] = ['€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8D}', 'Ž', '\u{8F}',
        '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9D}', 'ž', 'Ÿ'];
    if (0x80..0xA0).contains(&b) { ALTOS[usize::from(b - 0x80)] } else { char::from(b) }
}

/// El texto del documento principal (sin encabezados, pies ni notas), por páginas donde Word marcó un salto.
pub(crate) fn del_doc(bytes: &[u8]) -> Result<Vec<String>, String> {
    let mut c = cfb::CompoundFile::open(Cursor::new(bytes)).map_err(|e| format!("DOC ilegible: {e}"))?;
    let wd = flujo(&mut c, "/WordDocument")?;
    let malo = || "DOC ilegible: la cabecera (FIB) no cuadra".to_owned();
    // FibBase: wIdent 0xA5EC; nFib ≥ 0x00C1 (Word 97) — Word 6 y 95 usan otro formato.
    let (ident, nfib) = (u16_en(&wd, 0).ok_or_else(malo)?, u16_en(&wd, 2).ok_or_else(malo)?);
    if ident == 0xA5DC || (ident == 0xA5EC && nfib < 0x00C1) { return Err("DOC de Word 6 o 95: formato no admitido".into()); }
    if ident != 0xA5EC { return Err(malo()); }
    let banderas = u16_en(&wd, 0x0A).ok_or_else(malo)?;
    if banderas & 0x0100 != 0 { return Err("DOC cifrado".into()); }
    let tabla = if banderas & 0x0200 != 0 { "/1Table" } else { "/0Table" };
    // Tras FibBase (32 bytes): csw + fibRgW, cslw + fibRgLw (ccpText es el cuarto), cbRgFcLcb + fibRgFcLcb (fcClx, el 34.º par).
    let csw = usize::from(u16_en(&wd, 32).ok_or_else(malo)?);
    let lw = 32 + 2 + csw * 2;
    let cslw = usize::from(u16_en(&wd, lw).ok_or_else(malo)?);
    if cslw < 4 { return Err(malo()); }
    let ccp_text = u32_en(&wd, lw + 2 + 3 * 4).ok_or_else(malo)? as usize;
    let rg = lw + 2 + cslw * 4;
    if usize::from(u16_en(&wd, rg).ok_or_else(malo)?) < 34 { return Err(malo()); }
    let (fc_clx, lcb_clx) = (u32_en(&wd, rg + 2 + 33 * 8).ok_or_else(malo)? as usize, u32_en(&wd, rg + 2 + 33 * 8 + 4).ok_or_else(malo)? as usize);
    let t = flujo(&mut c, tabla)?;
    let clx = t.get(fc_clx..fc_clx.checked_add(lcb_clx).ok_or_else(malo)?).ok_or_else(malo)?;
    // Clx: cero o más Prc (0x01, cbGrpprl i16, grpprl) y un Pcdt (0x02, lcb u32, PlcPcd).
    let mut i = 0;
    while clx.get(i) == Some(&0x01) {
        let cb = i16::from_le_bytes(clx.get(i + 1..i + 3).ok_or_else(malo)?.try_into().map_err(|_| malo())?);
        i += 3 + usize::try_from(cb).map_err(|_| malo())?;
    }
    if clx.get(i) != Some(&0x02) { return Err(malo()); }
    let lcb = u32_en(clx, i + 1).ok_or_else(malo)? as usize;
    let plc = clx.get(i + 5..i + 5 + lcb).ok_or_else(malo)?;
    if lcb < 4 || !(lcb - 4).is_multiple_of(12) { return Err(malo()); }
    let n = (lcb - 4) / 12;
    let mut texto = String::new();
    let mut quedan = ccp_text;
    for k in 0..n {
        if quedan == 0 { break; }
        let (cp0, cp1) = (u32_en(plc, k * 4).ok_or_else(malo)? as usize, u32_en(plc, (k + 1) * 4).ok_or_else(malo)? as usize);
        let largo = cp1.checked_sub(cp0).ok_or_else(malo)?.min(quedan);
        quedan -= largo;
        let fc = u32_en(plc, (n + 1) * 4 + k * 8 + 2).ok_or_else(malo)?;
        if fc & 0x4000_0000 != 0 {
            let desde = ((fc & 0x3FFF_FFFF) / 2) as usize;
            texto.extend(wd.get(desde..desde + largo).ok_or_else(malo)?.iter().map(|&b| cp1252(b)));
        } else {
            let desde = fc as usize;
            let b = wd.get(desde..desde + largo * 2).ok_or_else(malo)?;
            texto.extend(char::decode_utf16(b.as_chunks::<2>().0.iter().map(|p| u16::from_le_bytes(*p))).map(|c| c.unwrap_or('\u{FFFD}')));
        }
    }
    Ok(limpiar(&texto))
}

/// Caracteres de control de Word: 0x0D fin de párrafo, 0x0B salto de línea, 0x07 fin de celda o fila, 0x0C salto de
/// página o de sección. Un campo (0x13 código 0x14 resultado 0x15) deja solo su resultado.
fn limpiar(texto: &str) -> Vec<String> {
    let (mut paginas, mut actual) = (Vec::new(), String::new());
    // Por cada campo abierto: ¿estamos aún en su código?
    let mut campos: Vec<bool> = Vec::new();
    for ch in texto.chars() {
        match ch {
            '\u{13}' => { campos.push(true); continue; }
            '\u{14}' => { if let Some(c) = campos.last_mut() { *c = false; } continue; }
            '\u{15}' => { campos.pop(); continue; }
            _ if campos.last() == Some(&true) => continue,
            '\r' | '\u{0B}' => actual.push('\n'),
            '\u{07}' => actual.push('\t'),
            '\u{0C}' => paginas.push(std::mem::take(&mut actual)),
            c if (c as u32) < 0x20 && c != '\t' => {}
            c => actual.push(c),
        }
    }
    paginas.push(actual);
    paginas
}
