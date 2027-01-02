//! Constitución VII.1: cada regla tiene casos que deben alertar y casos que no.
use corrup_aplicacion::Almacen;
use corrup_infra::{cargar_reglas, AlmacenDuck};
use std::collections::BTreeSet;

/// Prepara los datos con SQL y devuelve los sujetos señalados por la regla.
fn evaluar(regla: &str, datos: &str) -> BTreeSet<String> {
    let mut a = AlmacenDuck::en_memoria().unwrap();
    a.ejecutar(datos).unwrap();
    let r = cargar_reglas(None).unwrap().into_iter().find(|r| r.id == regla).unwrap();
    a.evaluar(&r).unwrap();
    a.filas("SELECT sujeto_id, detalle FROM alerta", &[]).unwrap().iter()
        .map(|f| {
            assert!(f["detalle"].as_str().is_some_and(|d| !d.is_empty()), "alerta sin detalle: {f:?}");
            f["sujeto_id"].as_str().unwrap().to_owned()
        }).collect()
}

fn proceso(ocid: &str, metodo: &str, ofertas: u32, publicado: &str) -> String {
    format!("INSERT INTO proceso VALUES ('2026-01','{ocid}','T','D','{metodo}','goods','E1','Entidad','20505208626','LIMA',1000,'{publicado}',{ofertas},30);")
}
fn gana(ocid: &str, prov: &str, monto: f64, fecha: &str) -> String {
    format!("INSERT INTO adjudicacion VALUES ('2026-01','{ocid}','a-{ocid}','PE-RUC-{prov}','P{prov}',{monto},'PEN','{fecha}');")
}
fn son(v: &[&str]) -> BTreeSet<String> {
    v.iter().map(|x| (*x).to_owned()).collect()
}
const LP: &str = "Licitación Pública";

#[test]
fn todas_las_reglas_corren_sobre_datos_vacios() {
    let reglas = cargar_reglas(None).unwrap();
    assert_eq!(reglas.len(), 17);
    let mut a = AlmacenDuck::en_memoria().unwrap();
    for r in &reglas {
        assert_eq!(a.evaluar(r).unwrap(), 0, "{}", r.id);
    }
}

/// Un proceso de `entidad` con esa descripción: gana la primera empresa y ofertan todas.
fn compra(conv: u32, metodo: &str, entidad: &str, descripcion: &str, empresas: &[&str]) -> String {
    let (o, g) = (format!("o{conv}"), empresas[0]);
    let mut d = proceso(&o, metodo, 9, "2026-01-01").replace("'T','D'", &format!("'T','{descripcion}'")).replace("'E1'", &format!("'{entidad}'"));
    d += &format!("INSERT INTO adjudicacion VALUES ('2026-01','{o}','{conv}-x','PE-RUC-{g}','P{g}',10,'PEN','2026-02-01');");
    for e in empresas { d += &oferta(&conv.to_string(), 1, e); }
    d
}

/// `n` procesos de otras entidades para comparar; en los `solos` primeros ofertó una sola empresa.
fn comparables(desde: u32, n: u32, solos: u32, metodo: &str, descripcion: &str) -> String {
    (0..n).map(|i| compra(desde + i, metodo, &format!("X{i}"), descripcion, if i < solos { &["Y"] } else { &["Y", "Z"] })).collect()
}

/// SPEC-0024: una sola oferta alerta solo donde, en compras parecidas de otras entidades, eso casi no pasa.
#[test]
fn postor_unico() {
    let d = [
        // El tema sale del texto: otra redacción, el plural y el destino no lo cambian. El OECE dice 9 postores y no importa.
        comparables(1000, 30, 4, LP, "CONSTRUCCIÓN DE LOSAS DEPORTIVAS PARA EL CASERÍO"),
        compra(1, LP, "E1", "MEJORAMIENTO DE LA LOSA DEPORTIVA EN LIMA", &["A"]),
        compra(2, LP, "E1", "LOSA DEPORTIVA", &["B", "Z"]),
        // Ofertó sola en un ítem, pero en el otro hubo competencia.
        compra(3, LP, "E1", "LOSA DEPORTIVA", &["C"]), oferta("3", 2, "C"), oferta("3", 2, "Z"),
        // Donde la mitad de los procesos tiene una sola oferta, no llama la atención.
        comparables(2000, 30, 15, LP, "TOMÓGRAFO AXIAL"), compra(4, LP, "E1", "TOMÓGRAFO AXIAL", &["D"]),
        // 29 no bastan, y los de la misma entidad no cuentan.
        comparables(3000, 29, 0, LP, "UNIFORME ESCOLAR"), compra(5, LP, "E1", "UNIFORME ESCOLAR", &["E"]), compra(6, LP, "E1", "UNIFORME ESCOLAR", &["Y", "Z"]),
        // Otro método no se mezcla, y una contratación directa no convoca a competir.
        compra(7, "Concurso Público", "E1", "LOSA DEPORTIVA", &["F"]),
        comparables(4000, 30, 0, "Contratación Directa", "LOSA DEPORTIVA"), compra(8, "Contratación Directa", "E1", "LOSA DEPORTIVA", &["G"]),
    ].concat();
    // Y es la que ofertó sola en 4 de los comparables de losas: allí tampoco es lo habitual.
    assert_eq!(evaluar("postor-unico", &d), son(&["PE-RUC-A", "PE-RUC-Y"]));
}

/// SPEC-0001: una oferta a un ítem de una convocatoria.
fn oferta(conv: &str, item: u32, prov: &str) -> String {
    format!("INSERT INTO oferta VALUES (2026,'{conv}','{item}','PE-RUC-{prov}','P{prov}','2026-01-10');")
}

#[test]
fn socios_comunes() {
    let adj = |o: &str, conv: &str, prov: &str| format!(
        "INSERT INTO adjudicacion VALUES ('2026-01','{o}','{conv}-{prov}','PE-RUC-{prov}','P{prov}',1,'PEN','2026-02-01');");
    // Cada proceso: (ocid, convocatoria, ítem y empresas que le ofertaron).
    type Caso = (&'static str, &'static str, &'static [(u32, &'static str)]);
    let casos: [Caso; 6] = [
        // El OCID termina en su convocatoria: se enlaza aunque no haya adjudicación.
        ("x-seacev3-100", "100", &[(1, "A"), (1, "B"), (1, "C"), (1, "D")]),
        // Con muchas ofertas solo importa si una de las vinculadas ganó.
        ("x-seacev3-200", "200", &[(1, "A"), (1, "E"), (1, "1"), (1, "2"), (1, "3"), (1, "4")]),
        ("gano", "300", &[(1, "A"), (1, "F"), (1, "1"), (1, "2"), (1, "3"), (1, "4")]),
        // Ítems distintos: no compitieron entre sí.
        ("x-seacev3-400", "400", &[(1, "A"), (2, "G")]),
        // Otra convocatoria del mismo proceso, que no es la adjudicada.
        ("otra", "500", &[(1, "A")]),
        ("x-seacev3-600", "600", &[(1, "A")]),
    ];
    let mut d = adj("gano", "300", "F") + &adj("otra", "500", "A") + &oferta("499", 1, "A") + &oferta("499", 1, "G");
    for (o, conv, ofertas) in casos {
        d += &proceso(o, LP, 2, "2026-01-01");
        for (item, e) in ofertas { d += &oferta(conv, *item, e); }
    }
    // El OECE lista a G como postora, pero no ofertó: no basta.
    d += "INSERT INTO postor VALUES ('2026-01','x-seacev3-600','PE-RUC-A','PA'),('2026-01','x-seacev3-600','PE-RUC-G','PG');";
    // C comparte a la persona, pero desde después del proceso; D no comparte.
    for (r, p, desde) in [("A", "x", "2020-01-01"), ("B", "x", "2020-01-01"), ("C", "x", "2026-06-01"), ("D", "y", "2020-01-01"),
        ("E", "x", "2020-01-01"), ("F", "x", "2020-01-01"), ("G", "x", "2020-01-01")] {
        d += &format!("INSERT INTO socio VALUES ('{r}','{p}','N','SOCIO','{desde}');");
    }
    assert_eq!(evaluar("socios-comunes", &d), son(&["PE-RUC-A+PE-RUC-B", "PE-RUC-A+PE-RUC-F"]));
}

/// Un ítem del rubro dado, con el mismo monto siempre.
fn rubro(ocid: &str, unspsc: &str) -> String {
    format!("INSERT INTO item VALUES ('2026-01','{ocid}','D',NULL,'{unspsc}',1,'U',10,'PEN','active');")
}

/// SPEC-0023: la misma empresa gana sola, una y otra vez, el mismo rubro de la misma entidad.
/// SPEC-0033 y SPEC-0034: dos empresas que ofertan juntas y se turnan la buena pro de lo mismo, con poca competencia.
#[test]
fn ganadores_se_turnan() {
    let (mut d, mut n) = (String::new(), 0);
    let mut concurso = |entidad: &str, desc: &str, gana: &str, postores: &[&str]| {
        n += 1;
        d += &format!("INSERT INTO buena_pro VALUES (2025,'{n}','1','PE-RUC-{entidad}','E{entidad}','Bien','{LP}','{desc}','Contratado',100,90,\
            'PE-RUC-{gana}','P{gana}','2025-01-01','2025-02-01');");
        for p in postores { d += &format!("INSERT INTO oferta VALUES (2025,'{n}','1','PE-RUC-{p}','P{p}',NULL);"); }
    };
    // Alerta: A y B ofertan juntas en cinco concursos de diésel, con un tercero, y se turnan.
    for gana in ["A", "B", "A", "B", "A"] { concurso("E1", "DIESEL B5 S50", gana, &["A", "B", "Z"]); }
    // Se especializan: C gana siempre gasolina y D siempre diésel.
    for (gana, desc) in [("C", "GASOLINA 90"), ("D", "DIESEL B5"), ("C", "GASOLINA 90"), ("D", "DIESEL B5"), ("C", "GASOLINA 84")] {
        concurso("E2", desc, gana, &["C", "D"]);
    }
    // Se turnan, pero compiten muchas: mediana de seis postores.
    for gana in ["F", "G", "F", "G", "F"] { concurso("E3", "ADQUISICIÓN DE CEMENTO PORTLAND", gana, &["F", "G", "U", "V", "W", "X"]); }
    // Se turnan, pero otra gana a menudo: dos de seis.
    for gana in ["H", "I", "H", "I", "Y", "Y"] { concurso("E4", "ARENA GRUESA", gana, &["H", "I", "Y"]); }
    // Juntas solo cuatro veces.
    for gana in ["J", "K", "J", "K"] { concurso("E5", "LADRILLO", gana, &["J", "K"]); }
    assert_eq!(evaluar("ganadores-se-turnan", &d), son(&["PE-RUC-A+PE-RUC-B"]));
}

/// SPEC-0035: una empresa que oferta una y otra vez junto a la misma ganadora, con poca competencia, y nunca gana.
#[test]
fn oferta_de_resguardo() {
    let (mut d, mut n) = (String::new(), 0);
    let mut concurso = |entidad: &str, gana: &str, postores: &[&str]| {
        n += 1;
        d += &format!("INSERT INTO buena_pro VALUES (2025,'{n}','1','PE-RUC-{entidad}','E{entidad}','Bien','{LP}','DIESEL','Contratado',100,90,\
            'PE-RUC-{gana}','P{gana}','2025-01-01','2025-02-01');");
        for p in postores { d += &format!("INSERT INTO oferta VALUES (2025,'{n}','1','PE-RUC-{p}','P{p}',NULL);"); }
    };
    // Alerta: R oferta en seis concursos, siempre gana G y R nunca.
    for _ in 0..6 { concurso("E1", "G", &["G", "R"]); }
    // Cinco veces no bastan.
    for _ in 0..5 { concurso("E2", "H", &["H", "S"]); }
    // Pierde seis veces, pero frente a ganadores distintos.
    for g in ["I", "J", "K", "I", "J", "K"] { concurso("E3", g, &[g, "T"]); }
    // Pierde seis veces frente a la misma, pero con mucha competencia.
    for _ in 0..6 { concurso("E4", "L", &["L", "U", "V", "W", "X", "Y"]); }
    // Ganó una vez: no es la que nunca gana.
    for g in ["M", "M", "M", "M", "M", "N"] { concurso("E5", g, &["M", "N"]); }
    assert_eq!(evaluar("oferta-de-resguardo", &d), son(&["PE-RUC-R+PE-RUC-G"]));
}

/// SPEC-0036: en el mismo ítem gana un consorcio y una de sus integrantes presentó además su propia oferta.
#[test]
fn consorcio_y_oferta_propia() {
    let mut d = String::new();
    let mut item = |conv: &str, gana: &str, postores: &[&str]| {
        d += &format!("INSERT INTO buena_pro VALUES (2025,'{conv}','1','PE-RUC-20E','E','Obra','{LP}','OBRA','Contratado',100,90,\
            'PE-RUC-{gana}','P{gana}','2025-01-01','2025-02-01');");
        for p in postores { d += &format!("INSERT INTO oferta VALUES (2025,'{conv}','1','PE-RUC-{p}','P{p}',NULL);"); }
    };
    // Alerta: gana el consorcio 1000001 y su integrante 20A ofertó sola en el mismo ítem.
    item("c1", "1000001", &["1000001", "20A", "20Z"]);
    // La otra integrante no ofertó sola; y en otra convocatoria 20A oferta sola sin que gane su consorcio.
    item("c2", "20Z", &["20Z", "20A"]);
    // Gana una empresa sola: no hay consorcio.
    item("c3", "20A", &["20A", "20B"]);
    d += "INSERT INTO consorcio VALUES (2025,'PE-RUC-1000001','CONSORCIO UNO','PE-RUC-20A','PA'), (2025,'PE-RUC-1000001','CONSORCIO UNO','PE-RUC-20B','PB');";
    assert_eq!(evaluar("consorcio-y-oferta-propia", &d), son(&["PE-RUC-20A"]));
}

#[test]
fn unico_repetido() {
    let (mut d, mut n) = (String::new(), 0);
    let mut compra = |rub: &str, metodo: &str, fecha: &str, gana: &str, otros: &[&str]| {
        n += 1;
        let (o, conv) = (format!("p{n}"), format!("{}", 900 + n));
        d += &(proceso(&o, metodo, 1, fecha) + &rubro(&o, rub) + &oferta(&conv, 1, gana));
        d += &format!("INSERT INTO adjudicacion VALUES ('2026-01','{o}','{conv}-x','PE-RUC-{gana}','P{gana}',10,'PEN','{fecha}');");
        for x in otros { d += &oferta(&conv, 1, x); }
    };
    let tres = ["2025-01-10", "2025-06-10", "2026-01-10"];
    for f in tres {
        compra("50131701", LP, f, "A", &[]);
        // Con un competidor en cada proceso no hay pregunta.
        compra("14111507", LP, f, "B", &["Z"]);
        // Tres de siete procesos del rubro: no llega a la mitad.
        compra("25101503", LP, f, "C", &[]);
        // Una contratación directa no convoca a competir.
        compra("72141001", "Contratación Directa", f, "D", &[]);
    }
    for f in ["2025-02-01", "2025-03-01", "2025-04-01", "2025-05-01"] { compra("25101503", LP, f, "Z", &["Y"]); }
    // Tres tramos convocados a la vez son una sola decisión.
    for f in ["2025-01-10", "2025-01-10", "2025-02-10"] { compra("95121500", LP, f, "E", &[]); }
    // Dos veces no es una costumbre, aunque gane otra cosa en la misma entidad.
    for f in &tres[..2] { compra("43211500", LP, f, "F", &[]); }
    compra("80101500", LP, tres[2], "F", &[]);
    assert_eq!(evaluar("unico-repetido", &d), son(&["PE-RUC-A"]));
}

#[test]
fn proveedor_sancionado() {
    let s = |r: &str, i: &str, f: &str| format!("INSERT INTO sancion VALUES ('{r}','P','{i}',{f},'R-1','M');");
    let d = [proceso("o", LP, 3, "2026-01-01"),
        gana("o", "vigente", 1.0, "2026-02-01"), s("vigente", "2026-01-15", "'2026-12-31'"),
        gana("o", "definitiva", 1.0, "2026-02-01"), s("definitiva", "2010-01-01", "NULL"),
        gana("o", "despues", 1.0, "2026-02-01"), s("despues", "2026-03-01", "'2026-12-31'"),
        gana("o", "cumplida", 1.0, "2026-02-01"), s("cumplida", "2024-01-01", "'2025-01-01'")].concat();
    assert_eq!(evaluar("proveedor-sancionado", &d), son(&["PE-RUC-vigente", "PE-RUC-definitiva"]));
}

/// DT-014: el detalle dice de cada sanción que regía ese día solo lo que la lista trae. Una sin fecha de fin no recibe
/// la fecha de otra, y una ya cumplida antes de la buena pro no se menciona.
#[test]
fn proveedor_sancionado_describe_cada_sancion_sin_mezclarlas() {
    let s = |r: &str, res: &str, i: &str, f: &str| format!("INSERT INTO sancion VALUES ('{r}','P','{i}',{f},'{res}','M');");
    let d = [proceso("o", LP, 3, "2026-01-01"),
        gana("o", "fechada", 1.0, "2026-02-01"), s("fechada", "R-1", "2026-01-15", "'2026-12-31'"), s("fechada", "R-0", "2020-01-01", "'2021-01-01'"),
        gana("o", "abierta", 1.0, "2026-02-01"), s("abierta", "R-2", "2010-01-01", "NULL"),
        gana("o", "mixta", 1.0, "2026-02-01"), s("mixta", "R-4", "2026-01-15", "'2026-12-31'"), s("mixta", "R-3", "2010-01-01", "NULL")].concat();
    let mut a = AlmacenDuck::en_memoria().unwrap();
    a.ejecutar(&d).unwrap();
    let r = cargar_reglas(None).unwrap().into_iter().find(|r| r.id == "proveedor-sancionado").unwrap();
    a.evaluar(&r).unwrap();
    let detalles: BTreeSet<(String, String)> = a.filas("SELECT sujeto_id, detalle FROM alerta", &[]).unwrap().iter()
        .map(|f| (f["sujeto_id"].as_str().unwrap().to_owned(), f["detalle"].as_str().unwrap().to_owned())).collect();
    let esperado: BTreeSet<(String, String)> = [
        ("PE-RUC-fechada", "Buena pro el 2026-02-01; ese día regía 1 sanción: R-1, desde 2026-01-15 hasta 2026-12-31."),
        ("PE-RUC-abierta", "Buena pro el 2026-02-01; ese día regía 1 sanción: R-2, desde 2010-01-01, sin fecha de fin en la lista."),
        ("PE-RUC-mixta", "Buena pro el 2026-02-01; ese día regían 2 sanciones: R-3, desde 2010-01-01, sin fecha de fin en la lista; R-4, desde 2026-01-15 hasta 2026-12-31."),
    ].iter().map(|(s, d)| ((*s).to_owned(), (*d).to_owned())).collect();
    assert_eq!(detalles, esperado);
}

#[test]
fn monto_crece() {
    let caso = |r: &str, cat: &str, fin: &str| format!(
        "INSERT INTO proceso VALUES ('2026-01','{r}','T','D','m','{cat}','E1','E',NULL,NULL,1,'2026-01-01',3,3);{}
         INSERT INTO contrato VALUES ('2026-01','{r}','c','a-{r}','C1',100,'PEN',{fin},'2026-01-01',NULL,NULL);",
        gana(r, r, 100.0, "2026-01-01"));
    let d = [caso("bien_ok", "goods", "120"), caso("bien_tope", "goods", "125"), caso("bien_alto", "goods", "130"), caso("obra_ok", "works", "110"),
        caso("obra_alta", "works", "120"), caso("sin_dato", "works", "NULL")].concat();
    assert_eq!(evaluar("monto-crece", &d), son(&["PE-RUC-bien_alto", "PE-RUC-obra_alta"]));
}

#[test]
fn plazo_corto() {
    let mut d = String::new();
    for i in 0..60 {
        d += &(proceso(&format!("n{i}"), LP, 3, "2026-01-01") + &gana(&format!("n{i}"), "normal", 1.0, "2026-02-10"));
    }
    let rapido = proceso("r", LP, 3, "2026-01-01") + &gana("r", "rapido", 1.0, "2026-01-08");
    let incoherente = proceso("x", LP, 3, "2026-01-01") + &gana("x", "antes", 1.0, "2025-12-01");
    assert_eq!(evaluar("plazo-corto", &(d + &rapido + &incoherente)), son(&["PE-RUC-rapido"]));
    // Sin pares suficientes no se opina.
    assert!(evaluar("plazo-corto", &rapido).is_empty());
}

#[test]
fn concentracion() {
    let mut d = String::new();
    for i in 0..9 {
        let quien = if i < 5 { "grande" } else { "otro" };
        d += &(proceso(&format!("o{i}"), LP, 3, "2026-01-01") + &gana(&format!("o{i}"), quien, 100.0, "2026-02-01"));
    }
    assert_eq!(evaluar("concentracion", &d), son(&["PE-RUC-grande"]));
}

#[test]
fn fraccionamiento() {
    let con = |prov: &str, n: u32, monto: f64, obj: &str, tipo: &str, desc: &dyn Fn(u32) -> String| (0..n).map(|i| format!(
        "INSERT INTO orden VALUES ('2026-03','20505208626','E','LIMA','{prov}-{i}','{}','{obj}','Emitida','{tipo}',{monto},'Nuevos Soles','{prov}','P','2026-03-{:02}');", desc(i), i + 1))
        .collect::<String>();
    let orden = |p: &str, n, m, o: &str, t: &str| con(p, n, m, o, t, &|i| format!("ADQUISICIÓN DE TÓNER PARA IMPRESORA, AREA {i}"));
    let menor = "Contrataciones hasta 8 UIT (No incluye las derivadas)";
    let d = [orden("20A", 3, 20000.0, "BIENES", menor), orden("20B", 3, 1000.0, "BIENES", menor),
        orden("20C", 2, 40000.0, "BIENES", menor), orden("10D", 3, 20000.0, "SERVICIOS", menor),
        orden("20E", 3, 20000.0, "BIENES", "Deviene de Procesos de Selección"),
        con("20F", 3, 20000.0, "BIENES", menor, &|i| ["COMPRA DE BOTELLAS DE VIDRIO", "SEÑALETICA VIAL", "ALIMENTO BALANCEADO"][i as usize].into()),
        con("20G", 3, 20000.0, "BIENES", menor, &|_| "TONER PARA IMPRESORA SEGUN CONTRATO N° 5".into()),
        // Una descripción vaga no permite decir que sea la misma compra.
        con("20H", 3, 20000.0, "BIENES", menor, &|_| "ADQUISICIÓN DE MATERIAL MÉDICO".into())].concat();
    assert_eq!(evaluar("fraccionamiento", &d), son(&["PE-RUC-20A"]));
}

/// SPEC-0002, fase 1: el tema sale del objeto, no del destino, de la fórmula de trámite ni de los códigos.
/// SPEC-0006: la misma compra de bienes repartida entre 2 o 3 proveedores, sin que ninguno supere el tope solo.
#[test]
fn fraccionamiento_repartido() {
    let menor = "Contrataciones hasta 8 UIT (No incluye las derivadas)";
    let orden = |prov: &str, i: u32, monto: f64, obj: &str, desc: &str| format!(
        "INSERT INTO orden VALUES ('2026-03','20505208626','E','LIMA','{prov}-{i}','{desc}','{obj}','Emitida','{menor}',{monto},'Nuevos Soles','{prov}','P{prov}','2026-03-{:02}');", i + 1);
    let varias = |prov: &str, n: u32, monto: f64, obj: &str, desc: &str| (0..n).map(|i| orden(prov, i, monto, obj, desc)).collect::<String>();
    // Tope de 2026: 8 × 5 500 = 44 000.
    let d = [
        // Alerta: 3 órdenes de tóner de dos proveedores suman 45 000; ninguno lo supera solo.
        varias("20A", 2, 15000.0, "BIENES", "ADQUISICIÓN DE TÓNER PARA IMPRESORA"), varias("20B", 1, 15000.0, "BIENES", "ADQUISICIÓN DE TÓNER"),
        // Siete proveedores: fuera de lo medido (SPEC-0011 llega a 6).
        ["20C", "20D", "20E", "20F", "20S", "20T", "20U"].iter().map(|p| varias(p, 1, 7000.0, "BIENES", "ADQUISICIÓN DE CEMENTO PORTLAND")).collect(),
        // Un tema que desde la v5 cuenta como sin objeto.
        varias("20V", 2, 15000.0, "BIENES", "ADQUISICIÓN DE REACTIVOS"), varias("20W", 1, 15000.0, "BIENES", "ADQUISICIÓN DE REACTIVOS"),
        // Un tema sin objeto no dice qué se compró.
        varias("20G", 2, 15000.0, "BIENES", "ADQUISICIÓN DE INSUMOS"), varias("20H", 1, 15000.0, "BIENES", "ADQUISICIÓN DE INSUMOS"),
        // Desde la v6, tampoco un tema hecho solo de trámite (SPEC-0015).
        varias("20X", 2, 15000.0, "BIENES", "PLAN DE TRABAJO DE LA GERENCIA"), varias("20Y", 1, 15000.0, "BIENES", "PLAN DE TRABAJO DE LA GERENCIA"),
        // Desde la v8, tampoco los temas que la lista unida de SPEC-0021 deja fuera («suministros»).
        varias("22A", 2, 15000.0, "BIENES", "ADQUISICIÓN DE SUMINISTROS"), varias("22B", 1, 15000.0, "BIENES", "ADQUISICIÓN DE SUMINISTROS"),
        // Desde la v7, el nombre de un proyecto citado con su código sí cuenta (SPEC-0016).
        varias("21A", 2, 15000.0, "BIENES", "00001 - MEJORAMIENTO DE LOS SERVICIOS DE APOYO AL DESARROLLO PRODUCTIVO"),
        varias("21B", 1, 15000.0, "BIENES", "00001 - MEJORAMIENTO DE LOS SERVICIOS DE APOYO AL DESARROLLO PRODUCTIVO"),
        // Servicios que no son sobre bienes o locales de la entidad (aquí, un mantenimiento): el tema junta trabajos distintos.
        varias("20I", 2, 15000.0, "SERVICIOS", "SERVICIO DE MANTENIMIENTO DE LOCAL"), varias("20J", 1, 15000.0, "SERVICIOS", "SERVICIO DE MANTENIMIENTO DE LOCAL"),
        // Lo que ya ve `fraccionamiento`: un proveedor, solo, supera el tope.
        varias("20K", 3, 15000.0, "BIENES", "ADQUISICIÓN DE PINTURA LATEX"), varias("20L", 1, 9000.0, "BIENES", "ADQUISICIÓN DE PINTURA LATEX"),
        // Pagos de lo ya servido y emergencias declaradas en la orden.
        varias("20M", 2, 15000.0, "BIENES", "ADQUISICIÓN DE ARENA GRUESA CORRESPONDIENTE AL MES DE ENERO"),
        varias("20N", 1, 15000.0, "BIENES", "ADQUISICIÓN DE ARENA GRUESA CORRESPONDIENTE AL MES DE ENERO"),
        varias("20O", 2, 15000.0, "BIENES", "ADQUISICIÓN DE AGUA EMBOTELLADA POR EMERGENCIA"), varias("20P", 1, 15000.0, "BIENES", "ADQUISICIÓN DE AGUA EMBOTELLADA POR EMERGENCIA"),
        // Dos proveedores que no llegan al tope.
        varias("20Q", 2, 10000.0, "BIENES", "ADQUISICIÓN DE PAPEL BOND"), varias("20R", 1, 10000.0, "BIENES", "ADQUISICIÓN DE PAPEL BOND"),
    ].concat();
    assert_eq!(evaluar("fraccionamiento-repartido", &d), son(&["PE-RUC-20A+PE-RUC-20B", "PE-RUC-21A+PE-RUC-21B"]));
}

/// SPEC-0013 y SPEC-0014: la misma compra de un proveedor en 30 días, partida por el cambio de mes.
#[test]
fn fraccionamiento_corte_de_mes() {
    let menor = "Contrataciones hasta 8 UIT (No incluye las derivadas)";
    let orden = |prov: &str, fecha: &str, monto: f64, obj: &str, desc: &str| format!(
        "INSERT INTO orden VALUES ('{}','20505208626','E','LIMA','{prov}-{fecha}-{monto}','{desc}','{obj}','Emitida','{menor}',{monto},'Nuevos Soles','{prov}','P{prov}','{fecha}');", &fecha[..7]);
    let tres = |prov: &str, fechas: [&str; 3], obj: &str, desc: &str| fechas.iter().map(|f| orden(prov, f, 15000.0, obj, desc)).collect::<String>();
    let corte = ["2026-03-25", "2026-03-28", "2026-04-05"];
    // Tope de 2026: 8 × 5 500 = 44 000.
    let d = [
        // Alerta: dos órdenes a fin de marzo y una a comienzos de abril suman 45 000; ningún mes llega solo.
        tres("20A", corte, "BIENES", "ADQUISICIÓN DE CEMENTO PORTLAND"),
        // Alerta: un servicio sobre bienes de la entidad (alquiler).
        tres("20G", corte, "SERVICIOS", "SERVICIO DE ALQUILER DE CAMIONETA"),
        // Un tema sin objeto, un servicio que no es sobre bienes y un pago de lo ya servido: fuera desde la v2.
        tres("20B", corte, "BIENES", "ADQUISICIÓN DE MEDICAMENTOS"),
        tres("20F", corte, "SERVICIOS", "SERVICIO DE MANTENIMIENTO DE LOCAL"),
        tres("20H", corte, "BIENES", "ADQUISICIÓN DE ARENA GRUESA CORRESPONDIENTE AL MES DE MARZO"),
        // Desde la v3, la lista sin objeto es la unida de SPEC-0021: «accesorios» sale, como en `fraccionamiento-repartido`.
        tres("20J", corte, "BIENES", "ADQUISICIÓN DE ACCESORIOS"),
        // Lo que ya ve `fraccionamiento`: tres órdenes de marzo que superan el tope, más una de abril.
        tres("20C", ["2026-03-03", "2026-03-10", "2026-03-17"], "BIENES", "ADQUISICIÓN DE PINTURA LATEX"),
        orden("20C", "2026-04-02", 15000.0, "BIENES", "ADQUISICIÓN DE PINTURA LATEX"),
        // Diciembre y enero son años distintos; y más de 30 días entre la primera y la última.
        tres("20D", ["2026-12-20", "2026-12-28", "2027-01-05"], "BIENES", "ADQUISICIÓN DE FIERRO CORRUGADO"),
        tres("20E", ["2026-03-01", "2026-03-05", "2026-04-15"], "BIENES", "ADQUISICIÓN DE ARENA FINA"),
        // Temas distintos no se suman.
        orden("20I", "2026-03-26", 15000.0, "BIENES", "ADQUISICIÓN DE LADRILLO"), orden("20I", "2026-03-27", 15000.0, "BIENES", "ADQUISICIÓN DE TUBERIA PVC"),
        orden("20I", "2026-04-03", 15000.0, "BIENES", "ADQUISICIÓN DE CALAMINA"),
    ].concat();
    assert_eq!(evaluar("fraccionamiento-corte-de-mes", &d), son(&["PE-RUC-20A", "PE-RUC-20G"]));
}

/// SPEC-0018: servicios de poner o llevar un bien que una persona con negocio cobra en varias órdenes; los honorarios, no.
#[test]
fn fraccionamiento_persona() {
    let menor = "Contrataciones hasta 8 UIT (No incluye las derivadas)";
    let varias = |prov: &str, n: u32, monto: f64, obj: &str, desc: &str| (0..n).map(|i| format!(
        "INSERT INTO orden VALUES ('2026-03','20505208626','E','LIMA','{prov}-{i}','{desc}','{obj}','Emitida','{menor}',{monto},'Nuevos Soles','{prov}','P{prov}','2026-03-{:02}');", i + 1))
        .collect::<String>();
    // Tope de 2026: 8 × 5 500 = 44 000.
    let d = [
        varias("10A", 3, 15000.0, "SERVICIOS", "SERVICIO DE ALQUILER DE EQUIPO DE SONIDO"),
        // Una empresa: la ve `fraccionamiento`, no esta.
        varias("20B", 3, 15000.0, "SERVICIOS", "SERVICIO DE ALQUILER DE EQUIPO DE SONIDO"),
        // Honorarios, inmuebles, emergencias, pasajes y pagos de una orden anterior.
        varias("10C", 3, 15000.0, "SERVICIOS", "SERVICIO DE ASESORIA LEGAL"),
        varias("10D", 3, 15000.0, "SERVICIOS", "SERVICIO DE ALQUILER DE LOCAL PARA ALMACEN"),
        varias("10E", 3, 15000.0, "SERVICIOS", "SERVICIO DE TRANSPORTE DE AGUA POR EMERGENCIA"),
        varias("10F", 3, 15000.0, "SERVICIOS", "TRASLADO PERSONAL - PASAJES AEREOS"),
        varias("10G", 3, 15000.0, "SERVICIOS", "SERVICIO DE ALQUILER DE MEZCLADORA SEGUN ORDEN DE SERVICIO N° 00519-2025"),
        // Bienes, menos de tres órdenes y una suma bajo el tope.
        varias("10H", 3, 15000.0, "BIENES", "ALQUILER DE EQUIPO DE SONIDO"),
        varias("10I", 2, 40000.0, "SERVICIOS", "SERVICIO DE ALQUILER DE CAMIONETA"),
        varias("10J", 3, 10000.0, "SERVICIOS", "SERVICIO DE ALQUILER DE CAMIONETA"),
    ].concat();
    assert_eq!(evaluar("fraccionamiento-persona", &d), son(&["PE-RUC-10A"]));
}

/// SPEC-0020: la misma compra de un proveedor a lo largo del año, cuando ningún tramo de 30 días supera el tope solo.
#[test]
fn fraccionamiento_anual() {
    let menor = "Contrataciones hasta 8 UIT (No incluye las derivadas)";
    let orden = |prov: &str, fecha: &str, monto: f64, obj: &str, desc: &str| format!(
        "INSERT INTO orden VALUES ('{}','20000000001','E','LIMA','{prov}-{fecha}','{desc}','{obj}','Emitida','{menor}',{monto},'Nuevos Soles','{prov}','P{prov}','{fecha}');", &fecha[..7]);
    let tres = |prov: &str, monto: f64, obj: &str, desc: &str| ["2026-02-10", "2026-05-10", "2026-09-10"].map(|f| orden(prov, f, monto, obj, desc)).concat();
    // Tope de 2026: 44 000.
    let d = [
        tres("20A", 20000.0, "BIENES", "ADQUISICION DE CEMENTO PORTLAND"),
        tres("10B", 20000.0, "SERVICIOS", "SERVICIO DE ALQUILER DE CAMIONETA"),
        // La suma no llega; una sola orden de peso con dos muy pequeñas.
        tres("20C", 14000.0, "BIENES", "ADQUISICION DE CEMENTO PORTLAND"),
        orden("20D", "2026-02-10", 43000.0, "BIENES", "ADQUISICION DE ARENA"), orden("20D", "2026-05-10", 1000.0, "BIENES", "ADQUISICION DE ARENA"),
        orden("20D", "2026-09-10", 1000.0, "BIENES", "ADQUISICION DE ARENA"),
        // Un mes que ya supera el tope: es de `fraccionamiento`, aunque después haya más.
        orden("20E", "2026-02-10", 30000.0, "BIENES", "ADQUISICION DE PINTURA"), orden("20E", "2026-02-20", 30000.0, "BIENES", "ADQUISICION DE PINTURA"),
        orden("20E", "2026-09-10", 30000.0, "BIENES", "ADQUISICION DE PINTURA"),
        // Honorarios, una oficina como tema, otro año y meses ya servidos.
        tres("10F", 20000.0, "SERVICIOS", "SERVICIO DE ASESORIA LEGAL"),
        tres("20G", 20000.0, "BIENES", "SUB GERENCIA DE GESTION AMBIENTAL - ADQUISICION DE BOLSAS"),
        orden("20H", "2025-09-10", 20000.0, "BIENES", "ADQUISICION DE MADERA"), orden("20H", "2026-02-10", 20000.0, "BIENES", "ADQUISICION DE MADERA"),
        orden("20H", "2026-05-10", 20000.0, "BIENES", "ADQUISICION DE MADERA"),
        tres("20I", 20000.0, "SERVICIOS", "SERVICIO DE ALQUILER DE ALMACEN DEL MES DE ENERO"),
    ].concat();
    assert_eq!(evaluar("fraccionamiento-anual", &d), son(&["PE-RUC-10B", "PE-RUC-20A"]));
}

/// SPEC-0017: la misma compra repartida entre varios proveedores y partida por el cambio de mes.
#[test]
fn fraccionamiento_repartido_corte_de_mes() {
    let menor = "Contrataciones hasta 8 UIT (No incluye las derivadas)";
    let orden = |prov: &str, fecha: &str, desc: &str| format!(
        "INSERT INTO orden VALUES ('{}','20505208626','E','LIMA','{prov}-{fecha}','{desc}','BIENES','Emitida','{menor}',15000,'Nuevos Soles','{prov}','P{prov}','{fecha}');", &fecha[..7]);
    // Tope de 2026: 44 000.
    let d = [
        // Alerta: dos proveedores, dos órdenes a fin de marzo y una a comienzos de abril.
        orden("20A", "2026-03-25", "ADQUISICIÓN DE CEMENTO PORTLAND"), orden("20B", "2026-03-28", "ADQUISICIÓN DE CEMENTO PORTLAND"),
        orden("20A", "2026-04-05", "ADQUISICIÓN DE CEMENTO PORTLAND"),
        // Dentro de marzo, lo ve `fraccionamiento-repartido`; y un proveedor solo, `fraccionamiento-corte-de-mes`.
        orden("20C", "2026-03-03", "ADQUISICIÓN DE PINTURA LATEX"), orden("20D", "2026-03-10", "ADQUISICIÓN DE PINTURA LATEX"),
        orden("20C", "2026-03-17", "ADQUISICIÓN DE PINTURA LATEX"), orden("20D", "2026-04-02", "ADQUISICIÓN DE PINTURA LATEX"),
        orden("20E", "2026-03-25", "ADQUISICIÓN DE FIERRO CORRUGADO"), orden("20E", "2026-03-28", "ADQUISICIÓN DE FIERRO CORRUGADO"),
        orden("20E", "2026-04-05", "ADQUISICIÓN DE FIERRO CORRUGADO"),
        // Diciembre y enero; un tema sin objeto; más de 30 días.
        orden("20F", "2026-12-20", "ADQUISICIÓN DE ARENA GRUESA"), orden("20G", "2026-12-28", "ADQUISICIÓN DE ARENA GRUESA"),
        orden("20F", "2027-01-05", "ADQUISICIÓN DE ARENA GRUESA"),
        orden("20H", "2026-03-25", "ADQUISICIÓN DE INSUMOS"), orden("20I", "2026-03-28", "ADQUISICIÓN DE INSUMOS"), orden("20H", "2026-04-05", "ADQUISICIÓN DE INSUMOS"),
        orden("20J", "2026-03-01", "ADQUISICIÓN DE ARENA FINA"), orden("20K", "2026-03-05", "ADQUISICIÓN DE ARENA FINA"), orden("20J", "2026-04-15", "ADQUISICIÓN DE ARENA FINA"),
        // Desde la v2, la lista sin objeto es la unida de SPEC-0021: «suministros» sale.
        orden("20L", "2026-03-25", "ADQUISICIÓN DE SUMINISTROS"), orden("20M", "2026-03-28", "ADQUISICIÓN DE SUMINISTROS"), orden("20L", "2026-04-05", "ADQUISICIÓN DE SUMINISTROS"),
    ].concat();
    assert_eq!(evaluar("fraccionamiento-repartido-corte-de-mes", &d), son(&["PE-RUC-20A+PE-RUC-20B"]));
}

/// SPEC-0008 y SPEC-0009: servicios sobre bienes o locales de la entidad y mantenimiento de vehículos, sí;
/// otros mantenimientos y servicios de personas naturales, no.
#[test]
fn fraccionamiento_repartido_en_servicios() {
    let menor = "Contrataciones hasta 8 UIT (No incluye las derivadas)";
    let varias = |prov: &str, n: u32, desc: &str| (0..n).map(|i| format!(
        "INSERT INTO orden VALUES ('2026-03','20505208626','E','LIMA','{prov}-{i}','{desc}','SERVICIOS','Emitida','{menor}',15000,'Nuevos Soles','{prov}','P{prov}','2026-03-{:02}');", i + 1))
        .collect::<String>();
    let d = [
        // Alerta: el alquiler de una camioneta repartido entre dos empresas.
        varias("20A", 2, "SERVICIO DE ALQUILER DE CAMIONETA"), varias("20B", 1, "ALQUILER DE CAMIONETA PARA LA GERENCIA"),
        // «Mantenimiento correctivo» junta vehículos, edificios y equipos: fuera.
        varias("20C", 2, "SERVICIO DE MANTENIMIENTO CORRECTIVO DE ASCENSORES"), varias("20D", 1, "MANTENIMIENTO CORRECTIVO DE TABLEROS"),
        // Servicios de personas naturales (RUC 10): suelen ser locación.
        varias("10E", 2, "SERVICIO DE TRANSPORTE DE PERSONAL"), varias("10F", 1, "SERVICIO DE TRANSPORTE DE PERSONAL"),
        // SPEC-0009: el mantenimiento de vehículos sí; la orden de impresora del mismo tema no entra en la suma.
        varias("20G", 2, "MANTENIMIENTO PREVENTIVO DE CAMIONETA PLACA EGA-101"), varias("20H", 1, "MANTENIMIENTO PREVENTIVO DE VOLQUETE"),
        varias("20I", 2, "MANTENIMIENTO PREVENTIVO DE IMPRESORA"),
        // «Extractora» contiene «tractor», pero no es un vehículo (SPEC-0011).
        varias("20J", 2, "MANTENIMIENTO CORRECTIVO DE CAMPANA EXTRACTORA"), varias("20K", 1, "MANTENIMIENTO CORRECTIVO DE CAMPANA EXTRACTORA"),
    ].concat();
    assert_eq!(evaluar("fraccionamiento-repartido", &d), son(&["PE-RUC-20A+PE-RUC-20B", "PE-RUC-20G+PE-RUC-20H"]));
    let r = cargar_reglas(None).unwrap().into_iter().find(|r| r.id == "fraccionamiento-repartido").unwrap();
    let mut a = AlmacenDuck::en_memoria().unwrap();
    a.ejecutar(&d).unwrap();
    a.evaluar(&r).unwrap();
    let f = a.filas("SELECT detalle FROM alerta ORDER BY detalle", &[]).unwrap();
    assert!(f.iter().any(|x| x["detalle"].as_str().unwrap().contains("«alquiler camioneta» (servicios)")), "el detalle dice que son servicios: {f:?}");
    assert!(f.iter().any(|x| x["detalle"].as_str().unwrap().starts_with("3 órdenes de 2 proveedores sobre «mantenimiento preventivo» (servicios)")),
            "el mantenimiento cuenta solo las órdenes de vehículos: {f:?}");
}

#[test]
fn fraccionamiento_lee_el_objeto_y_no_el_tramite() {
    let menor = "Contrataciones hasta 8 UIT (No incluye las derivadas)";
    let con = |prov: &str, desc: &dyn Fn(usize) -> String| (0..3).map(|i| format!(
        "INSERT INTO orden VALUES ('2026-03','20505208626','E','LIMA','{prov}-{i}','{}','SERVICIOS','Emitida','{menor}',20000,'Nuevos Soles','{prov}','P','2026-03-{:02}');", desc(i), i + 1))
        .collect::<String>();
    let d = [
        // El objeto es vago; el destino no lo vuelve una misma compra.
        con("20I", &|_| "ADQUISICIÓN DE MATERIAL MÉDICO PARA EL HOSPITAL REGIONAL".into()),
        // Recibos de un servicio público: no hay concurso que evitar.
        con("20J", &|_| "SERVICIO DE ENERGÍA ELÉCTRICA CORRESPONDIENTE AL MES DE FEBRERO".into()),
        // No dice qué se compró.
        con("20K", &|_| "CUMPLIMIENTO DE METAS PROGRAMADAS".into()),
        // La misma fórmula delante de bienes distintos.
        con("20L", &|i| format!("LA PRESENTE ORDEN DE COMPRA TIENE POR OBJETO LA ADQUISICIÓN DE {} PARA LA OBRA", ["AGREGADOS", "CEMENTO", "FIERRO"][i])),
        // El mismo código de documento delante de servicios distintos.
        con("20M", &|i| format!("ANEXO 5 N° 201{i}***META 197***{}", ["ALQUILER DE GRUPO ELECTRÓGENO", "PASAJES TERRESTRES", "FUMIGACIÓN"][i])),
        // Detrás del código, el mismo servicio: sí es una pregunta.
        con("20N", &|i| format!("ANEXO 5 N° 201{i}***META 197***ALQUILER DE AVIONETA")),
    ].concat();
    assert_eq!(evaluar("fraccionamiento", &d), son(&["PE-RUC-20N"]));
}

/// SPEC-0002, fase 3: ve variantes en plural y compras distintas para la misma obra, sin duplicar alertas.
/// Describe la v3 candidata (docs/candidatas/fraccionamiento-v3), que no pasó la regla de decisión: la vigente es la v2.
#[test]
#[ignore = "v3 candidata descartada en SPEC-0002 fase 3; se activa si se adopta"]
fn fraccionamiento_une_plurales_y_compras_de_una_misma_obra() {
    let menor = "Contrataciones hasta 8 UIT (No incluye las derivadas)";
    let con = |prov: &str, monto: u32, descs: &[String]| descs.iter().enumerate().map(|(i, d)| format!(
        "INSERT INTO orden VALUES ('2026-03','20505208626','E','LIMA','{prov}-{i}','{d}','BIENES','Emitida','{menor}',{monto},'Nuevos Soles','{prov}','P','2026-03-{:02}');", i + 1))
        .collect::<String>();
    let obra = "PARA LA OBRA MEJORAMIENTO DEL CAMINO VECINAL DEL SECTOR ALTO";
    let para = |cosas: &[&str]| cosas.iter().map(|x| format!("ADQUISICIÓN DE {x} {obra}")).collect::<Vec<_>>();
    let d = [
        // Singular y plural son la misma necesidad.
        con("20P", 20000, &["ADQUISICIÓN DE EQUIPO DE PROTECCIÓN PERSONAL".into(), "ADQUISICIÓN DE EQUIPOS DE PROTECCIÓN PERSONAL".into(),
            "ADQUISICIÓN DE EQUIPOS DE PROTECCIÓN PERSONAL".into()]),
        // Tres bienes distintos para la misma obra.
        con("20Q", 20000, &para(&["CEMENTO", "FIERRO CORRUGADO", "AGREGADOS"])),
        // Dos órdenes no bastan, aunque superen el tope.
        con("20R", 30000, &para(&["CEMENTO", "FIERRO CORRUGADO"])),
        // Un solo tema y una sola obra: una alerta, no dos.
        con("20S", 20000, &para(&["CEMENTO", "CEMENTO", "CEMENTO"])),
    ].concat();
    assert_eq!(evaluar("fraccionamiento", &d), son(&["PE-RUC-20P", "PE-RUC-20Q", "PE-RUC-20S"]));
    let mut a = AlmacenDuck::en_memoria().unwrap();
    a.ejecutar(&d).unwrap();
    let r = cargar_reglas(None).unwrap().into_iter().find(|r| r.id == "fraccionamiento").unwrap();
    assert_eq!(a.evaluar(&r).unwrap(), 3, "cada proveedor debe tener una sola alerta");
}

#[test]
fn proveedor_nuevo() {
    let socio = |r: &str, desde: &str| format!("INSERT INTO socio VALUES ('{r}','x{r}','N','SOCIO','{desde}');");
    let d = [proceso("o", LP, 3, "2026-01-01"),
        gana("o", "20nuevo", 300000.0, "2026-02-01"), socio("20nuevo", "2025-12-01"),
        gana("o", "20chico", 500.0, "2026-02-01"), socio("20chico", "2025-12-01"),
        gana("o", "20viejo", 300000.0, "2026-02-01"), socio("20viejo", "2015-12-01"), socio("20viejo", "2025-12-01"),
    ].concat();
    assert_eq!(evaluar("proveedor-nuevo", &d), son(&["PE-RUC-20nuevo"]));
}

/// DT-015: la lista de socios es la de hoy; el detalle no afirma que no hubo socios más antiguos.
#[test]
fn proveedor_nuevo_dice_que_la_lista_de_socios_es_la_vigente() {
    let d = [proceso("o", LP, 3, "2026-01-01"), gana("o", "20nuevo", 300000.0, "2026-02-01"),
        "INSERT INTO socio VALUES ('20nuevo','x','N','SOCIO','2025-12-01');".to_owned()].concat();
    let mut a = AlmacenDuck::en_memoria().unwrap();
    a.ejecutar(&d).unwrap();
    let r = cargar_reglas(None).unwrap().into_iter().find(|r| r.id == "proveedor-nuevo").unwrap();
    a.evaluar(&r).unwrap();
    let f = a.filas("SELECT detalle FROM alerta", &[]).unwrap();
    assert_eq!(f.len(), 1);
    assert_eq!(f[0]["detalle"].as_str(), Some("Entre los socios y representantes que figuran en la lista vigente del RNP, el registro más antiguo es del 2025-12-01, 62 días antes de la buena pro; quien dejó la empresa antes no figura."));
}

/// DT-012: dos alertas del mismo par con la misma fecha tienen id distinto, y el mismo dato da el mismo id.
#[test]
fn el_id_distingue_alertas_del_mismo_par_y_fecha() {
    let menor = "Contrataciones hasta 8 UIT (No incluye las derivadas)";
    let d: String = ["ADQUISICIÓN DE TÓNER PARA IMPRESORA", "ADQUISICIÓN DE PAPEL BOND A4"].iter().enumerate()
        .flat_map(|(k, desc)| (0..3).map(move |i| format!(
            "INSERT INTO orden VALUES ('2026-03','20505208626','E','LIMA','{k}-{i}','{desc}','BIENES','Emitida','{menor}',20000,'Nuevos Soles','20Z','P','2026-03-{:02}');", i + 1)))
        .collect();
    let mut a = AlmacenDuck::en_memoria().unwrap();
    a.ejecutar(&d).unwrap();
    let r = cargar_reglas(None).unwrap().into_iter().find(|r| r.id == "fraccionamiento").unwrap();
    let ids = |a: &mut AlmacenDuck| {
        a.evaluar(&r).unwrap();
        a.filas("SELECT id FROM alerta ORDER BY id", &[]).unwrap().iter().map(|f| f["id"].as_str().unwrap().to_owned()).collect::<Vec<_>>()
    };
    let primera = ids(&mut a);
    assert_eq!(primera.len(), 2, "dos temas del mismo par y mes son dos alertas");
    assert_ne!(primera[0], primera[1], "mismo par y misma fecha, pero alertas distintas: el id debe distinguirlas");
    assert_eq!(ids(&mut a), primera, "el mismo dato debe dar el mismo id en cada corrida");
}

/// DT-011: órdenes de un mes de 2027 o de 2028 con la UIT de ese año.
fn ordenes_de(anio: u32) -> String {
    let menor = "Contrataciones hasta 8 UIT (No incluye las derivadas)";
    (0..3).map(|i| format!(
        "INSERT INTO orden VALUES ('{anio}-01','20505208626','E','LIMA','{anio}-{i}','ADQUISICIÓN DE TÓNER PARA IMPRESORA','BIENES','Emitida','{menor}',20000,'Nuevos Soles','20Y','P','{anio}-01-{:02}');", i + 1))
        .collect()
}

/// DT-011: la UIT de 2027 (DS 325-2026-EF, S/ 5 700) da un tope de S/ 45 600.
#[test]
fn fraccionamiento_conoce_la_uit_de_2027() {
    let mut a = AlmacenDuck::en_memoria().unwrap();
    a.ejecutar(&ordenes_de(2027)).unwrap();
    let r = cargar_reglas(None).unwrap().into_iter().find(|r| r.id == "fraccionamiento").unwrap();
    assert_eq!(a.evaluar(&r).unwrap(), 1, "tres órdenes de S/ 20 000 en enero de 2027 superan el tope");
    let f = a.filas("SELECT referencia FROM alerta", &[]).unwrap();
    assert_eq!(f[0]["referencia"].as_f64(), Some(45600.0));
}

/// DT-011: un año sin UIT no es «sin alerta»: la regla falla y dice qué año y qué falta.
#[test]
fn un_anio_sin_uit_es_un_error_que_lo_nombra() {
    let mut a = AlmacenDuck::en_memoria().unwrap();
    a.ejecutar(&ordenes_de(2028)).unwrap();
    let r = cargar_reglas(None).unwrap().into_iter().find(|r| r.id == "fraccionamiento").unwrap();
    let e = a.evaluar(&r).expect_err("un año sin UIT debe ser un error, no cero alertas");
    assert!(e.message.contains("UIT de 2028") && e.message.contains("uit_2028"), "el error debe nombrar el año y qué falta: {}", e.message);
}

/// Datos inventados para cada regla, con los empates que la vuelven sensible al orden de las filas.
fn con_empates(regla: &str) -> Vec<String> {
    let adj = |o: &str, a: &str, prov: &str, monto: f64, fecha: &str| format!(
        "INSERT INTO adjudicacion VALUES ('2026-01','{o}','{a}','PE-RUC-{prov}','P{prov}',{monto},'PEN','{fecha}');");
    let menor = "Contrataciones hasta 8 UIT (No incluye las derivadas)";
    match regla {
        // Dos ganadores con el mismo monto: ¿a cuál señala?
        "postor-unico" => vec![comparables(1000, 30, 0, LP, "LOSA DEPORTIVA"), compra(1, LP, "E1", "LOSA DEPORTIVA", &["20A"]),
            adj("o1", "1-b", "20B", 10.0, "2026-02-01")],
        "plazo-corto" => (0..60).flat_map(|i| [proceso(&format!("n{i}"), LP, 3, "2026-01-01"), adj(&format!("n{i}"), "a", &format!("20N{i}"), 1.0, "2026-02-10")])
            .chain([proceso("pc", LP, 3, "2026-01-01"), adj("pc", "a1", "20C", 5.0, "2026-01-08"), adj("pc", "a2", "20D", 5.0, "2026-01-08")]).collect(),
        // Una adjudicación con dos proveedores (consorcio).
        "monto-crece" => vec![proceso("mc", LP, 3, "2026-01-01"), adj("mc", "a1", "20E", 100.0, "2026-02-01"), adj("mc", "a1", "20F", 100.0, "2026-02-01"),
            "INSERT INTO contrato VALUES ('2026-01','mc','c1','a1','C1',100,'PEN',130,'2026-01-01',NULL,NULL);".into()],
        // El proveedor gana cinco procesos por el mismo monto (¿cuál es «el mayor»?) y su nombre aparece de dos formas.
        "concentracion" => (0..9).flat_map(|i| [proceso(&format!("c{i}"), LP, 3, "2026-01-01"), match i {
            0 => "INSERT INTO adjudicacion VALUES ('2026-01','c0','a-c0','PE-RUC-20G','P20G SAC',100,'PEN','2026-02-01');".into(),
            1..5 => gana(&format!("c{i}"), "20G", 100.0, "2026-02-01"),
            _ => gana(&format!("c{i}"), "20H", 100.0, "2026-02-01"),
        }]).collect(),
        // Dos resoluciones que empiezan el mismo día.
        "proveedor-sancionado" => vec![proceso("ps", LP, 3, "2026-01-01"), gana("ps", "20J", 100.0, "2026-02-01"),
            "INSERT INTO sancion VALUES ('20J','P','2026-01-01','2026-12-31','R-1','M');".into(),
            "INSERT INTO sancion VALUES ('20J','P','2026-01-01','2026-12-31','R-2','M');".into()],
        // El ganador escribe su nombre de dos formas, con montos sensibles al orden, y cada proceso tiene dos ítems de igual monto.
        "unico-repetido" => [("P", 23323.549, "2025-01-10"), ("P SAC", 19463.965, "2025-06-10"), ("P", 23612.411, "2026-01-10")].iter().enumerate()
            .flat_map(|(i, (nombre, m, f))| [proceso(&format!("u{i}"), LP, 1, f), oferta(&format!("80{i}"), 1, "20R"), rubro(&format!("u{i}"), "50131701"),
                rubro(&format!("u{i}"), "50221101"), adj(&format!("u{i}"), &format!("80{i}-20R"), "20R", *m, "2026-02-01").replace("'P20R'", &format!("'{nombre}'"))]).collect(),
        // El mismo RUC escrito con dos nombres en la lista de postores.
        "socios-comunes" => vec![proceso("sc", LP, 2, "2026-01-01"), oferta("700", 1, "20K"),
            oferta("700", 1, "20K").replace("'P20K'", "'P20K SAC'"), oferta("700", 1, "20L"),
            gana("sc", "20K", 10.0, "2026-02-01").replace("a-sc", "700-20K"),
            "INSERT INTO socio VALUES ('20K','x','N','SOCIO','2020-01-01');".into(), "INSERT INTO socio VALUES ('20L','x','N','SOCIO','2020-01-01');".into()],
        // Dos ítems del mismo proveedor, con su nombre escrito de dos formas.
        "proveedor-nuevo" => vec![proceso("pn", LP, 3, "2026-01-01"), gana("pn", "20M", 300000.0, "2026-02-01"),
            adj("pn", "a2", "20M", 1000.0, "2026-02-01").replace("'P20M'", "'P20M SAC'"),
            "INSERT INTO socio VALUES ('20M','xm','N','SOCIO','2025-12-01');".into()],
        // Montos cuya suma en coma flotante, impresa con dos decimales, depende del orden (…,92 o …,93).
        "fraccionamiento" => [23323.549, 19463.965, 23612.411].iter().enumerate().map(|(i, m)| format!(
            "INSERT INTO orden VALUES ('2026-03','20505208626','E','LIMA','o{i}','ADQUISICIÓN DE TÓNER PARA IMPRESORA','BIENES','Emitida','{menor}',{m},'Nuevos Soles','20Z','P','2026-03-0{}');", i + 1)).collect(),
        // Los mismos montos repartidos entre dos proveedores; uno escribe su nombre de dos formas.
        "fraccionamiento-repartido" => [("20X", "P", 23323.549), ("20X", "P SAC", 19463.965), ("20Y", "Q", 23612.411)].iter().enumerate()
            .map(|(i, (ruc, nombre, m))| format!(
                "INSERT INTO orden VALUES ('2026-03','20505208626','E','LIMA','r{i}','ADQUISICIÓN DE TÓNER PARA IMPRESORA','BIENES','Emitida','{menor}',{m},'Nuevos Soles','{ruc}','{nombre}','2026-03-0{}');", i + 1)).collect(),
        // Los mismos montos a los dos lados del cambio de mes; el proveedor escribe su nombre de dos formas.
        "fraccionamiento-corte-de-mes" => [("P", 23323.549, "2026-03-28"), ("P SAC", 19463.965, "2026-03-30"), ("P", 23612.411, "2026-04-02")].iter()
            .enumerate().map(|(i, (nombre, m, f))| format!(
                "INSERT INTO orden VALUES ('{}','20505208626','E','LIMA','m{i}','ADQUISICIÓN DE TÓNER PARA IMPRESORA','BIENES','Emitida','{menor}',{m},'Nuevos Soles','20W','{nombre}','{f}');", &f[..7])).collect(),
        // Los mismos montos, a una persona cuyo nombre aparece de dos formas.
        "fraccionamiento-anual" => [("P", 23323.549, "02-10"), ("P SAC", 19463.965, "05-10"), ("P", 23612.411, "09-10")].iter().enumerate().map(|(i, (nombre, m, f))| format!(
            "INSERT INTO orden VALUES ('2026-{}','20000000001','E','LIMA','O-{i}','ADQUISICION DE CEMENTO','BIENES','Emitida','{menor}',{m},'Nuevos Soles','20P','{nombre}','2026-{f}');", &f[..2])).collect(),
        "fraccionamiento-persona" => [("P", 23323.549), ("P SAC", 19463.965), ("P", 23612.411)].iter().enumerate().map(|(i, (nombre, m))| format!(
            "INSERT INTO orden VALUES ('2026-03','20505208626','E','LIMA','p{i}','ALQUILER DE EQUIPO DE SONIDO','SERVICIOS','Emitida','{menor}',{m},'Nuevos Soles','10Z','{nombre}','2026-03-0{}');", i + 1)).collect(),
        // Montos sensibles al orden, a los dos lados del cambio de mes, entre dos proveedores; uno con dos nombres.
        "fraccionamiento-repartido-corte-de-mes" => [("20U", "P", 23323.549, "2026-03-28"), ("20V", "Q", 19463.965, "2026-03-30"), ("20U", "P SAC", 23612.411, "2026-04-02")]
            .iter().enumerate().map(|(i, (ruc, nombre, m, f))| format!(
                "INSERT INTO orden VALUES ('{}','20505208626','E','LIMA','x{i}','ADQUISICIÓN DE TÓNER PARA IMPRESORA','BIENES','Emitida','{menor}',{m},'Nuevos Soles','{ruc}','{nombre}','{f}');", &f[..7])).collect(),
        // Dos empresas que se turnan, con el nombre del ganador y de la entidad escritos de dos formas.
        "ganadores-se-turnan" => ["20A", "20B", "20A", "20B", "20A"].iter().enumerate().flat_map(|(i, g)| {
            let nombre = if i % 2 == 0 { format!("P{g}") } else { format!("P{g} SAC") };
            let entidad = if i < 2 { "E" } else { "E SAC" };
            vec![format!("INSERT INTO buena_pro VALUES (2025,'t{i}','1','PE-RUC-20E','{entidad}','Bien','{LP}','DIESEL B5','Contratado',100,{m},\
                    'PE-RUC-{g}','{nombre}','2025-01-01','2025-02-0{}');", i + 1, m = [23323.549, 19463.965, 23612.411, 100.0, 90.0][i]),
                 format!("INSERT INTO oferta VALUES (2025,'t{i}','1','PE-RUC-20A','PA',NULL);"),
                 format!("INSERT INTO oferta VALUES (2025,'t{i}','1','PE-RUC-20B','PB',NULL);")]
        }).collect(),
        // La que siempre pierde, frente a una ganadora que escribe su nombre de dos formas.
        "oferta-de-resguardo" => (0..6).flat_map(|i| {
            let nombre = if i % 2 == 0 { "PG" } else { "PG SAC" };
            vec![format!("INSERT INTO buena_pro VALUES (2025,'r{i}','1','PE-RUC-20E','E','Bien','{LP}','DIESEL','Contratado',100,{m},\
                    'PE-RUC-20G','{nombre}','2025-01-01','2025-02-0{}');", i + 1, m = [23323.549, 19463.965, 23612.411, 100.0, 90.0, 80.0][i]),
                 format!("INSERT INTO oferta VALUES (2025,'r{i}','1','PE-RUC-20G','PG',NULL);"),
                 format!("INSERT INTO oferta VALUES (2025,'r{i}','1','PE-RUC-20R','PR',NULL);")]
        }).collect(),
        // El consorcio gana dos ítems con el nombre escrito de dos formas; su integrante ofertó sola en los dos.
        "consorcio-y-oferta-propia" => (0..2).flat_map(|i| {
            let nombre = if i == 0 { "CONSORCIO UNO" } else { "CONSORCIO UNO SAC" };
            vec![format!("INSERT INTO buena_pro VALUES (2025,'k1','{}','PE-RUC-20E','E','Obra','{LP}','OBRA','Contratado',100,{m},\
                    'PE-RUC-1000001','{nombre}','2025-01-01','2025-02-0{}');", i + 1, i + 1, m = [23323.549, 19463.965][i]),
                 format!("INSERT INTO oferta VALUES (2025,'k1','{}','PE-RUC-20A','PA',NULL);", i + 1),
                 format!("INSERT INTO consorcio VALUES (2025,'PE-RUC-1000001','{nombre}','PE-RUC-20A','{}');", if i == 0 { "PA" } else { "PA SAC" })]
        }).collect(),
        otra => panic!("{otra}: añade sus datos con empates a con_empates"),
    }
}

/// DT-012 promete «mismos datos, mismo id»: cada regla debe dar las mismas alertas, con el mismo id y el mismo texto,
/// cargue las filas en un orden o en el inverso, y nunca dos alertas con el mismo id.
#[test]
fn el_id_no_depende_del_orden_de_los_datos() {
    let mut fallas = Vec::new();
    for r in cargar_reglas(None).unwrap() {
        let datos = con_empates(&r.id);
        let alertas = |orden: Vec<&String>| {
            let mut a = AlmacenDuck::en_memoria().unwrap();
            a.ejecutar(&orden.into_iter().map(String::as_str).collect::<String>()).unwrap();
            a.evaluar(&r).unwrap();
            a.filas("SELECT id, ocid, sujeto_id, sujeto, detalle FROM alerta ORDER BY ALL", &[]).unwrap()
                .iter().map(|f| ["id", "ocid", "sujeto_id", "sujeto", "detalle"].map(|c| f[c].to_string())).collect::<Vec<_>>()
        };
        let (directo, inverso) = (alertas(datos.iter().collect()), alertas(datos.iter().rev().collect()));
        assert!(!directo.is_empty(), "{}: los datos con empates deben dar al menos una alerta", r.id);
        if directo != inverso {
            fallas.push(format!("{}: el orden de las filas cambia la alerta\n  {directo:?}\n  {inverso:?}", r.id));
        }
        let ids: BTreeSet<_> = directo.iter().map(|f| &f[0]).collect();
        if ids.len() != directo.len() {
            fallas.push(format!("{}: {} alertas con {} id distintos {directo:?}", r.id, directo.len(), ids.len()));
        }
    }
    assert!(fallas.is_empty(), "{}", fallas.join("\n"));
}

/// DT-020: los datos cubren 2024 y principios de 2025, cuando regía el TUO de la Ley 30225; toda ficha debe citarlo.
#[test]
fn toda_regla_cita_la_ley_anterior() {
    for r in cargar_reglas(None).unwrap() {
        let anterior = r.norma_anterior.as_deref().unwrap_or_default();
        assert!(anterior.contains("Ley 30225"), "{}: falta la norma del TUO de la Ley 30225 para lo convocado antes del 22-04-2025", r.id);
        assert!(r.norma.contains("32069"), "{}: la norma vigente debe ser de la Ley 32069", r.id);
    }
}

#[test]
fn reevaluar_no_duplica() {
    let mut a = AlmacenDuck::en_memoria().unwrap();
    a.ejecutar(&(comparables(1000, 30, 0, LP, "LOSA DEPORTIVA") + &compra(1, LP, "E1", "LOSA DEPORTIVA", &["A"]))).unwrap();
    let r = cargar_reglas(None).unwrap().into_iter().find(|r| r.id == "postor-unico").unwrap();
    assert_eq!((a.evaluar(&r).unwrap(), a.evaluar(&r).unwrap()), (1, 1));
    assert_eq!(a.filas("SELECT * FROM alerta", &[]).unwrap().len(), 1);
}

/// DT-003: una regla exige las fuentes que lee, ni más ni menos.
#[test]
fn fraccionamiento_corre_sin_oece() {
    let a = AlmacenDuck::en_memoria().unwrap();
    a.ejecutar("INSERT INTO archivo_fuente VALUES ('ordenes-2026-03','u','h',now()::TIMESTAMP,1)").unwrap();
    let reglas = cargar_reglas(None).unwrap();
    let regla = |id: &str| reglas.iter().find(|r| r.id == id).unwrap();
    assert!(a.faltantes(regla("fraccionamiento")).unwrap().is_empty(), "con solo órdenes, fraccionamiento debe correr");
    // Las que leen tablas del OECE siguen sin correr y dicen qué falta.
    assert_eq!(a.faltantes(regla("monto-crece")).unwrap(), ["oece"]);
    assert_eq!(a.faltantes(regla("proveedor-sancionado")).unwrap(), ["oece", "sancion"]);
}

/// Cada tabla que lee el SQL de una regla tiene su fuente en `requiere`: declarar de menos no debilita el aviso.
#[test]
fn toda_regla_declara_las_fuentes_que_lee() {
    let fuente = |tabla: &str| match tabla {
        "proceso" | "adjudicacion" | "contrato" | "postor" | "item" | "documento" => Some("oece"),
        "orden" => Some("ordenes"),
        "socio" => Some("socio"),
        "oferta" => Some("ofertas"),
        "consorcio" => Some("consorcios"),
        "comite" => Some("comites"),
        "buena_pro" => Some("buenapro"),
        "directa" => Some("directas"),
        "contrato_seace" => Some("contratos"),
        "sancion" => Some("sancion"),
        _ => None,
    };
    for r in cargar_reglas(None).unwrap() {
        let palabras: Vec<String> = r.sql.to_lowercase().split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .filter(|p| !p.is_empty()).map(str::to_owned).collect();
        let leidas: BTreeSet<&str> = palabras.windows(2).filter(|w| w[0] == "from" || w[0] == "join")
            .filter_map(|w| fuente(&w[1])).collect();
        assert!(!leidas.is_empty(), "{}: no encontré qué tablas lee", r.id);
        for f in leidas {
            assert!(r.requiere.iter().any(|x| x == f), "{} lee tablas de «{f}» y no lo declara en requiere", r.id);
        }
    }
}

#[test]
fn sin_su_fuente_una_regla_no_esta_disponible() {
    let a = AlmacenDuck::en_memoria().unwrap();
    let r = cargar_reglas(None).unwrap().into_iter().find(|r| r.id == "socios-comunes").unwrap();
    assert_eq!(a.faltantes(&r).unwrap(), ["oece", "socio", "ofertas"]);
    a.ejecutar("INSERT INTO archivo_fuente VALUES ('oece-2026-01','u','h',now()::TIMESTAMP,1), ('socio','u','h',now()::TIMESTAMP,1), ('ofertas-2026','u','h',now()::TIMESTAMP,1)").unwrap();
    assert!(a.faltantes(&r).unwrap().is_empty());
}
