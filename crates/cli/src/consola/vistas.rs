//! Qué muestra cada pantalla. Solo pide datos a `Servicio`: aquí no hay SQL ni nada que dibuje.
use crate::{revisiones::Revision, servicio::{extracto, Filtro, Servicio, AVISO}, territorio::FiltroEntidades};
use corrup_aplicacion::{informe_md, Resultado};
use corrup_dominio::{Regla, Ruc};
use serde_json::{json, Value};
use std::{collections::BTreeMap, fmt::Write as _};

#[derive(Clone, Debug, PartialEq)]
pub enum Destino {
    Inicio,
    Casos(Filtro),
    Regiones,
    Entidades(FiltroEntidades),
    Entidad(String),
    Proveedores(u32),
    Proveedor(String),
    Reglas,
    Revisiones,
    Datos,
    Caso(String),
    Expediente(String),
    Buscar(String),
    /// Usa la red la primera vez: se confirma antes.
    Documento(String),
    /// Reescribe las alertas: se confirma antes.
    Analizar,
}

impl Destino {
    pub fn casos(f: Filtro) -> Self {
        Self::Casos(Filtro { limite: 200, pagina: f.pagina.max(1), ..f })
    }
    pub fn entidades(f: FiltroEntidades) -> Self {
        Self::Entidades(FiltroEntidades { limite: 1_000, pagina: f.pagina.max(1), ..f })
    }
    /// La misma pantalla en otra página, si tiene páginas.
    pub fn en_pagina(&self, p: u32) -> Option<Self> {
        match self {
            Self::Casos(f) => Some(Self::Casos(Filtro { pagina: p, ..f.clone() })),
            Self::Entidades(f) => Some(Self::Entidades(FiltroEntidades { pagina: p, ..f.clone() })),
            Self::Proveedores(_) => Some(Self::Proveedores(p)),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Celda {
    pub t: String,
    /// Por lo que se ordena; sin número se ordena por el texto.
    pub n: Option<f64>,
}

pub struct Columna {
    pub t: &'static str,
    /// Ancho fijo, o 0 para repartirse el sobrante.
    pub ancho: u16,
    pub derecha: bool,
}

#[derive(Default)]
pub struct Renglon {
    pub celdas: Vec<Celda>,
    pub destino: Option<Destino>,
    pub detalle: String,
    pub revisable: Option<Revision>,
}

pub struct Paginas { pub actual: u32, pub por_pagina: u32, pub total: i64 }

pub enum Contenido {
    Tabla { columnas: Vec<Columna>, filas: Vec<Renglon>, paginas: Option<Paginas> },
    Texto(String),
}

pub struct Pestana { pub nombre: String, pub contenido: Contenido }

pub struct Vista {
    pub titulo: String,
    pub resumen: Vec<String>,
    pub pestanas: Vec<Pestana>,
    pub revisable: Option<Revision>,
}

/// Quita caracteres de control: un texto de la fuente no debe poder mover el cursor ni colorear la terminal.
pub fn limpio(t: &str) -> String {
    t.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn miles(n: f64) -> String {
    let e = format!("{:.0}", n.abs());
    let mut s = String::new();
    for (i, c) in e.chars().enumerate() {
        if i > 0 && (e.len() - i) % 3 == 0 { s.push(' '); }
        s.push(c);
    }
    if n < 0.0 && e != "0" { format!("-{s}") } else { s }
}

/// Montos cortos para tablas: «950 123», «12,3 M», «1 204 M».
pub fn corto(n: f64) -> String {
    match n.abs() {
        x if x >= 1e8 => format!("{} M", miles(n / 1e6)),
        x if x >= 1e6 => format!("{:.1} M", n / 1e6).replace('.', ","),
        _ => miles(n),
    }
}

fn barra(parte: f64, ancho: usize) -> String {
    let n = (parte.clamp(0.0, 1.0) * ancho as f64).round() as usize;
    "█".repeat(if parte > 0.0 { n.max(1) } else { 0 })
}

fn txt(v: &Value) -> Celda {
    Celda { t: match v {
        Value::Null => "—".into(),
        Value::String(s) => limpio(s),
        Value::Array(a) => a.iter().map(|x| txt(x).t).collect::<Vec<_>>().join(", "),
        o => o.to_string(),
    }, n: None }
}
fn num(v: &Value) -> Celda { Celda { t: v.as_f64().map_or("—".into(), miles), n: v.as_f64() } }
fn plata(v: &Value) -> Celda { Celda { t: v.as_f64().map_or("—".into(), corto), n: v.as_f64() } }
fn dec(v: &Value) -> Celda { Celda { t: v.as_f64().map_or("—".into(), |x| format!("{x:.1}").replace('.', ",")), n: v.as_f64() } }
fn col(t: &'static str, ancho: u16) -> Columna { Columna { t, ancho, derecha: false } }
fn der(t: &'static str, ancho: u16) -> Columna { Columna { t, ancho, derecha: true } }
fn lista(v: &Value) -> &[Value] { v.as_array().map_or(&[], Vec::as_slice) }
fn tabla(nombre: impl Into<String>, columnas: Vec<Columna>, filas: Vec<Renglon>) -> Pestana {
    Pestana { nombre: format!("{} ({})", nombre.into(), filas.len()), contenido: Contenido::Tabla { columnas, filas, paginas: None } }
}
fn paginada(nombre: &str, columnas: Vec<Columna>, filas: Vec<Renglon>, actual: u32, por_pagina: u32, total: i64) -> Pestana {
    Pestana { nombre: nombre.into(), contenido: Contenido::Tabla { columnas, filas, paginas: Some(Paginas { actual, por_pagina, total }) } }
}
fn texto(nombre: &str, t: String) -> Pestana { Pestana { nombre: nombre.into(), contenido: Contenido::Texto(t) } }
fn vista(titulo: impl Into<String>, resumen: Vec<String>, pestanas: Vec<Pestana>) -> Vista {
    Vista { titulo: limpio(&titulo.into()), resumen, pestanas, revisable: None }
}
/// Solo un RUC válido lleva al perfil: un consorcio trae un código que no lo es.
fn a_proveedor(ruc: &str) -> Option<Destino> { ruc.parse::<Ruc>().ok().map(|r| Destino::Proveedor(r.as_str().to_owned())) }

fn marca(r: Option<&Revision>) -> Celda {
    Celda { t: r.map_or("", |r| match r.veredicto.as_str() { "en_pie" => "● en pie", "explicada" => "○ explicada", _ => "? dudosa" }).into(), n: None }
}

/// CA-6: ninguna alerta se muestra sin su madurez y sus explicaciones inocentes.
fn fichas(reglas: &[Regla], ids: &[Value]) -> String {
    let mut s = String::new();
    for r in ids.iter().filter_map(|i| reglas.iter().find(|r| i == r.id.as_str())) {
        let _ = write!(s, "\n## {}\n{} · peso {}\n{}\n\nPuede ser normal si:\n", r.titulo, madurez(r), r.peso, r.pregunta);
        for e in &r.explicaciones_inocentes { let _ = writeln!(s, "- {e}"); }
    }
    s
}

fn madurez(r: &Regla) -> String { json!(r.madurez).as_str().unwrap_or("experimental").to_owned() }

fn casos(s: &Servicio, f: &Filtro, nombre: &str) -> Resultado<Pestana> {
    let (reglas, rev) = (s.reglas()?, s.revisiones()?);
    let (total, filas) = s.alertas(f)?;
    let filas = filas.into_iter().map(|c| {
        let c = Value::Object(c);
        let clave = c["clave"].as_str().unwrap_or_default().to_owned();
        let mut d = format!("# {}\n{}\n", txt(&c["entidad"]).t, txt(&c["departamento"]).t);
        if let Some(o) = c["objeto"].as_str() { let _ = writeln!(d, "\n{}", limpio(o)); }
        d.push_str("\nLo que dicen los datos:\n");
        for x in lista(&c["senales"]) { let _ = writeln!(d, "- {}", txt(x).t); }
        if let Some(r) = rev.get(&clave) { let _ = writeln!(d, "\nTu revisión: {} {}", marca(Some(r)).t, limpio(&r.nota)); }
        d.push_str(&fichas(&reglas, lista(&c["reglas"])));
        Renglon {
            celdas: vec![num(&c["puntaje"]), txt(&c["entidad"]), txt(&c["reglas"]), plata(&c["monto_pen"]), txt(&c["fecha"]), marca(rev.get(&clave))],
            destino: Some(c["ocid"].as_str().map_or_else(|| Destino::Caso(clave.clone()), |o| Destino::Expediente(o.to_owned()))),
            detalle: d,
            revisable: Some(Revision { clave, veredicto: String::new(), nota: String::new(), reglas: txt(&c["reglas"]).t, entidad: txt(&c["entidad"]).t, cuando: String::new() }),
        }
    }).collect();
    Ok(paginada(nombre, vec![der("Peso", 5), col("Entidad", 0), col("Señales", 26), der("S/", 9), col("Fecha", 10), col("Tu revisión", 12)],
        filas, f.pagina.max(1), f.limite, total))
}

fn entidades(s: &Servicio, f: &FiltroEntidades) -> Resultado<Pestana> {
    let (total, filas) = s.entidades(f)?;
    let filas = filas.into_iter().map(|e| {
        let e = Value::Object(e);
        Renglon {
            detalle: format!("# {}\nRUC {} · {}\n\nÓrdenes: {} por S/ {}\nProcesos: {} por S/ {}\n(no sumes los dos montos: las órdenes de un concurso repiten el suyo)\n\nAlertas: {} de {} reglas\nPor cada mil compras: {}\n\nUna entidad grande, o que registra mejor sus compras, tiene más alertas.",
                txt(&e["entidad"]).t, txt(&e["ruc"]).t, txt(&e["departamento"]).t, num(&e["ordenes"]).t, plata(&e["monto_ordenes"]).t,
                num(&e["procesos"]).t, plata(&e["monto_procesos"]).t, num(&e["alertas"]).t, num(&e["reglas_distintas"]).t, dec(&e["alertas_por_mil_compras"]).t),
            destino: e["ruc"].as_str().map(|r| Destino::Entidad(r.to_owned())),
            celdas: vec![txt(&e["entidad"]), txt(&e["departamento"]), num(&e["alertas"]), dec(&e["alertas_por_mil_compras"]), num(&e["ordenes"]), plata(&e["monto_ordenes"])],
            revisable: None,
        }
    }).collect();
    Ok(paginada("Entidades", vec![col("Entidad", 0), col("Departamento", 14), der("Alertas", 8), der("x mil", 7), der("Órdenes", 9), der("S/ órdenes", 11)],
        filas, f.pagina.max(1), f.limite, total))
}

fn proveedores(filas: Vec<corrup_aplicacion::Fila>) -> Vec<Renglon> {
    filas.into_iter().map(|p| {
        let p = Value::Object(p);
        Renglon {
            detalle: format!("# {}\nRUC {}\n\n{} alertas en {} entidades\nReglas: {}\n\nVarias señales independientes pesan más que una repetida, pero ninguna prueba una falta.",
                txt(&p["proveedor"]).t, txt(&p["ruc"]).t, num(&p["alertas"]).t, num(&p["entidades"]).t, txt(&p["reglas"]).t),
            destino: p["ruc"].as_str().and_then(a_proveedor),
            celdas: vec![txt(&p["proveedor"]), num(&p["reglas_distintas"]), num(&p["alertas"]), num(&p["entidades"]), plata(&p["monto_mayor_alerta"])],
            revisable: None,
        }
    }).collect()
}
fn columnas_proveedores() -> Vec<Columna> {
    vec![col("Proveedor", 0), der("Reglas", 7), der("Alertas", 8), der("Entidades", 10), der("Mayor S/", 9)]
}

fn ruc_de(id: &Value) -> String { id.as_str().unwrap_or_default().trim_start_matches("PE-RUC-").to_owned() }

pub fn armar(s: &Servicio, d: &Destino) -> Resultado<Vista> {
    Ok(match d {
        Destino::Inicio => inicio(s)?,
        Destino::Casos(f) => {
            let mut que: Vec<String> = [&f.regla, &f.departamento, &f.entidad].into_iter().filter(|x| !x.is_empty()).cloned().collect();
            if que.is_empty() { que.push("todos".into()); }
            vista(format!("Casos: {}", que.join(" · ")), vec![format!("{AVISO} Primero, los que reúnen más señales.")], vec![casos(s, f, "Casos")?])
        }
        Destino::Regiones => regiones(s)?,
        Destino::Entidades(f) => {
            let donde = if f.departamento.is_empty() { "Entidades".to_owned() } else { f.departamento.clone() };
            let mut p = vec![entidades(s, f)?];
            if !f.departamento.is_empty() {
                p.push(casos(s, &Filtro { departamento: f.departamento.clone(), limite: 200, pagina: 1, ..Filtro::default() }, "Casos de mayor peso")?);
            }
            vista(donde, vec!["«x mil» son alertas por cada mil compras: compara mejor que el total, pero tampoco mide culpas.".into()], p)
        }
        Destino::Entidad(ruc) => entidad(s, ruc)?,
        Destino::Proveedores(p) => {
            let (total, f) = s.proveedores("", 500, *p)?;
            vista("Proveedores con alertas", vec!["Primero, los que activan más reglas distintas. Estar aquí no es una falta.".into()],
                vec![paginada("Proveedores", columnas_proveedores(), proveedores(f), *p, 500, total)])
        }
        Destino::Proveedor(ruc) => proveedor(s, ruc)?,
        Destino::Reglas => reglas(s)?,
        Destino::Revisiones => revisiones(s)?,
        Destino::Datos => datos(s)?,
        Destino::Caso(c) => caso(s, c)?,
        Destino::Expediente(o) => expediente(s, o)?,
        Destino::Buscar(t) => buscar(s, t)?,
        Destino::Documento(url) => documento(s, url)?,
        Destino::Analizar => {
            let (filas, falla) = s.analizar(&|_| {})?;
            if let Some(f) = falla { return Err(f); }
            vista("Análisis terminado", vec!["Las alertas ya son de las reglas de esta versión.".into()], vec![tabla("Reglas", vec![col("Regla", 0), col("Alertas", 50)],
                filas.into_iter().map(|f| Renglon { celdas: vec![txt(&f["regla"]), txt(&f["alertas"])], ..Renglon::default() }).collect())])
        }
    })
}

fn inicio(s: &Servicio) -> Resultado<Vista> {
    let pendientes = s.por_reevaluar()?.len();
    let (total, _) = s.alertas(&Filtro { limite: 1, ..Filtro::default() })?;
    let mut resumen = vec![format!("{} casos por revisar. {AVISO}", miles(total as f64))];
    if pendientes > 0 {
        resumen.push(format!("⚠ Faltan evaluar {pendientes} reglas, o sus alertas son de una versión anterior. Abre «Datos y actualización»."));
    }
    let op = |t: &str, que: &str, mas: &str, d: Destino| Renglon {
        celdas: vec![Celda { t: t.into(), n: None }, Celda { t: que.into(), n: None }], destino: Some(d), detalle: format!("# {t}\n{que}\n\n{mas}"), revisable: None };
    Ok(vista("Inicio", resumen, vec![Pestana { nombre: "¿Qué quieres averiguar?".into(), contenido: Contenido::Tabla {
        columnas: vec![col("Pregunta", 36), col("Qué verás", 0)],
        filas: vec![
            op("¿Qué caso miro primero?", "Todos los casos, del que reúne más señales al que menos",
                "Cada regla tiene un peso. Un caso sube cuando coinciden varias reglas distintas.\n\nAbre uno con Enter: verás los datos, las explicaciones que lo harían normal y cómo comprobarlo. Con «m» anotas lo que concluiste.", Destino::casos(Filtro::default())),
            op("¿Qué pasa en una entidad?", "Ministerios, municipios, hospitales: qué compran, a quién y con qué alertas",
                "Escribe «/» para filtrar por nombre. En el perfil verás sus proveedores y cómo se reparte el gasto frente al promedio del país.", Destino::entidades(FiltroEntidades::default())),
            op("¿Quién es este proveedor?", "Empresas y personas con negocio que aparecen en alertas",
                "Primero las que activan más reglas distintas. El perfil muestra a quién le venden, sus sanciones, sus socios y las empresas con las que comparten personas.\n\nSi buscas una que no está en la lista, usa «b» con su nombre o su RUC.", Destino::Proveedores(1)),
            op("¿Cómo está cada región?", "Compras y alertas por departamento, y de ahí a sus entidades",
                "Sirve para orientarse, no para decir dónde hay más corrupción.", Destino::Regiones),
            op("¿Qué busca cada regla?", "Las preguntas que hace el programa, su norma y sus límites",
                "Enter sobre una regla abre sus casos.", Destino::Reglas),
            op("¿Qué llevo revisado?", "Tus anotaciones sobre los casos", "Se guardan solo en este equipo.", Destino::Revisiones),
            op("Datos y actualización", "Qué hay cargado, de qué fecha, y volver a analizar", "Lo que no está cargado no se puede concluir.", Destino::Datos),
        ], paginas: None } }]))
}

fn regiones(s: &Servicio) -> Resultado<Vista> {
    let v = s.regiones()?;
    let max = lista(&v["regiones"]).iter().filter_map(|r| r["alertas_por_mil_compras"].as_f64()).fold(0.0, f64::max);
    let filas = lista(&v["regiones"]).iter().map(|r| {
        let d = r["departamento"].as_str().unwrap_or_default().to_owned();
        let tasa = r["alertas_por_mil_compras"].as_f64().unwrap_or(0.0);
        Renglon {
            detalle: format!("# {d}\n{} entidades; {} con alguna alerta\n\nÓrdenes: {} por S/ {}\nProcesos: {} por S/ {}\n\nAlertas: {}\nPor cada mil compras: {}\n\n{}", num(&r["entidades"]).t, num(&r["entidades_con_alertas"]).t,
                num(&r["ordenes"]).t, plata(&r["monto_ordenes"]).t, num(&r["procesos"]).t, plata(&r["monto_procesos"]).t, num(&r["alertas"]).t, dec(&r["alertas_por_mil_compras"]).t,
                txt(&v["lectura"]).t),
            celdas: vec![txt(&r["departamento"]), num(&r["entidades"]), num(&r["ordenes"]), plata(&r["monto_ordenes"]), num(&r["alertas"]), dec(&r["alertas_por_mil_compras"]),
                Celda { t: if max > 0.0 { barra(tasa / max, 12) } else { String::new() }, n: Some(tasa) }],
            destino: Some(Destino::entidades(FiltroEntidades { departamento: d, ..FiltroEntidades::default() })),
            revisable: None,
        }
    }).collect();
    Ok(vista("Por región", vec![txt(&v["lectura"]).t], vec![tabla("Departamentos",
        vec![col("Departamento", 0), der("Entidades", 10), der("Órdenes", 10), der("S/ órdenes", 11), der("Alertas", 8), der("x mil", 7), col("", 12)], filas)]))
}

fn entidad(s: &Servicio, ruc: &str) -> Resultado<Vista> {
    let v = s.entidad(ruc)?;
    let r = &v["resumen"];
    let f = Filtro { entidad: ruc.to_owned(), limite: 200, pagina: 1, ..Filtro::default() };
    let max = lista(&v["meses"]).iter().filter_map(|m| m["monto"].as_f64()).fold(0.0, f64::max);
    Ok(vista(txt(&r["entidad"]).t, vec![
        format!("RUC {ruc} · {} · {} alertas", txt(&r["departamento"]).t, num(&r["alertas"]).t),
        format!("{} órdenes por S/ {} a {} proveedores · {} procesos por S/ {}", num(&r["ordenes"]).t, plata(&r["monto_ordenes"]).t, num(&r["proveedores"]).t,
            num(&r["procesos"]).t, plata(&r["monto_procesos"]).t)], vec![
        casos(s, &f, "Casos")?,
        tabla("Por regla", vec![col("Regla", 0), der("Alertas", 8), der("Mayor S/", 10), col("Última", 10)], lista(&v["alertas_por_regla"]).iter().map(|a| Renglon {
            celdas: vec![txt(&a["regla"]), num(&a["alertas"]), plata(&a["monto_mayor"]), txt(&a["ultima"])],
            destino: Some(Destino::casos(Filtro { regla: txt(&a["regla"]).t, entidad: ruc.to_owned(), ..Filtro::default() })),
            detalle: "Enter abre los casos de esta regla en esta entidad.".into(), revisable: None }).collect()),
        tabla("A quién compra", vec![col("Proveedor", 0), der("Órdenes", 8), der("S/", 10), der("%", 6), col("", 10)], lista(&v["proveedores"]).iter().map(|p| Renglon {
            detalle: format!("# {}\nRUC {}\n\n{} órdenes por S/ {}: el {} % de lo que compra la entidad por órdenes.\nDel {} al {}.", txt(&p["proveedor"]).t, txt(&p["ruc"]).t, num(&p["ordenes"]).t,
                plata(&p["monto"]).t, dec(&p["porcentaje"]).t, txt(&p["primera"]).t, txt(&p["ultima"]).t),
            celdas: vec![txt(&p["proveedor"]), num(&p["ordenes"]), plata(&p["monto"]), dec(&p["porcentaje"]), Celda { t: barra(p["porcentaje"].as_f64().unwrap_or(0.0) / 100.0, 10), n: p["porcentaje"].as_f64() }],
            destino: p["ruc"].as_str().and_then(a_proveedor), revisable: None }).collect()),
        tabla("Cómo compra", vec![col("Modalidad", 0), der("Órdenes", 8), der("S/", 10), der("%", 6), der("% país", 7)], lista(&v["como_compra"]).iter().map(|t| Renglon {
            celdas: vec![txt(&t["tipo"]), num(&t["ordenes"]), plata(&t["monto"]), dec(&t["porcentaje"]), dec(&t["porcentaje_pais"])],
            detalle: format!("{}\n\nEs el {} % del monto de esta entidad y el {} % del de todo el país.\n\nUna diferencia puede venir de su tamaño o de lo que compra.", txt(&t["tipo"]).t, dec(&t["porcentaje"]).t, dec(&t["porcentaje_pais"]).t),
            ..Renglon::default() }).collect()),
        tabla("Mes a mes", vec![col("Mes", 8), der("Órdenes", 8), der("S/", 10), col("", 0)], lista(&v["meses"]).iter().map(|m| Renglon {
            celdas: vec![txt(&m["mes"]), num(&m["ordenes"]), plata(&m["monto"]), Celda { t: if max > 0.0 { barra(m["monto"].as_f64().unwrap_or(0.0) / max, 30) } else { String::new() }, n: m["monto"].as_f64() }],
            ..Renglon::default() }).collect()),
    ]))
}

fn proveedor(s: &Servicio, ruc: &str) -> Resultado<Vista> {
    let v = s.proveedor(ruc)?;
    let r = &v["resumen"];
    let nombre = r["proveedor"].as_str().map(str::to_owned).or_else(|| s.proveedores(ruc, 1, 1).ok().and_then(|(_, f)| f.first().and_then(|f| f["proveedor"].as_str().map(str::to_owned))))
        .unwrap_or_else(|| format!("RUC {ruc}"));
    let sanciones = lista(&v["sanciones_vigentes"]).len();
    let no_disponible = |k: &str| v[k].as_str().map(|t| texto(if k == "personas" { "Personas" } else { "Vinculadas" }, t.to_owned()));
    Ok(vista(nombre, vec![
        format!("RUC {ruc} · {} concursos ganados por S/ {} en {} entidades · {} sanciones en la lista", num(&r["procesos_ganados"]).t, plata(&r["monto_pen"]).t, num(&r["entidades"]).t, sanciones),
        "Los socios son los que el registro publica hoy, no los de entonces. Compartir apellido no prueba parentesco.".into()], vec![
        tabla("Alertas", vec![col("Regla", 24), col("Entidad", 0), col("Fecha", 10)], lista(&v["alertas"]).iter().map(|a| Renglon {
            celdas: vec![txt(&a["regla"]), txt(&a["entidad"]), txt(&a["fecha"])], detalle: format!("# {}\n{}", txt(&a["entidad"]).t, txt(&a["detalle"]).t),
            destino: a["ocid"].as_str().map(|o| Destino::Expediente(o.to_owned())).or_else(|| a["id"].as_str().map(|i| Destino::Caso(i.to_owned()))), revisable: None }).collect()),
        tabla("Órdenes", vec![col("Entidad", 0), col("Modalidad", 30), der("Órdenes", 8), der("S/", 10)], lista(&v["ordenes"]).iter().map(|o| Renglon {
            celdas: vec![txt(&o["entidad"]), txt(&o["tipo"]), num(&o["ordenes"]), plata(&o["monto"])], destino: Some(Destino::entidades(FiltroEntidades { texto: txt(&o["entidad"]).t, ..FiltroEntidades::default() })),
            detalle: format!("# {}\n{}", txt(&o["entidad"]).t, txt(&o["tipo"]).t), revisable: None }).collect()),
        tabla("Concursos", vec![col("Entidad", 0), der("Ganados", 8), der("S/", 10)], lista(&v["entidades"]).iter().map(|e| Renglon {
            celdas: vec![txt(&e["entidad"]), num(&e["procesos"]), plata(&e["monto_pen"])], destino: Some(Destino::entidades(FiltroEntidades { texto: txt(&e["entidad"]).t, ..FiltroEntidades::default() })), ..Renglon::default() }).collect()),
        no_disponible("empresas_vinculadas").unwrap_or_else(|| tabla("Vinculadas", vec![col("Empresa", 0), col("Personas en común", 34), der("Coinciden", 10)], lista(&v["empresas_vinculadas"]).iter().map(|e| Renglon {
            celdas: vec![Celda { t: e["postor_como"].as_str().map_or_else(|| format!("RUC {}", txt(&e["ruc"]).t), limpio), n: None }, txt(&e["personas_en_comun"]), num(&e["procesos_en_que_coinciden"])],
            detalle: format!("RUC {}\n\nEn común: {}\n\nAparecen juntas en {} procesos. Eso no prueba que compitieran: el OECE lista a los inscritos.", txt(&e["ruc"]).t, txt(&e["personas_en_comun"]).t, num(&e["procesos_en_que_coinciden"]).t),
            destino: e["ruc"].as_str().and_then(a_proveedor), revisable: None }).collect())),
        no_disponible("personas").unwrap_or_else(|| tabla("Personas", vec![col("Nombre", 0), col("Rol", 24), col("Desde", 10)], lista(&v["personas"]).iter().map(|p| Renglon {
            celdas: vec![txt(&p["nombre"]), txt(&p["rol"]), txt(&p["desde"])], ..Renglon::default() }).collect())),
        tabla("Sanciones", vec![col("Desde", 10), col("Hasta", 10), col("Resolución", 24), col("Motivo", 0)], lista(&v["sanciones_vigentes"]).iter().map(|x| Renglon {
            celdas: vec![txt(&x["inicio"]), txt(&x["fin"]), txt(&x["resolucion"]), txt(&x["motivo"])], detalle: txt(&x["motivo"]).t, ..Renglon::default() }).collect()),
    ]))
}

fn reglas(s: &Servicio) -> Resultado<Vista> {
    let e = s.estado()?;
    let filas = s.reglas()?.iter().map(|r| {
        let n = lista(&e["alertas"]).iter().find(|a| a["regla"] == r.id.as_str()).map_or(json!(0), |a| a["alertas"].clone());
        let mut d = fichas(std::slice::from_ref(r), &[json!(r.id)]).trim_start().replacen("## ", "# ", 1);
        for (t, l) in [("Cómo verificarlo", &r.como_verificar), ("Límites", &r.limites)] {
            let _ = writeln!(d, "\n{t}:");
            for x in l { let _ = writeln!(d, "- {x}"); }
        }
        let _ = write!(d, "\nNorma: {}", r.norma);
        Renglon { celdas: vec![txt(&json!(r.id)), txt(&json!(r.pregunta)), num(&json!(r.peso)), num(&n)], detalle: d,
            destino: Some(Destino::casos(Filtro { regla: r.id.clone(), ..Filtro::default() })), revisable: None }
    }).collect();
    Ok(vista("Reglas", vec!["Todas son experimentales hasta que una persona repita su medida. Enter abre los casos de una regla.".into()],
        vec![tabla("Reglas", vec![col("Regla", 38), col("Pregunta", 0), der("Peso", 5), der("Alertas", 8)], filas)]))
}

fn revisiones(s: &Servicio) -> Resultado<Vista> {
    let r: BTreeMap<String, Revision> = s.revisiones()?;
    let de = |v: &str| r.values().filter(|x| x.veredicto == v).count();
    let mut l: Vec<&Revision> = r.values().collect();
    l.sort_by(|a, b| b.cuando.cmp(&a.cuando));
    Ok(vista("Mis revisiones", vec![format!("{} en pie · {} explicadas · {} dudosas", de("en_pie"), de("explicada"), de("dudosa")),
        "No mide la precisión de una regla: tú elegiste qué casos mirar, no fue al azar.".into()],
        vec![tabla("Revisiones", vec![col("Cuándo", 10), col("Veredicto", 12), col("Entidad", 0), col("Reglas", 26), col("Nota", 30)], l.into_iter().map(|x| Renglon {
            celdas: vec![Celda { t: x.cuando.get(..10).unwrap_or_default().into(), n: None }, marca(Some(x)), txt(&json!(x.entidad)), txt(&json!(x.reglas)), txt(&json!(x.nota))],
            destino: Some(if x.clave.starts_with("ocds-") { Destino::Expediente(x.clave.clone()) } else { Destino::Caso(x.clave.clone()) }),
            detalle: format!("# {}\n{}\n\n{}", limpio(&x.entidad), limpio(&x.reglas), limpio(&x.nota)), revisable: Some(x.clone()) }).collect())]))
}

fn datos(s: &Servicio) -> Resultado<Vista> {
    let e = s.estado()?;
    let d = &e["datos"];
    let mut por = lista(&e["reglas_por_reevaluar"]).iter().map(|r| Renglon {
        celdas: vec![txt(&r["regla"]), txt(&r["version_guardada"]), txt(&r["version_actual"]), txt(&r["motivo"])], destino: Some(Destino::Analizar),
        detalle: "Enter vuelve a analizar con todas las reglas. Reemplaza las alertas guardadas; no toca los datos ni tus revisiones.".into(), revisable: None }).collect::<Vec<_>>();
    if por.is_empty() {
        por.push(Renglon { celdas: vec![Celda { t: "Todo al día".into(), n: None }], destino: Some(Destino::Analizar), detalle: "Enter vuelve a analizar de todos modos.".into(), revisable: None });
    }
    Ok(vista("Datos y actualización", vec![
        format!("Procesos: {} ({} a {}) · órdenes: {} · socios: {} · sanciones: {}", num(&d["procesos"]).t, txt(&d["desde"]).t, txt(&d["hasta"]).t, num(&d["ordenes"]).t, num(&d["socios"]).t, num(&d["sanciones"]).t),
        "Para bajar meses nuevos, fuera de la consola:  corrup sync --desde AAAA-MM".into()], vec![
        tabla("Reglas por reevaluar", vec![col("Regla", 38), der("Guardada", 9), der("Actual", 7), col("Por qué", 0)], por),
        tabla("Fuentes", vec![col("Fuente", 24), der("Filas", 11), col("Obtenida", 19), col("Dirección", 0)], lista(&e["fuentes"]).iter().map(|f| Renglon {
            celdas: vec![txt(&f["nombre"]), num(&f["filas"]), txt(&f["obtenido"]), txt(&f["url"])],
            detalle: format!("# {}\n{}\n\nSHA-256\n{}", txt(&f["nombre"]).t, txt(&f["url"]).t, txt(&f["sha256"]).t), ..Renglon::default() }).collect()),
        tabla("Avisos", vec![col("Fuente", 24), col("Cuándo", 19), col("Aviso", 0)], lista(&e["avisos_de_fuentes"]).iter().map(|f| Renglon {
            celdas: vec![txt(&f["nombre"]), txt(&f["cuando"]), txt(&f["aviso"])], detalle: txt(&f["aviso"]).t, ..Renglon::default() }).collect()),
    ]))
}

fn caso(s: &Servicio, clave: &str) -> Resultado<Vista> {
    let v = s.caso(clave)?;
    let (a, f) = (&v["alerta"], &v["ficha"]);
    let mut t = format!("# {}\n{} · versión {}\n\n{}\n\nLo que dicen los datos:\n- {}\n", txt(&f["titulo"]).t, txt(&f["madurez"]).t, txt(&a["version"]).t, txt(&f["pregunta"]).t, txt(&a["detalle"]).t);
    for (titulo, k) in [("Puede ser normal si", "explicaciones_inocentes"), ("Cómo verificarlo", "como_verificar"), ("Límites de la señal", "limites")] {
        let _ = writeln!(t, "\n{titulo}:");
        for x in lista(&f[k]) { let _ = writeln!(t, "- {}", txt(x).t); }
    }
    let _ = write!(t, "\nNorma: {}\n\nIdentificador: {}", txt(&f["norma"]).t, txt(&a["id"]).t);
    let ordenes = lista(&v["ordenes"]).iter().map(|o| Renglon {
        celdas: vec![Celda { t: if o["citada"] == true { "●" } else { "" }.into(), n: Some(f64::from(u8::from(o["citada"] == true))) }, txt(&o["emision"]), txt(&o["numero"]), plata(&o["monto"]), txt(&o["descripcion"])],
        detalle: format!("# {}\n{} · S/ {}\n{}\n\n{}\n\n{}", txt(&o["numero"]).t, txt(&o["emision"]).t, o["monto"].as_f64().map_or("—".into(), |x| format!("{x:.2}")), txt(&o["proveedor"]).t, txt(&o["descripcion"]).t, txt(&o["tipo"]).t),
        destino: o["proveedor_ruc"].as_str().and_then(a_proveedor), revisable: None }).collect::<Vec<_>>();
    let total = v["total_ordenes"].as_i64().unwrap_or(0);
    let mut partes = vec![format!("{} · {}", txt(&a["sujeto"]).t, txt(&a["fecha"]).t)];
    if total > ordenes.len() as i64 { partes.push(format!("Se muestran {} de {total} órdenes: las citadas y las más cercanas en fecha.", ordenes.len())); }
    if let Some(r) = s.revisiones()?.get(clave) { partes.push(format!("Tu revisión: {} {}", marca(Some(r)).t, limpio(&r.nota))); }
    let mut x = vista(txt(&a["entidad"]).t, partes, vec![texto("La pregunta", t),
        tabla("Órdenes", vec![col("", 1), col("Fecha", 10), col("Número", 18), der("S/", 9), col("Descripción", 0)], ordenes)]);
    if !a["ocid"].is_null() { x.pestanas.pop(); }
    x.revisable = Some(Revision { clave: clave.to_owned(), veredicto: String::new(), nota: String::new(), reglas: txt(&a["regla"]).t, entidad: txt(&a["entidad"]).t, cuando: String::new() });
    Ok(x)
}

fn expediente(s: &Servicio, ocid: &str) -> Resultado<Vista> {
    let v = s.expediente(ocid)?;
    let p = &v["proceso"];
    let clave = txt(&p["ocid"]).t;
    let mut resumen = vec![format!("{} · {} · S/ {}", txt(&p["titulo"]).t, txt(&p["metodo"]).t, plata(&p["monto_pen"]).t), txt(&p["descripcion"]).t];
    if let Some(r) = s.revisiones()?.get(&clave) { resumen.push(format!("Tu revisión: {} {}", marca(Some(r)).t, limpio(&r.nota))); }
    let informe: String = informe_md(&v).lines().map(|l| limpio_linea(l) + "\n").collect();
    let mut x = vista(txt(&p["entidad"]).t, resumen, vec![
        texto("Informe", informe),
        tabla("Ganadores", vec![col("Proveedor", 0), der("Monto", 10), col("Moneda", 7), col("Fecha", 10)], lista(&v["adjudicaciones"]).iter().map(|a| Renglon {
            celdas: vec![txt(&a["proveedor"]), plata(&a["monto"]), txt(&a["moneda"]), txt(&a["fecha"])], destino: a_proveedor(&ruc_de(&a["proveedor_id"])), ..Renglon::default() }).collect()),
        tabla("Inscritos", vec![col("Empresa (inscrita, no prueba que ofertara)", 0), col("Id", 22)], lista(&v["postores"]).iter().map(|a| Renglon {
            celdas: vec![txt(&a["proveedor"]), txt(&a["proveedor_id"])], destino: a_proveedor(&ruc_de(&a["proveedor_id"])),
            detalle: "El OECE lista a quienes se inscribieron. No equivale a quienes presentaron oferta.".into(), revisable: None }).collect()),
        tabla("Contratos", vec![col("Contrato", 0), der("Monto", 10), der("Final", 10), col("Firmado", 10)], lista(&v["contratos"]).iter().map(|c| Renglon {
            celdas: vec![txt(&c["titulo"]), plata(&c["monto"]), plata(&c["monto_final"]), txt(&c["firmado"])], detalle: txt(&c["titulo"]).t, ..Renglon::default() }).collect()),
        tabla("Ítems", vec![col("Descripción", 0), der("Cantidad", 10), der("Monto", 10)], lista(&v["items"]).iter().map(|i| Renglon {
            celdas: vec![txt(&i["descripcion"]), num(&i["cantidad"]), plata(&i["monto"])], detalle: txt(&i["descripcion"]).t, ..Renglon::default() }).collect()),
        tabla("Documentos", vec![col("Documento", 0), col("Formato", 8), col("Publicado", 10)], lista(&v["documentos"]).iter().map(|d| Renglon {
            celdas: vec![txt(&d["titulo"]), txt(&d["formato"]), txt(&d["publicado"])], destino: d["url"].as_str().map(|u| Destino::Documento(u.to_owned())),
            detalle: format!("# {}\n{}\n\nEnter lo descarga y extrae su texto. Solo usa la red la primera vez.\n\n{}", txt(&d["titulo"]).t, txt(&d["tipo"]).t, txt(&d["url"]).t), revisable: None }).collect()),
    ]);
    let reglas = lista(&v["alertas"]).iter().map(|a| txt(&a["regla"]).t).collect::<Vec<_>>().join(", ");
    x.revisable = Some(Revision { clave, veredicto: String::new(), nota: String::new(), reglas, entidad: txt(&p["entidad"]).t, cuando: String::new() });
    Ok(x)
}

/// Como `limpio`, pero conserva la sangría y quita las marcas de Markdown que en la consola estorban.
fn limpio_linea(l: &str) -> String {
    let sangria = l.len() - l.trim_start_matches(' ').len();
    " ".repeat(sangria) + limpio(&l.replace("**", "").replace('`', "")).trim_start_matches("> ")
}

fn buscar(s: &Servicio, t: &str) -> Resultado<Vista> {
    let procesos = s.buscar(t, 200, 1)?;
    let (total, f) = s.proveedores(t, 200, 1)?;
    let mut prov = proveedores(f);
    // Un RUC válido siempre se puede abrir, aunque no tenga alertas.
    if let (true, Some(d)) = (prov.is_empty(), a_proveedor(t.trim())) {
        prov.push(Renglon { celdas: vec![Celda { t: format!("RUC {} (sin alertas)", t.trim()), n: None }], destino: Some(d), ..Renglon::default() });
    }
    let n = prov.len() as i64;
    Ok(vista(format!("Buscar: {t}"), vec!["Procesos: por entidad, objeto, código o ganador. Proveedores: los que tienen alertas, o cualquier RUC.".into()], vec![
        entidades(s, &FiltroEntidades { texto: t.to_owned(), limite: 1_000, pagina: 1, ..FiltroEntidades::default() })?,
        tabla("Procesos", vec![col("Entidad", 30), col("Objeto", 0), der("S/", 9), col("Publicado", 10)], procesos.into_iter().map(|p| {
            let p = Value::Object(p);
            Renglon { celdas: vec![txt(&p["entidad"]), txt(&p["objeto"]), plata(&p["monto_pen"]), txt(&p["publicado"])], destino: p["ocid"].as_str().map(|o| Destino::Expediente(o.to_owned())),
                detalle: format!("# {}\n{}\n\n{}\n\nGanadores: {}", txt(&p["titulo"]).t, txt(&p["entidad"]).t, txt(&p["objeto"]).t, txt(&p["ganadores"]).t), revisable: None }
        }).collect()),
        paginada("Proveedores", columnas_proveedores(), prov, 1, 200, total.max(n)),
    ]))
}

fn documento(s: &Servicio, url: &str) -> Resultado<Vista> {
    let v = extracto(&s.documento(url, None, false)?, None, None, 400_000);
    let mut t = String::new();
    for p in lista(&v["paginas"]) {
        let _ = writeln!(t, "## Página {}{}{}", p["pagina"], p["archivo"].as_str().map_or(String::new(), |a| format!(" · {}", limpio(a))), if p["ocr"] == true { " · leída de una imagen" } else { "" });
        for l in p["texto"].as_str().unwrap_or_default().lines() { let _ = writeln!(t, "{}", limpio(l)); }
        t.push('\n');
    }
    Ok(vista("Documento", vec![format!("Estado: {} · {} páginas, {} sin texto", txt(&v["estado"]).t, v["total_paginas"], v["total_paginas_sin_texto"]), txt(&v["nota"]).t,
        format!("Copia local: {}", txt(&v["copia_local"]).t)], vec![texto("Texto", t)]))
}
