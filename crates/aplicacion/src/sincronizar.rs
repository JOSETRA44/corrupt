use crate::{Almacen, Falla, FuenteMensual, Resultado};
use corrup_dominio::Mes;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ResumenCarga {
    pub mes: String,
    /// `cargado`, `sin_cambios`, `no_publicado` o `error`.
    pub estado: &'static str,
    pub procesos: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<Falla>,
}

pub type Resumen = Vec<ResumenCarga>;

/// Carga incremental: un mes que falla no detiene a los demás y queda informado.
pub fn sincronizar(
    fuente: &dyn FuenteMensual,
    almacen: &mut dyn Almacen,
    meses: impl Iterator<Item = Mes>,
    forzar: bool,
    avisar: &dyn Fn(&str),
) -> Resumen {
    meses
        .map(|mes| {
            avisar(&format!("{mes}: comprobando"));
            let (estado, procesos, error) = match uno(fuente, almacen, mes, forzar) {
                Ok((e, n)) => (e, n, None),
                Err(f) => ("error", 0, Some(f)),
            };
            avisar(&format!("{mes}: {estado} ({procesos} procesos)"));
            ResumenCarga { mes: mes.to_string(), estado, procesos, error }
        })
        .collect()
}

fn uno(
    fuente: &dyn FuenteMensual,
    almacen: &mut dyn Almacen,
    mes: Mes,
    forzar: bool,
) -> Resultado<(&'static str, u64)> {
    let Some(huella) = fuente.huella(mes)? else {
        return Ok(("no_publicado", 0));
    };
    if !forzar && almacen.huella_cargada(mes)?.as_deref() == Some(&huella) {
        return Ok(("sin_cambios", 0));
    }
    let archivo = fuente.obtener(mes, &huella)?;
    let n = almacen.cargar_mes(mes, &archivo, &huella)?;
    fuente.liberar(&archivo);
    Ok(("cargado", n))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Codigo, Fila};
    use corrup_dominio::Regla;
    use std::{cell::Cell, collections::HashMap, path::{Path, PathBuf}};

    struct Fuente(Cell<u32>);
    impl FuenteMensual for Fuente {
        fn huella(&self, m: Mes) -> Resultado<Option<String>> {
            match m.mes {
                1 => Ok(Some("a".into())),
                2 => Err(Falla::new(Codigo::Network, "caída", "reintenta")),
                3 => Ok(Some("c".into())),
                _ => Ok(None),
            }
        }
        fn obtener(&self, _: Mes, _: &str) -> Resultado<PathBuf> {
            self.0.set(self.0.get() + 1);
            Ok(PathBuf::new())
        }
    }
    #[derive(Default)]
    struct Memoria(HashMap<Mes, String>);
    impl Almacen for Memoria {
        fn huella_cargada(&self, m: Mes) -> Resultado<Option<String>> { Ok(self.0.get(&m).cloned()) }
        fn cargar_mes(&mut self, m: Mes, _: &Path, h: &str) -> Resultado<u64> {
            self.0.insert(m, h.into());
            Ok(5)
        }
        fn evaluar(&mut self, _: &Regla) -> Resultado<u64> { unreachable!() }
        fn filas(&self, _: &str, _: &[&str]) -> Resultado<Vec<Fila>> { unreachable!() }
    }

    #[test]
    fn un_mes_caido_no_detiene_y_lo_que_no_cambio_no_se_baja() {
        let (f, mut a) = (Fuente(Cell::new(0)), Memoria::default());
        let meses = || Mes::rango("2026-01".parse().unwrap(), "2026-04".parse().unwrap());
        let estados = |r: Resumen| r.iter().map(|x| x.estado).collect::<Vec<_>>();
        let r = sincronizar(&f, &mut a, meses(), false, &|_| {});
        assert_eq!(estados(r), ["cargado", "error", "cargado", "no_publicado"]);
        let r = sincronizar(&f, &mut a, meses(), false, &|_| {});
        assert_eq!(estados(r), ["sin_cambios", "error", "sin_cambios", "no_publicado"]);
        assert_eq!(f.0.get(), 2);
    }
}
