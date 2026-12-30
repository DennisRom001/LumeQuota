//! Lo único que recuerda la app entre una sesión y otra.

use std::path::{Path, PathBuf};
use std::{env, fs, io};

use iced::{Point, Size};

use crate::estimacion::Calibracion;
use crate::tema::Preferencia;

const ARCHIVO: &str = "LumeQuota/preferencias.conf";
const ARCHIVO_ALFA: &str = "LumeQuota2/prototipo.conf";

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Prefs {
    pub posicion: Option<Point>,
    pub tema: Preferencia,
    pub buscar_al_abrir: bool,
    /// Solo si el usuario estiró el panel.
    pub panel: Option<Size>,
    pub cursor: Option<Calibracion>,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            posicion: None,
            tema: Preferencia::default(),
            buscar_al_abrir: true,
            panel: None,
            cursor: None,
        }
    }
}

impl Prefs {
    pub fn leer() -> Self {
        base().map_or_else(Self::default, |b| Self::leer_en(&b))
    }

    /// Las primeras alfas guardaban en otra carpeta. Sus ajustes valen hasta que
    /// se guarde algo en la actual.
    fn leer_en(base: &Path) -> Self {
        fs::read_to_string(base.join(ARCHIVO))
            .or_else(|_| fs::read_to_string(base.join(ARCHIVO_ALFA)))
            .map(|texto| Self::interpretar(&texto))
            .unwrap_or_default()
    }

    pub fn guardar(&self) -> io::Result<()> {
        self.guardar_en(&base().ok_or(io::ErrorKind::NotFound)?)
    }

    fn guardar_en(&self, base: &Path) -> io::Result<()> {
        let ruta = base.join(ARCHIVO);
        if let Some(carpeta) = ruta.parent() {
            fs::create_dir_all(carpeta)?;
        }
        // Escribir aparte y renombrar evita dejar el archivo a medias.
        let temporal = ruta.with_extension("tmp");
        fs::write(&temporal, self.texto())?;
        fs::rename(temporal, ruta)
    }

    fn interpretar(texto: &str) -> Self {
        let (mut x, mut y, mut ancho, mut alto) = (None, None, None, None);
        let mut prefs = Self::default();
        for (clave, valor) in texto.lines().filter_map(|l| l.split_once('=')) {
            let numero = || valor.trim().parse::<f32>().ok().filter(|n| n.is_finite());
            match clave.trim() {
                "x" => x = numero(),
                "y" => y = numero(),
                "ancho" => ancho = numero(),
                "alto" => alto = numero(),
                "cursor" => prefs.cursor = calibracion(valor),
                "tema" => prefs.tema = Preferencia::desde_clave(valor.trim()).unwrap_or_default(),
                "actualizaciones" => prefs.buscar_al_abrir = valor.trim() != "no",
                _ => {}
            }
        }
        prefs.posicion = x.zip(y).map(|(x, y)| Point::new(x, y));
        prefs.panel = ancho.zip(alto).map(|(w, h)| Size::new(w, h));
        prefs
    }

    fn texto(&self) -> String {
        let buscar = if self.buscar_al_abrir { "si" } else { "no" };
        let mut texto = format!("tema={}\nactualizaciones={buscar}\n", self.tema.clave());
        if let Some(t) = self.panel {
            texto += &format!("ancho={}\nalto={}\n", t.width, t.height);
        }
        if let Some(c) = self.cursor {
            let limite = c.limite.unwrap_or(0);
            texto += &format!("cursor={} {limite} {} {}\n", c.uso, c.inicio, c.fecha);
        }
        if let Some(p) = self.posicion {
            texto += &format!("x={}\ny={}\n", p.x, p.y);
        }
        texto
    }
}

/// `uso límite inicio fecha`; un límite 0 significa sin límite.
fn calibracion(texto: &str) -> Option<Calibracion> {
    let mut partes = texto.split_whitespace();
    let c = Calibracion {
        uso: partes.next()?.parse().ok().filter(|u| *u <= 100)?,
        limite: Some(partes.next()?.parse().ok()?).filter(|l| *l > 0),
        inicio: partes
            .next()?
            .parse()
            .ok()
            .filter(|d| (1..=31).contains(d))?,
        fecha: partes.next()?.parse().ok()?,
    };
    partes.next().is_none().then_some(c)
}

/// Carpeta de configuración del usuario en cada sistema.
fn base() -> Option<PathBuf> {
    let variable = |nombre| {
        env::var_os(nombre)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    if cfg!(windows) {
        variable("APPDATA")
    } else if cfg!(target_os = "macos") {
        variable("HOME").map(|h| h.join("Library/Application Support"))
    } else {
        variable("XDG_CONFIG_HOME").or_else(|| variable("HOME").map(|h| h.join(".config")))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn ida_y_vuelta() {
        for posicion in [None, Some(Point::new(-1272.5, 8.0))] {
            for tema in Preferencia::TODAS {
                for buscar_al_abrir in [true, false] {
                    let p = Prefs {
                        posicion,
                        tema,
                        buscar_al_abrir,
                        panel: posicion.map(|_| Size::new(700.5, 520.0)),
                        cursor: posicion.map(|_| Calibracion {
                            uso: 40,
                            limite: buscar_al_abrir.then_some(500),
                            inicio: 15,
                            fecha: 20_000,
                        }),
                    };
                    assert_eq!(Prefs::interpretar(&p.texto()), p);
                }
            }
        }
    }

    #[test]
    fn conserva_los_ajustes_de_las_primeras_alfas() {
        let base = env::temp_dir().join(format!("lq-prefs-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        assert_eq!(Prefs::leer_en(&base), Prefs::default());

        let antiguo = base.join(ARCHIVO_ALFA);
        fs::create_dir_all(antiguo.parent().unwrap()).unwrap();
        fs::write(&antiguo, "tema=claro\nx=8\ny=9\n").unwrap();
        let mut p = Prefs::leer_en(&base);
        assert_eq!(p.posicion, Some(Point::new(8.0, 9.0)));

        p.posicion = Some(Point::new(20.0, 30.0));
        p.guardar_en(&base).unwrap();
        assert_eq!(Prefs::leer_en(&base), p);
        let intacto = fs::read_to_string(&antiguo).unwrap();
        assert!(intacto.contains("x=8"));
        fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn un_archivo_danado_no_rompe_el_arranque() {
        for texto in [
            "",
            "x=1",
            "x=NaN\ny=2",
            "x=a\ny=b\ntema=lila",
            "====\n\0",
            "ancho=9",
            "cursor=1 2",
            "cursor=140 0 1 1",
            "cursor=5 0 40 1",
        ] {
            assert_eq!(Prefs::interpretar(texto), Prefs::default());
        }
    }
}
