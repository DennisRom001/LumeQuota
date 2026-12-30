//! Estimación de Cursor. El usuario copia el porcentaje que ve en su panel y
//! aquí se proyecta al cierre del ciclo, sin leer su sesión ni llamar a Cursor.

/// Días desde el 1 de enero de 1970.
pub type Dia = i64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Calibracion {
    pub uso: u8,
    pub limite: Option<u32>,
    /// Día del mes en que empieza el ciclo de facturación.
    pub inicio: u8,
    pub fecha: Dia,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resumen {
    pub uso: u8,
    pub dia: i64,
    pub dias: i64,
    /// Uso al cierre si se mantiene el ritmo medio hasta la calibración.
    pub proyeccion: i64,
    /// Prompts usados y límite, si se indicó.
    pub prompts: Option<(u32, u32)>,
}

impl Resumen {
    pub fn faltan(&self) -> i64 {
        self.dias - self.dia + 1
    }
}

impl Calibracion {
    /// `None` si ya empezó otro ciclo: el porcentaje anterior no sirve.
    pub fn resumen(&self, hoy: Dia) -> Option<Resumen> {
        let (inicio, fin) = ciclo(hoy, self.inicio);
        if !(inicio..=hoy).contains(&self.fecha) {
            return None;
        }
        let dias = fin - inicio;
        let transcurridos = self.fecha - inicio + 1;
        Some(Resumen {
            uso: self.uso,
            dia: hoy - inicio + 1,
            dias,
            proyeccion: i64::from(self.uso) * dias / transcurridos,
            prompts: self
                .limite
                .map(|l| ((u64::from(l) * u64::from(self.uso) / 100) as u32, l)),
        })
    }
}

/// Lo escrito en el formulario, todavía sin validar.
#[derive(Debug, Clone, Default)]
pub struct Campos {
    pub uso: String,
    pub limite: String,
    pub inicio: String,
}

impl Campos {
    pub fn desde(calibracion: Option<Calibracion>) -> Self {
        calibracion.map_or_else(Self::default, |c| Self {
            uso: c.uso.to_string(),
            limite: c.limite.map_or_else(String::new, |l| l.to_string()),
            inicio: c.inicio.to_string(),
        })
    }

    pub fn validar(&self, hoy: Dia) -> Result<Calibracion, &'static str> {
        let uso = self
            .uso
            .trim()
            .trim_end_matches('%')
            .trim_end()
            .replace(',', ".")
            .parse::<f32>()
            .ok()
            .filter(|u| (0.0..=100.0).contains(u))
            .ok_or("El uso debe ser un número de 0 a 100.")?;
        let limite = match self.limite.trim() {
            "" => None,
            texto => Some(
                texto
                    .parse()
                    .ok()
                    .filter(|l| *l > 0)
                    .ok_or("El límite debe ser un número entero mayor que 0.")?,
            ),
        };
        let inicio = match self.inicio.trim() {
            "" => 1,
            texto => texto
                .parse()
                .ok()
                .filter(|d| (1..=31).contains(d))
                .ok_or("El día de inicio debe estar entre 1 y 31.")?,
        };
        Ok(Calibracion {
            uso: uso.round() as u8,
            limite,
            inicio,
            fecha: hoy,
        })
    }
}

/// Primer día del ciclo que contiene `hoy` y primer día del siguiente.
fn ciclo(hoy: Dia, inicio: u8) -> (Dia, Dia) {
    let (ano, mes, _) = fecha(hoy);
    // En meses cortos, el ciclo empieza el último día.
    let en = |ano: i64, mes: i64| {
        let (ano, mes) = (ano + (mes - 1).div_euclid(12), (mes - 1).rem_euclid(12) + 1);
        let primero = dia(ano, mes, 1);
        let largo = dia(ano + mes / 12, mes % 12 + 1, 1) - primero;
        primero + i64::from(inicio).min(largo) - 1
    };
    if hoy >= en(ano, mes) {
        (en(ano, mes), en(ano, mes + 1))
    } else {
        (en(ano, mes - 1), en(ano, mes))
    }
}

/// Cuenta los años desde marzo: así el 29 de febrero cae al final y no
/// desplaza a los demás meses.
pub fn dia(ano: i64, mes: i64, dia: i64) -> Dia {
    let ano = if mes <= 2 { ano - 1 } else { ano };
    let del_ano = (153 * ((mes + 9) % 12) + 2) / 5 + dia - 1;
    365 * ano + ano.div_euclid(4) - ano.div_euclid(100) + ano.div_euclid(400) + del_ano - 719_468
}

fn fecha(numero: Dia) -> (i64, i64, i64) {
    // Se parte de un año que nunca se pasa y se avanza hasta el correcto.
    let mut ano = 1970 + numero.div_euclid(366);
    while dia(ano + 1, 1, 1) <= numero {
        ano += 1;
    }
    let mes = (1..=12)
        .rev()
        .find(|m| dia(ano, *m, 1) <= numero)
        .unwrap_or(1);
    (ano, mes, numero - dia(ano, mes, 1) + 1)
}

/// Día del calendario local de un instante, en segundos desde 1970.
pub fn dia_local(segundos: i64) -> Dia {
    local(segundos).div_euclid(86_400)
}

pub fn hoy() -> Dia {
    dia_local(crate::registros::ahora())
}

/// Los segundos desde 1970 que marcaría un reloj con la hora local.
#[cfg(windows)]
pub fn local(segundos: i64) -> i64 {
    use windows_sys::Win32::Foundation::SYSTEMTIME;
    use windows_sys::Win32::System::Time::SystemTimeToTzSpecificLocalTime;
    let utc = segundos.div_euclid(86_400);
    let (ano, mes, d) = fecha(utc);
    let resto = segundos.rem_euclid(86_400);
    let t = SYSTEMTIME {
        wYear: ano as u16,
        wMonth: mes as u16,
        wDay: d as u16,
        wHour: (resto / 3_600) as u16,
        wMinute: (resto / 60 % 60) as u16,
        ..Default::default()
    };
    let mut l = SYSTEMTIME::default();
    // SAFETY: `t` y `l` son válidos; nulo significa la zona horaria del equipo.
    if unsafe { SystemTimeToTzSpecificLocalTime(std::ptr::null(), &t, &mut l) } == 0 {
        return segundos;
    }
    dia(l.wYear.into(), l.wMonth.into(), l.wDay.into()) * 86_400
        + i64::from(l.wHour) * 3_600
        + i64::from(l.wMinute) * 60
}

#[cfg(unix)]
pub fn local(segundos: i64) -> i64 {
    let segundos = segundos as libc::time_t;
    // SAFETY: `localtime_r` escribe en `t`, válido durante la llamada; ceros
    // son un `tm` correcto.
    let t = unsafe {
        let mut t: libc::tm = std::mem::zeroed();
        libc::localtime_r(&segundos, &mut t);
        t
    };
    dia(
        i64::from(t.tm_year) + 1900,
        i64::from(t.tm_mon) + 1,
        t.tm_mday.into(),
    ) * 86_400
        + i64::from(t.tm_hour) * 3_600
        + i64::from(t.tm_min) * 60
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_calendario_es_correcto() {
        assert_eq!(dia(1970, 1, 1), 0);
        assert_eq!(dia(2000, 3, 1), 11_017);
        for numero in (-800..40_000).step_by(13) {
            let (a, m, d) = fecha(numero);
            assert_eq!(dia(a, m, d), numero);
        }
        assert_eq!(fecha(dia(2028, 2, 29)), (2028, 2, 29));
    }

    #[test]
    fn el_ciclo_cruza_meses_y_anos() {
        let caso = |hoy, inicio| ciclo(hoy, inicio);
        assert_eq!(
            caso(dia(2026, 12, 29), 15),
            (dia(2026, 12, 15), dia(2027, 1, 15))
        );
        assert_eq!(
            caso(dia(2027, 1, 3), 15),
            (dia(2026, 12, 15), dia(2027, 1, 15))
        );
        // Un ciclo que empieza el 31 cae en el 28 de febrero.
        assert_eq!(
            caso(dia(2027, 3, 2), 31),
            (dia(2027, 2, 28), dia(2027, 3, 31))
        );
    }

    fn calibrada(uso: u8, limite: Option<u32>) -> Calibracion {
        Calibracion {
            uso,
            limite,
            inicio: 1,
            fecha: dia(2026, 6, 10),
        }
    }

    #[test]
    fn proyecta_segun_el_ritmo_medio() {
        let r = calibrada(20, Some(500)).resumen(dia(2026, 6, 12)).unwrap();
        assert_eq!((r.dia, r.dias, r.faltan()), (12, 30, 19));
        assert_eq!(r.proyeccion, 60);
        assert_eq!(r.prompts, Some((100, 500)));
    }

    #[test]
    fn caduca_al_empezar_otro_ciclo() {
        assert!(calibrada(20, None).resumen(dia(2026, 6, 30)).is_some());
        assert!(calibrada(20, None).resumen(dia(2026, 7, 1)).is_none());
        // Reloj atrasado respecto a la calibración.
        assert!(calibrada(20, None).resumen(dia(2026, 6, 9)).is_none());
    }

    #[test]
    fn el_formulario_se_valida() {
        let campos = |uso: &str, limite: &str, inicio: &str| Campos {
            uso: uso.into(),
            limite: limite.into(),
            inicio: inicio.into(),
        };
        let c = campos(" 45,4 % ", "", "").validar(9).unwrap();
        assert_eq!((c.uso, c.limite, c.inicio, c.fecha), (45, None, 1, 9));
        for (uso, limite, inicio) in [
            ("", "", ""),
            ("101", "", ""),
            ("NaN", "", ""),
            ("-1", "", ""),
            ("5", "0", ""),
            ("5", "x", ""),
            ("5", "", "32"),
            ("5", "", "0"),
        ] {
            assert!(campos(uso, limite, inicio).validar(9).is_err());
        }
    }
}
