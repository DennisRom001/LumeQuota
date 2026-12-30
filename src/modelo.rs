//! Estado de los proveedores. Sin dependencias de la interfaz.

use crate::cuotas::Lectura;
use crate::datos::{Conexion, Detalle};
use crate::estimacion::{Dia, Resumen};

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
            Self::Claude => "Claude Code",
            Self::Codex => "Codex",
            Self::Gemini => "En estudio",
            Self::Cursor => "Estimación manual",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Periodo {
    /// Cinco horas. Este y el diario son los que muestra el anillo.
    Corto,
    Diario,
    Semanal,
    Ciclo,
}

impl Periodo {
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Corto => "Límite de 5 horas",
            Self::Diario => "Límite diario",
            Self::Semanal => "Semanal",
            Self::Ciclo => "Ciclo mensual",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Consumido {
    pub porcentaje: u8,
    /// Segundos desde 1970 en hora local. `None` si la ventana no ha empezado.
    pub reinicia: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limite {
    pub periodo: Periodo,
    /// `None` si no se conoce. No se estima.
    pub consumido: Option<Consumido>,
}

/// Límites de un plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Uso {
    pub plan: String,
    pub limites: Vec<Limite>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sesion {
    Ausente,
    /// Hay sesión, pero el proveedor no se ha usado en el periodo.
    Inactiva(Uso),
    Activa(Uso),
    Conectando,
    /// Aún no hay porcentajes; el texto dice por qué.
    Esperando(&'static str),
    /// Falta el programa oficial que los da.
    SinPrograma,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nivel {
    Normal,
    Alto,
    Agotado,
}

impl Nivel {
    pub fn de(porcentaje: u8) -> Self {
        match porcentaje {
            0..80 => Self::Normal,
            80..95 => Self::Alto,
            _ => Self::Agotado,
        }
    }
}

impl Cuenta {
    /// Los proveedores sin actividad se dibujan atenuados.
    pub fn activa(&self) -> bool {
        matches!(self.sesion, Sesion::Activa(_) | Sesion::Ausente)
    }

    pub fn uso(&self) -> Option<&Uso> {
        match &self.sesion {
            Sesion::Inactiva(uso) | Sesion::Activa(uso) => Some(uso),
            _ => None,
        }
    }

    /// Porcentaje de la ventana de 5 horas o diaria, si se conoce.
    pub fn corto(&self) -> Option<u8> {
        let corto = |l: &&Limite| matches!(l.periodo, Periodo::Corto | Periodo::Diario);
        let limite = self.uso()?.limites.iter().find(corto)?;
        Some(limite.consumido?.porcentaje)
    }

    /// Lo que se sabe de un proveedor. `local` es la hora local.
    pub fn de(d: &Detalle, lectura: Option<&Lectura>, local: i64) -> Self {
        let sesion = match lectura {
            None if d.conexion == Conexion::Manual => Sesion::SinCalibrar,
            None => Sesion::NoDisponible,
            Some(Lectura::Consultando) => Sesion::Esperando("Consultando…"),
            Some(Lectura::Conectando) => Sesion::Conectando,
            Some(Lectura::SinPrograma) => Sesion::SinPrograma,
            Some(Lectura::SinSesion) => Sesion::Ausente,
            Some(Lectura::Fallo(motivo)) => Sesion::Esperando(motivo),
            Some(Lectura::Lista(cuota)) => {
                let mut limites = cuota.limites.clone();
                for l in &mut limites {
                    // Tras el reinicio, el porcentaje anterior ya no vale.
                    l.consumido = l.consumido.filter(|c| c.reinicia.is_none_or(|r| r > local));
                }
                Sesion::Activa(Uso {
                    plan: cuota.plan.clone(),
                    limites,
                })
            }
        };
        Self {
            proveedor: d.proveedor,
            sesion,
        }
    }

    /// Pone en la tarjeta de Cursor lo que calibró el usuario.
    pub fn estimar(&mut self, r: &Resumen, hoy: Dia) {
        self.sesion = Sesion::Activa(Uso {
            plan: "Estimado".into(),
            limites: vec![limite(Periodo::Ciclo, r.uso, hoy + r.faltan(), 0)],
        });
    }
}

fn limite(periodo: Periodo, porcentaje: u8, dia: Dia, hora: i64) -> Limite {
    Limite {
        periodo,
        consumido: Some(Consumido {
            porcentaje,
            reinicia: Some(dia * 86_400 + hora * 3_600),
        }),
    }
}

/// `Se restablece a las 6:00 p. m.`, con el día si no es hoy.
pub fn reinicio(local: i64, hoy: Dia) -> String {
    // El 1 de enero de 1970 fue jueves.
    const SEMANA: [&str; 7] = ["jue", "vie", "sáb", "dom", "lun", "mar", "mié"];
    let (dia, resto) = (local.div_euclid(86_400), local.rem_euclid(86_400));
    let (h, m) = (resto / 3_600, resto / 60 % 60);
    let hora = format!(
        "{}:{m:02} {}",
        (h + 11) % 12 + 1,
        if h < 12 { "a. m." } else { "p. m." }
    );
    match dia - hoy {
        ..=0 if h % 12 == 1 => format!("Se restablece a la {hora}"),
        ..=0 => format!("Se restablece a las {hora}"),
        1..=7 => format!(
            "Se restablece el {}, {hora}",
            SEMANA[dia.rem_euclid(7) as usize]
        ),
        dias => format!("Se restablece en {dias} días"),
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
pub fn ejemplo(hoy: Dia) -> Vec<Cuenta> {
    let domingo = hoy + 1 + (2 - hoy).rem_euclid(7);
    let plan = |plan: &str, corto, hora, semanal| Uso {
        plan: plan.into(),
        limites: vec![
            limite(Periodo::Corto, corto, hoy, hora),
            limite(Periodo::Semanal, semanal, domingo, 9),
        ],
    };
    let cuenta = |proveedor| Cuenta {
        proveedor,
        sesion: match proveedor {
            Proveedor::Claude => Sesion::Activa(plan("Max", 34, 18, 9)),
            Proveedor::Codex => Sesion::Activa(plan("Plus", 91, 21, 47)),
            Proveedor::Gemini => Sesion::Ausente,
            Proveedor::Cursor => Sesion::Inactiva(Uso {
                plan: "Pro".into(),
                limites: vec![limite(Periodo::Ciclo, 0, hoy + 12, 0)],
            }),
        },
    };
    Proveedor::TODOS.map(cuenta).into()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_anillo_solo_usa_la_ventana_de_5_horas() {
        let corto: Vec<_> = ejemplo(20_000).iter().map(Cuenta::corto).collect();
        // Cursor solo tiene ciclo mensual, así que no llena el anillo.
        assert_eq!(corto, [Some(34), Some(91), None, None]);
    }

    #[test]
    fn un_porcentaje_deja_de_valer_al_reiniciarse() {
        let d = crate::datos::vacio(Proveedor::Claude, Conexion::Local);
        let lista = Lectura::Lista(crate::cuotas::Cuota {
            plan: "Max".into(),
            limites: vec![limite(Periodo::Corto, 60, 0, 1)],
            leida: 0,
        });
        assert_eq!(Cuenta::de(&d, Some(&lista), 3_599).corto(), Some(60));
        assert_eq!(Cuenta::de(&d, Some(&lista), 3_600).corto(), None);
    }

    #[test]
    fn el_nivel_cambia_en_los_umbrales() {
        for (porcentaje, nivel) in [
            (0, Nivel::Normal),
            (79, Nivel::Normal),
            (80, Nivel::Alto),
            (94, Nivel::Alto),
            (95, Nivel::Agotado),
            (100, Nivel::Agotado),
        ] {
            assert_eq!(Nivel::de(porcentaje), nivel);
        }
    }

    #[test]
    fn el_reinicio_dice_la_hora_y_el_dia_si_hace_falta() {
        // 30-12-2026, miércoles.
        let hoy = 20_817;
        for (dias, minutos, texto) in [
            (0, 18 * 60, "a las 6:00 p. m."),
            (0, 13 * 60 + 5, "a la 1:05 p. m."),
            (0, 12 * 60, "a las 12:00 p. m."),
            (1, 30, "el jue, 12:30 a. m."),
            (4, 9 * 60, "el dom, 9:00 a. m."),
            (7, 9 * 60, "el mié, 9:00 a. m."),
            (12, 0, "en 12 días"),
        ] {
            let local = (hoy + dias) * 86_400 + minutos * 60;
            assert_eq!(reinicio(local, hoy), format!("Se restablece {texto}"));
        }
    }

    #[test]
    fn el_ejemplo_semanal_siempre_cae_en_domingo() {
        for hoy in 20_810..20_820 {
            let cuentas = ejemplo(hoy);
            let semanal = cuentas[0].uso().unwrap().limites[1].consumido.unwrap();
            assert!(reinicio(semanal.reinicia.unwrap(), hoy).contains("el dom, 9:00"));
        }
    }

    #[test]
    fn hay_una_cuenta_por_proveedor_y_en_orden() {
        let orden: Vec<_> = ejemplo(20_000).iter().map(|c| c.proveedor).collect();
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
}
