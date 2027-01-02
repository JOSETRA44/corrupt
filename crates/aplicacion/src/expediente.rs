//! Redacción determinista de informes y solicitudes a partir de datos ya verificados.
use serde::Deserialize;
use serde_json::Value;
use std::fmt::Write;

fn t<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("no disponible")
}

fn lista<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v[k].as_array().map_or(&[], Vec::as_slice)
}

pub fn soles(v: &Value) -> String {
    let Some(n) = v.as_f64() else { return "no disponible".into() };
    let entero = format!("{:.2}", n.abs());
    let (e, d) = entero.split_once('.').unwrap_or((&entero, "00"));
    let mut con_miles = String::new();
    for (i, c) in e.chars().enumerate() {
        if i > 0 && (e.len() - i) % 3 == 0 {
            con_miles.push(' ');
        }
        con_miles.push(c);
    }
    format!("{}{con_miles}.{d}", if n < 0.0 { "-" } else { "" })
}

/// Informe en Markdown. Cada cifra procede del expediente; no interpreta ni concluye.
pub fn informe_md(x: &Value) -> String {
    let p = &x["proceso"];
    let mut s = String::new();
    let _ = writeln!(s, "# {}\n", t(p, "titulo"));
    let _ = writeln!(
        s,
        "> Este informe reúne señales que merecen revisión. **No afirma que exista una irregularidad.**\n"
    );
    let _ = writeln!(s, "- **Entidad:** {}", t(p, "entidad"));
    let _ = writeln!(s, "- **Objeto:** {}", t(p, "descripcion"));
    let _ = writeln!(s, "- **Método:** {}", t(p, "metodo"));
    let _ = writeln!(s, "- **Valor referencial (S/):** {}", soles(&p["monto_pen"]));
    let _ = writeln!(s, "- **Publicado:** {}", t(p, "publicado"));
    let _ = writeln!(s, "- **Inscritos / postores según el OECE:** {} / {}", p["inscritos"], p["postores_oece"]);
    let _ = writeln!(s, "- **Código OCID:** `{}`\n", t(p, "ocid"));

    let _ = writeln!(s, "## Señales\n");
    if lista(x, "alertas").is_empty() {
        let _ = writeln!(s, "Ninguna regla se activó con los datos cargados. Eso no certifica el proceso.\n");
    }
    for a in lista(x, "alertas") {
        let _ = writeln!(s, "### {} ({})\n", t(a, "titulo"), t(a, "madurez"));
        let _ = writeln!(s, "{}\n", t(a, "pregunta"));
        let _ = writeln!(s, "- **Dato:** {}", t(a, "detalle"));
        let _ = writeln!(s, "- **Norma:** {}", t(a, "norma"));
        for (rotulo, clave) in [
            ("Puede tener una explicación legítima", "explicaciones_inocentes"),
            ("Cómo verificarlo", "como_verificar"),
            ("Límites de esta señal", "limites"),
        ] {
            if !lista(a, clave).is_empty() {
                let _ = writeln!(s, "- **{rotulo}:**");
                for e in lista(a, clave) {
                    let _ = writeln!(s, "  - {}", e.as_str().unwrap_or_default());
                }
            }
        }
        s.push('\n');
    }
    let _ = writeln!(s, "## Adjudicaciones y contratos\n");
    for a in lista(x, "adjudicaciones") {
        let _ = writeln!(
            s, "- {}: {} (`{}`), {} {}", t(a, "fecha"), t(a, "proveedor"), t(a, "proveedor_id"),
            t(a, "moneda"), soles(&a["monto"])
        );
        // SPEC-0026: quién está detrás de un consorcio ganador.
        for i in lista(x, "integrantes_de_consorcios").iter().filter(|i| i["consorcio_id"] == a["proveedor_id"]) {
            let _ = writeln!(s, "  - Integrante: {} (`{}`)", t(i, "integrante"), t(i, "integrante_id"));
            if let Some(x) = i["sanciones_en_la_lista"].as_str() {
                let _ = writeln!(s, "    - Sanciones en la lista del OECE (compara sus fechas con las del proceso): {x}");
            }
        }
    }
    for c in lista(x, "contratos") {
        let _ = writeln!(
            s, "- Contrato {} firmado el {}: {} {}; monto final registrado: {}", t(c, "titulo"),
            t(c, "firmado"), t(c, "moneda"), soles(&c["monto"]), soles(&c["monto_final"])
        );
    }
    let _ = writeln!(s, "\n## Documentos publicados\n");
    for d in lista(x, "documentos") {
        let _ = writeln!(s, "- [{}]({}) ({})", t(d, "titulo"), t(d, "url"), t(d, "publicado"));
    }
    let f = &x["fuente"];
    let _ = writeln!(
        s, "\n## Fuente\n\nOECE, Portal de Contrataciones Abiertas (CC BY 4.0). Archivo: {}\n\nObtenido: {}. SHA-256: `{}`",
        t(f, "url"), t(f, "obtenido"), t(f, "sha256")
    );
    s
}

#[derive(Debug, Deserialize)]
pub struct DatosSolicitud {
    /// Documentos que se piden, uno por elemento.
    pub documentos: Vec<String>,
}

/// Borrador de solicitud de acceso a la información. Los datos personales quedan como espacios
/// en blanco: los completa el solicitante, nunca el agente.
pub fn solicitud_md(x: &Value, datos: &DatosSolicitud) -> String {
    let p = &x["proceso"];
    let mut s = format!(
        "**Asunto:** Solicitud de acceso a la información pública – {titulo}\n\n\
         Señores\n{entidad}\nFuncionario responsable de acceso a la información pública\n\n\
         Yo, [NOMBRE COMPLETO], identificado/a con [TIPO Y N.º DE DOCUMENTO], con correo [CORREO] y \
         teléfono [TELÉFONO], al amparo del artículo 2, inciso 5, de la Constitución y de la Ley \
         N.º 27806, solicito copia digital de lo siguiente, respecto del procedimiento {titulo} \
         («{objeto}», código {ocid}):\n\n",
        titulo = t(p, "titulo"), entidad = t(p, "entidad"),
        objeto = t(p, "descripcion"), ocid = t(p, "ocid"),
    );
    for (i, d) in datos.documentos.iter().enumerate() {
        let _ = writeln!(s, "{}. {d}", i + 1);
    }
    s.push_str(
        "\nSolicito recibir la información por correo electrónico. Si una parte tuviera carácter \
         reservado, pido la entrega de la parte pública y la indicación de la norma que ampara la reserva.\n\n\
         Atentamente,\n\n[NOMBRE COMPLETO]\n[FECHA]\n",
    );
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn caso() -> Value {
        json!({
            "proceso": {"titulo": "LP-1", "entidad": "Entidad", "descripcion": "Obra", "ocid": "o-1",
                        "monto_pen": 1234567.5, "postores_oece": 1, "inscritos": 40},
            "alertas": [{"titulo": "Una sola oferta", "madurez": "experimental", "pregunta": "¿Por qué?",
                         "detalle": "1 oferta", "norma": "n", "explicaciones_inocentes": ["mercado chico"],
                         "como_verificar": ["leer bases"]}]
        })
    }

    #[test]
    fn el_informe_es_neutral_y_declara_lo_que_falta() {
        let m = informe_md(&caso());
        assert!(m.contains("No afirma") && m.contains("mercado chico") && m.contains("no disponible"));
        assert!(m.contains("1 234 567.50"));
        for palabra in ["corrupt", "delito", "culpable"] {
            assert!(!m.to_lowercase().contains(palabra), "{palabra}");
        }
    }

    /// SPEC-0026: cada integrante sale bajo su consorcio, con sus sanciones si las tiene.
    #[test]
    fn el_informe_nombra_a_los_integrantes_del_consorcio() {
        let mut c = caso();
        c["adjudicaciones"] = json!([{"proveedor": "CONSORCIO", "proveedor_id": "PE-RUC-180"}]);
        c["integrantes_de_consorcios"] = json!([
            {"consorcio_id": "PE-RUC-180", "integrante": "UNA", "integrante_id": "PE-RUC-1", "sanciones_en_la_lista": "R-1, desde 2026-01-01"},
            {"consorcio_id": "PE-RUC-180", "integrante": "DOS", "integrante_id": "PE-RUC-2", "sanciones_en_la_lista": null},
            {"consorcio_id": "PE-RUC-999", "integrante": "AJENA", "integrante_id": "PE-RUC-3", "sanciones_en_la_lista": null}]);
        let m = informe_md(&c);
        assert!(m.contains("Integrante: UNA") && m.contains("Integrante: DOS") && !m.contains("AJENA"), "{m}");
        assert_eq!(m.matches("Sanciones en la lista").count(), 1);
    }

    #[test]
    fn la_solicitud_no_inventa_datos_personales() {
        let m = solicitud_md(&caso(), &DatosSolicitud { documentos: vec!["Actas".into()] });
        assert!(m.contains("[NOMBRE COMPLETO]") && m.contains("1. Actas") && m.contains("27806"));
    }
}
