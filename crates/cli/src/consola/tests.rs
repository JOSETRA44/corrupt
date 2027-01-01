use super::*;
use corrup_infra::{AlmacenDuck, Rutas};
use ratatui::{backend::TestBackend, Terminal};

/// Maneja la consola como una persona: teclas que entran y texto que se ve.
struct Persona { app: App, term: Terminal<TestBackend> }

impl Persona {
    fn esperar(&mut self) {
        let t = Instant::now();
        while self.app.esperando.is_some() {
            assert!(t.elapsed().as_secs() < 30, "la consulta no terminó");
            self.app.recoger();
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    fn pulsar(&mut self, c: KeyCode) -> bool {
        let sigue = self.app.tecla(c.into());
        self.esperar();
        sigue
    }
    fn escribir(&mut self, t: &str) { t.chars().for_each(|c| { self.pulsar(KeyCode::Char(c)); }); }
    fn ve(&mut self) -> String {
        self.term.draw(|f| dibujo::pantalla(f, &self.app)).unwrap();
        let b = self.term.backend().buffer();
        (0..b.area.height).map(|y| (0..b.area.width).map(|x| b[(x, y)].symbol()).collect::<String>() + "\n").collect()
    }
    #[track_caller]
    fn debe_ver(&mut self, t: &str) { let v = self.ve(); assert!(v.contains(t), "no se ve «{t}» en:\n{v}"); }
}

fn con_persona(nombre: &str, ancho: u16, f: impl FnOnce(&mut Persona)) {
    let dir = std::env::temp_dir().join(format!("corrup-consola-{nombre}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let rutas = Rutas { base: dir.clone() };
    let orden = |n: u32, desc: &str| format!("INSERT INTO orden VALUES ('2026-03','20000000001','MUNICIPALIDAD DE EJEMPLÁN','PUNO','O/S-{n}','{desc}','BIENES','Emitida',
        'Contrataciones hasta 8 UIT (x)',20000,'Nuevos Soles','20000000010','EMPRESA FICTICIA','2026-03-0{n}');");
    let d = [
        "INSERT INTO proceso VALUES ('2026-01','ocds-dgv273-seacev3-1','LP-1-2026','PUENTE CARROZABLE','Licitación Pública','works','PE-CONSUCODE-1','ENTIDAD FICTICIA DEL CUSCO','20000000028','CUSCO',5000000,'2026-01-01',1,3);".to_owned(),
        "INSERT INTO alerta VALUES ('a1','postor-unico',99,3,'ocds-dgv273-seacev3-1','PE-CONSUCODE-1','ENTIDAD FICTICIA DEL CUSCO','PE-RUC-20000000010','EMPRESA FICTICIA',1,2,'Una sola oferta',5000000,'2026-01-01',now()::TIMESTAMP);".to_owned(),
        orden(1, "ADQUISICION DE TONER"), orden(2, "ADQUISICION DE TONER\u{1b}[31m ROJO"), orden(3, "ADQUISICION DE PAPEL"),
        "INSERT INTO alerta VALUES ('b2','fraccionamiento',2,4,NULL,'PE-RUC-20000000001','MUNICIPALIDAD DE EJEMPLÁN','PE-RUC-20000000010','EMPRESA FICTICIA',60000,44000,'2 órdenes. Órdenes: O/S-1, O/S-2.',60000,'2026-03-02',now()::TIMESTAMP);".to_owned(),
    ].concat();
    AlmacenDuck::abrir(&rutas).unwrap().ejecutar(&d).unwrap();
    let app = App::new(Servicio { rutas, reglas_propias: None }, true);
    let mut p = Persona { app, term: Terminal::new(TestBackend::new(ancho, 40)).unwrap() };
    p.esperar();
    f(&mut p);
    drop(p);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn se_navega_de_la_region_a_las_ordenes_y_se_vuelve() {
    con_persona("navegar", 140, |p| {
        p.debe_ver("2 casos por revisar");
        p.debe_ver("versión anterior");
        (0..3).for_each(|_| { p.pulsar(KeyCode::Down); });
        p.pulsar(KeyCode::Enter);
        p.debe_ver("No es una clasificación de corrupción");
        p.escribir("/puno");
        p.pulsar(KeyCode::Enter);
        p.pulsar(KeyCode::Enter);
        p.debe_ver("MUNICIPALIDAD DE EJEMPLÁN");
        p.pulsar(KeyCode::Enter);
        p.debe_ver("A quién compra (1)");
        p.pulsar(KeyCode::Enter);
        p.debe_ver("Puede ser normal si:");
        p.debe_ver("experimental");
        p.pulsar(KeyCode::Tab);
        p.debe_ver("O/S-1");
        let v = p.ve();
        assert_eq!(v.lines().filter(|l| l.starts_with('●')).count(), 2, "marca las dos órdenes citadas:\n{v}");
        for titulo in ["A quién compra", "Entidades", "Departamentos", "¿Qué quieres averiguar?"] {
            p.pulsar(KeyCode::Esc);
            if titulo == "Departamentos" { p.pulsar(KeyCode::Esc); } // primero se quita el filtro
            if titulo == "¿Qué quieres averiguar?" { assert_eq!(p.app.pila.len(), 1); }
            p.debe_ver(titulo);
        }
        assert!(!p.pulsar(KeyCode::Char('q')));
    });
}

#[test]
fn toda_alerta_se_ve_con_sus_explicaciones() {
    con_persona("inocentes", 140, |p| {
        p.pulsar(KeyCode::Enter);
        for _ in 0..2 {
            p.debe_ver("Puede ser normal si:");
            p.debe_ver("experimental");
            p.pulsar(KeyCode::Down);
        }
    });
}

#[test]
fn una_revision_se_guarda_y_se_ve_en_la_lista() {
    con_persona("revisar", 140, |p| {
        p.pulsar(KeyCode::Enter);
        p.pulsar(KeyCode::Char('m'));
        p.debe_ver("¿Qué concluiste?");
        p.escribir("2compra por convenio, q no es salir");
        p.pulsar(KeyCode::Enter);
        p.debe_ver("○ explicada");
        let r = p.app.s.revisiones().unwrap();
        assert_eq!(r.values().next().unwrap().nota, "compra por convenio, q no es salir");
        p.pulsar(KeyCode::Char('m'));
        p.pulsar(KeyCode::Char('1'));
        p.pulsar(KeyCode::Esc);
        assert_eq!(p.app.s.revisiones().unwrap(), r, "Esc no anota");
        assert!(p.app.s.revisar_caso("no-existe", "dudosa".into(), String::new()).is_err());
        assert_eq!(p.app.s.revisar_caso("b2", "dudosa".into(), String::new()).unwrap().reglas, "fraccionamiento");
    });
}

#[test]
fn todas_las_pantallas_caben_en_una_terminal_chica() {
    con_persona("chica", 60, |p| {
        let todas = [Destino::Inicio, Destino::Regiones, Destino::Reglas, Destino::Revisiones, Destino::Datos, Destino::Proveedores(1), Destino::Caso("b2".into()),
            Destino::casos(Default::default()), Destino::entidades(Default::default()), Destino::Entidad("20000000001".into()), Destino::Proveedor("20000000010".into()),
            Destino::Expediente("ocds-dgv273-seacev3-1".into()), Destino::Buscar("puente".into())];
        for (w, h) in [(60, 20), (20, 5), (200, 50)] {
            p.term.backend_mut().resize(w, h);
            for d in &todas {
                p.app.abrir(d.clone());
                p.esperar();
                assert!(p.app.marco().falla.is_none(), "{d:?}: {:?}", p.app.marco().falla);
                for _ in 0..p.app.marco().vista.as_ref().unwrap().pestanas.len() {
                    p.pulsar(KeyCode::End);
                    p.pulsar(KeyCode::Char('o'));
                    assert!(!p.ve().contains('\u{1b}'));
                    p.pulsar(KeyCode::Tab);
                }
            }
        }
    });
}

#[test]
fn un_error_dice_que_hacer_y_una_respuesta_vieja_se_descarta() {
    con_persona("error", 120, |p| {
        p.app.abrir(Destino::Caso("nada".into()));
        p.esperar();
        p.debe_ver("No se pudo");
        p.debe_ver("Esc vuelve");
        p.pulsar(KeyCode::Esc);
        // Se entra y se sale antes de que llegue la respuesta: no debe reemplazar la pantalla de inicio.
        p.app.tecla(KeyCode::Enter.into());
        p.app.tecla(KeyCode::Esc.into());
        std::thread::sleep(Duration::from_millis(800));
        p.app.recoger();
        p.debe_ver("¿Qué quieres averiguar?");
    });
}

#[test]
fn exporta_lo_filtrado_sin_formulas() {
    con_persona("exportar", 120, |p| {
        p.app.abrir(Destino::entidades(Default::default()));
        p.esperar();
        p.escribir("/ejemplan");
        p.pulsar(KeyCode::Enter);
        p.pulsar(KeyCode::Char('e'));
        let f = std::fs::read_dir(p.app.s.rutas.base.join("exportados")).unwrap().next().unwrap().unwrap().path();
        let t = std::fs::read_to_string(f).unwrap();
        assert!(t.contains("EJEMPLÁN") && !t.contains("CUSCO"), "{t}");
        assert_eq!(dibujo::csv("=HYPERLINK(1)"), "'=HYPERLINK(1)");
        assert_eq!(dibujo::csv("-5.2"), "-5.2");
    });
}

#[test]
fn analizar_pide_permiso() {
    con_persona("analizar", 120, |p| {
        p.app.abrir(Destino::Datos);
        p.esperar();
        p.pulsar(KeyCode::Enter);
        p.debe_ver("Reemplaza las alertas guardadas");
        p.pulsar(KeyCode::Char('n'));
        assert_eq!(p.app.pila.len(), 2, "«n» no analiza");
        p.pulsar(KeyCode::Enter);
        p.pulsar(KeyCode::Char('s'));
        p.debe_ver("Análisis terminado");
    });
}

/// Dibuja las pantallas con los datos de este equipo. Sirve para mirar un cambio de diseño:
/// `cargo test --release -p corrup mira_los_datos_reales -- --ignored --nocapture`. La salida trae nombres: no la publiques.
#[test]
#[ignore = "necesita los datos locales"]
fn mira_los_datos_reales() {
    let app = App::new(Servicio::new(None).unwrap(), true);
    let mut p = Persona { app, term: Terminal::new(TestBackend::new(150, 32)).unwrap() };
    p.esperar();
    println!("{}", p.ve());
    for d in [Destino::Regiones, Destino::casos(Default::default()), Destino::entidades(crate::territorio::FiltroEntidades { departamento: "PUNO".into(), ..Default::default() }),
        Destino::Proveedores(1), Destino::Entidad("20131378620".into()), Destino::Buscar("puente carrozable".into()), Destino::Reglas, Destino::Datos] {
        let t = Instant::now();
        p.app.abrir(d.clone());
        p.esperar();
        println!("{d:?}: {} ms\n{}", t.elapsed().as_millis(), p.ve());
    }
}
