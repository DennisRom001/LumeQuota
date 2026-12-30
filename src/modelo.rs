//! Estado de los proveedores. Sin dependencias de la interfaz.

use crate::datos::{Conexion, Detalle};
use crate::estimacion::Resumen;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Proveedor {
    Claude,
    Codex,
    Gemini,
    Cursor,
}

impl Proveedor {
    pub const TODOS: [Self; 4] = [Self::Claude, Self::Codex, Self::Gemini, Self::Cursor];

    pub fn nombre(self) -> &'static str {
        match self {
            Self::Claude => "Claude",
            Self::Codex => "ChatGPT",
            Self::Gemini => "Gemini",
            Self::Cursor => "Cursor",
        }
    }

    /// En qué punto está su integración real.
    pub fn integracion(self) -> &'static str {
        match self {
            Self::Claude => "Registros locales",
            Self::Codex => "Prevista",
            Self::Gemini => "En estudio",
            Self::Cursor => "Estimación manual",
        }
    }
}

/// Consumo dentro de una ventana de cuota.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Uso {
    pub plan: &'static str,
    pub porcentaje: u8,
    pub ventana: &'static str,
    pub reinicia_en_min: u32,
    pub semanal: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sesion {
    Ausente,
    /// Hay sesión, pero el proveedor no se ha usado en el periodo.
    Inactiva(Uso),
    Activa(Uso),
    /// Todavía se leen los registros del equipo.
    Leyendo,
    /// Costo estimado con los registros del equipo; no dicen la cuota.
    Local {
        hoy: u32,
        semana: u32,
    },
    SinRegistros,
    /// Cursor, mientras el usuario no copie su porcentaje.
    SinCalibrar,
    /// Esta versión aún no sabe leer este proveedor.
    NoDisponible,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cuenta {
    pub proveedor: Proveedor,
    pub sesion: Sesion,
}

/// Lo que comunica el punto de cada ícono.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Estado {
    Normal,
    Atencion,
    Inactivo,
}

/// A partir de este porcentaje el uso se considera alto.
pub const USO_ALTO: u8 = 80;

impl Cuenta {
    pub fn estado(&self) -> Estado {
        match &self.sesion {
            Sesion::Ausente => Estado::Atencion,
            Sesion::Inactiva(_)
            | Sesion::Leyendo
            | Sesion::SinRegistros
            | Sesion::SinCalibrar
            | Sesion::NoDisponible => Estado::Inactivo,
            Sesion::Activa(uso)
                if uso.porcentaje >= USO_ALTO || uso.semanal.is_some_and(|s| s >= USO_ALTO) =>
            {
                Estado::Atencion
            }
            Sesion::Activa(_) | Sesion::Local { .. } => Estado::Normal,
        }
    }

    pub fn uso(&self) -> Option<&Uso> {
        match &self.sesion {
            Sesion::Inactiva(uso) | Sesion::Activa(uso) => Some(uso),
            _ => None,
        }
    }

    /// Lo que se sabe de un proveedor por sus datos.
    pub fn de(d: &Detalle) -> Self {
        Self {
            proveedor: d.proveedor,
            sesion: match d.conexion {
                Conexion::Leyendo => Sesion::Leyendo,
                Conexion::Local => Sesion::Local {
                    hoy: d.hoy(),
                    semana: d.total(7),
                },
                Conexion::SinRegistros => Sesion::SinRegistros,
                Conexion::Manual => Sesion::SinCalibrar,
                _ => Sesion::NoDisponible,
            },
        }
    }

    /// Pone en la tarjeta de Cursor lo que calibró el usuario.
    pub fn estimar(&mut self, r: &Resumen) {
        self.sesion = Sesion::Activa(Uso {
            plan: "Pro",
            porcentaje: r.uso,
            ventana: "Estimado",
            reinicia_en_min: r.faltan() as u32 * 1440,
            semanal: None,
        });
    }
}

impl Uso {
    pub fn detalle(&self) -> String {
        format!(
            "{} · Reinicia en {}",
            self.ventana,
            duracion(self.reinicia_en_min)
        )
    }
}

/// `2m`, `3h 5m`, `12d`: las dos unidades más útiles como máximo.
pub fn duracion(minutos: u32) -> String {
    let (dias, horas, min) = (minutos / 1440, minutos % 1440 / 60, minutos % 60);
    match (dias, horas, min) {
        (0, 0, m) => format!("{m}m"),
        (0, h, 0) => format!("{h}h"),
        (0, h, m) => format!("{h}h {m}m"),
        (d, 0, _) => format!("{d}d"),
        (d, h, _) => format!("{d}d {h}h"),
    }
}

/// Datos inventados y fijos, para pruebas y capturas.
pub fn ejemplo() -> Vec<Cuenta> {
    let cuenta = |proveedor| Cuenta {
        proveedor,
        sesion: match proveedor {
            Proveedor::Claude => Sesion::Activa(Uso {
                plan: "Max",
                porcentaje: 34,
                ventana: "Ventana 5h",
                reinicia_en_min: 2,
                semanal: Some(9),
            }),
            Proveedor::Codex => Sesion::Activa(Uso {
                plan: "Plus",
                porcentaje: 91,
                ventana: "Ventana 5h",
                reinicia_en_min: 185,
                semanal: Some(47),
            }),
            Proveedor::Gemini => Sesion::Ausente,
            Proveedor::Cursor => Sesion::Inactiva(Uso {
                plan: "Pro",
                porcentaje: 0,
                ventana: "Mensual",
                reinicia_en_min: 12 * 1440,
                semanal: None,
            }),
        },
    };
    Proveedor::TODOS.map(cuenta).into()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn activa(porcentaje: u8, semanal: Option<u8>) -> Cuenta {
        Cuenta {
            proveedor: Proveedor::Claude,
            sesion: Sesion::Activa(Uso {
                plan: "Max",
                porcentaje,
                ventana: "Ventana 5h",
                reinicia_en_min: 2,
                semanal,
            }),
        }
    }

    #[test]
    fn el_uso_alto_pide_atencion_desde_el_umbral() {
        assert_eq!(activa(79, None).estado(), Estado::Normal);
        assert_eq!(activa(80, None).estado(), Estado::Atencion);
        assert_eq!(activa(5, Some(80)).estado(), Estado::Atencion);
    }

    #[test]
    fn sin_sesion_e_inactivo_se_distinguen() {
        let [claude, codex, gemini, cursor] = &ejemplo()[..] else {
            panic!("faltan proveedores");
        };
        assert_eq!(claude.estado(), Estado::Normal);
        assert_eq!(codex.estado(), Estado::Atencion);
        assert_eq!(gemini.estado(), Estado::Atencion);
        assert!(gemini.uso().is_none());
        assert_eq!(cursor.estado(), Estado::Inactivo);
    }

    #[test]
    fn hay_una_cuenta_por_proveedor_y_en_orden() {
        let orden: Vec<_> = ejemplo().iter().map(|c| c.proveedor).collect();
        assert_eq!(orden, Proveedor::TODOS);
    }

    #[test]
    fn las_duraciones_se_abrevian() {
        for (minutos, texto) in [
            (0, "0m"),
            (2, "2m"),
            (60, "1h"),
            (185, "3h 5m"),
            (1440, "1d"),
            (1500, "1d 1h"),
            (12 * 1440, "12d"),
        ] {
            assert_eq!(duracion(minutos), texto);
        }
    }

    #[test]
    fn el_detalle_sigue_el_formato_acordado() {
        assert_eq!(
            activa(1, None).uso().unwrap().detalle(),
            "Ventana 5h · Reinicia en 2m"
        );
    }
}
