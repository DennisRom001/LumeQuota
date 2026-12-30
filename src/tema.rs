//! Colores de los dos temas y tipografías incrustadas.

use iced::font::{Family, Weight};
use iced::{Color, Font, color};

use crate::modelo::Nivel;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Preferencia {
    #[default]
    Sistema,
    Oscuro,
    Claro,
}

impl Preferencia {
    pub const TODAS: [Self; 3] = [Self::Sistema, Self::Oscuro, Self::Claro];

    pub fn nombre(self) -> &'static str {
        match self {
            Self::Sistema => "Sistema",
            Self::Oscuro => "Oscuro",
            Self::Claro => "Claro",
        }
    }

    pub fn clave(self) -> &'static str {
        match self {
            Self::Sistema => "sistema",
            Self::Oscuro => "oscuro",
            Self::Claro => "claro",
        }
    }

    pub fn desde_clave(clave: &str) -> Option<Self> {
        Self::TODAS.into_iter().find(|p| p.clave() == clave)
    }

    pub fn paleta(self, sistema_claro: bool) -> &'static Paleta {
        match self {
            Self::Claro => &PIEDRA,
            Self::Sistema if sistema_claro => &PIEDRA,
            _ => &CARBON,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Paleta {
    pub fondo: Color,
    pub tarjeta: Color,
    pub borde: Color,
    pub texto: Color,
    pub secundario: Color,
    pub pista: Color,
    pub verde: Color,
    pub ambar: Color,
    pub rojo: Color,
    pub gris: Color,
}

pub static CARBON: Paleta = Paleta {
    fondo: color!(0x161715),
    tarjeta: color!(0x1E201D),
    borde: color!(0x31342F),
    texto: color!(0xECEEE9),
    secundario: color!(0x9DA299),
    pista: color!(0x31342F),
    verde: color!(0x3DDC84),
    ambar: color!(0xF2B24A),
    rojo: color!(0xF4776B),
    gris: color!(0x7D8379),
};

/// El verde, el ámbar y el rojo son más oscuros que en carbón para que contrasten.
pub static PIEDRA: Paleta = Paleta {
    fondo: color!(0xECEEE9),
    tarjeta: color!(0xF8F9F6),
    borde: color!(0xD3D7CE),
    texto: color!(0x161715),
    secundario: color!(0x5A6056),
    pista: color!(0xDBDFD6),
    verde: color!(0x147A43),
    ambar: color!(0x955600),
    rojo: color!(0xB3261E),
    gris: color!(0x757B71),
};

impl Paleta {
    pub fn de_uso(&self, porcentaje: u8) -> Color {
        match Nivel::de(porcentaje) {
            Nivel::Normal => self.verde,
            Nivel::Alto => self.ambar,
            Nivel::Agotado => self.rojo,
        }
    }
}

pub static FUENTES: [&[u8]; 3] = [
    include_bytes!("../assets/fonts/Inter-Regular.ttf"),
    include_bytes!("../assets/fonts/Inter-SemiBold.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-Medium.ttf"),
];

pub const INTER: Font = Font::with_name("Inter");
pub const INTER_FUERTE: Font = Font {
    weight: Weight::Semibold,
    ..INTER
};
/// Todas sus cifras miden lo mismo, así que los porcentajes no bailan.
pub const MONO: Font = Font {
    family: Family::Name("JetBrains Mono"),
    weight: Weight::Medium,
    ..Font::DEFAULT
};

#[cfg(test)]
mod pruebas {
    use super::*;

    fn luminancia(c: Color) -> f32 {
        let [r, g, b, _] = c.into_linear();
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    fn contraste(a: Color, b: Color) -> f32 {
        let (a, b) = (luminancia(a), luminancia(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn el_texto_y_los_estados_contrastan_en_ambos_temas() {
        for p in [&CARBON, &PIEDRA] {
            for fondo in [p.fondo, p.tarjeta] {
                for texto in [p.texto, p.secundario, p.verde, p.ambar, p.rojo] {
                    let c = contraste(texto, fondo);
                    assert!(c >= 4.5, "{texto} sobre {fondo}: {c:.2}");
                }
                // El gris solo se usa en gráficos: basta 3:1.
                assert!(contraste(p.gris, fondo) >= 3.0);
            }
        }
    }

    #[test]
    fn la_preferencia_manda_sobre_el_sistema() {
        assert_eq!(Preferencia::Oscuro.paleta(true), &CARBON);
        assert_eq!(Preferencia::Claro.paleta(false), &PIEDRA);
        assert_eq!(Preferencia::Sistema.paleta(true), &PIEDRA);
        assert_eq!(Preferencia::Sistema.paleta(false), &CARBON);
    }
}
