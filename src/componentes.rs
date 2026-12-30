//! Piezas visuales que comparten las vistas del panel.

use iced::widget::scrollable::{self, AutoScroll, Rail, Scroller};
use iced::widget::text::Wrapping;
use iced::widget::{Row, button, column, container, progress_bar, row, slider, svg, text};
use iced::widget::{space, text_input, toggler};
use iced::{Background, Border, Center, Color, Element, Fill, FillPortion, Shadow};

use crate::estimacion::Dia;
use crate::iconos;
use crate::modelo::{Limite, reinicio};
use crate::panel::Aviso;
use crate::tema::{INTER_FUERTE, MONO, Paleta};

pub fn dibujo<'a>(icono: &'static [u8], lado: f32, color: Color) -> Element<'a, Aviso> {
    svg(iconos::iced(icono))
        .width(lado)
        .height(lado)
        .style(move |_, _| svg::Style { color: Some(color) })
        .into()
}

pub fn caja(fondo: Color, borde: Color, radio: f32) -> container::Style {
    container::Style::default()
        .background(fondo)
        .border(Border::default().color(borde).width(1).rounded(radio))
}

pub fn boton(
    estado: button::Status,
    fondo: Color,
    borde: Color,
    radio: f32,
    p: &Paleta,
) -> button::Style {
    let fondo = match estado {
        button::Status::Hovered | button::Status::Pressed => p.pista,
        _ => fondo,
    };
    button::Style {
        background: Some(fondo.into()),
        text_color: p.texto,
        border: Border::default().color(borde).width(1).rounded(radio),
        ..button::Style::default()
    }
}

/// Botón cuadrado con un ícono, para la cabecera.
pub fn icono_boton<'a>(
    icono: &'static [u8],
    color: Color,
    aviso: Aviso,
    p: &'static Paleta,
) -> Element<'a, Aviso> {
    button(dibujo(icono, 18.0, color))
        .padding(6)
        .on_press(aviso)
        .style(move |_, estado| boton(estado, Color::TRANSPARENT, Color::TRANSPARENT, 8.0, p))
        .into()
}

pub fn pulsador<'a>(
    etiqueta: &'a str,
    aviso: Option<Aviso>,
    p: &'static Paleta,
) -> Element<'a, Aviso> {
    let activo = aviso.is_some();
    button(text(etiqueta).size(12).font(INTER_FUERTE))
        .padding([5, 11])
        .on_press_maybe(aviso)
        .style(move |_, estado| button::Style {
            text_color: if activo { p.texto } else { p.gris },
            ..boton(estado, p.fondo, p.borde, 8.0, p)
        })
        .into()
}

/// Opciones excluyentes en una fila; la elegida lleva borde verde.
pub fn selector<'a, const N: usize>(
    opciones: [(&'a str, bool, Aviso); N],
    p: &'static Paleta,
) -> Element<'a, Aviso> {
    let opciones = opciones.map(|(nombre, elegida, aviso)| {
        let borde = if elegida { p.verde } else { p.borde };
        button(text(nombre).size(13).width(Fill).align_x(Center))
            .padding([7, 0])
            .width(Fill)
            .on_press(aviso)
            .style(move |_, estado| boton(estado, p.fondo, borde, 8.0, p))
            .into()
    });
    Row::with_children(opciones).spacing(6).into()
}

pub fn tarjeta<'a>(
    titulo: &'a str,
    contenido: impl Into<Element<'a, Aviso>>,
    p: &'static Paleta,
) -> Element<'a, Aviso> {
    marco(
        column![text(titulo).size(13).font(INTER_FUERTE), contenido.into()].spacing(10),
        p,
    )
}

pub fn marco<'a>(
    contenido: impl Into<Element<'a, Aviso>>,
    p: &'static Paleta,
) -> Element<'a, Aviso> {
    container(contenido)
        .padding(12)
        .width(Fill)
        .style(move |_| caja(p.tarjeta, p.borde, 12.0))
        .into()
}

pub fn nota<'a>(contenido: impl text::IntoFragment<'a>, p: &'static Paleta) -> Element<'a, Aviso> {
    text(contenido).size(11).color(p.secundario).into()
}

/// Texto secundario en una sola línea; lo que no cabe se recorta.
pub fn linea<'a>(contenido: impl text::IntoFragment<'a>, p: &'static Paleta) -> Element<'a, Aviso> {
    container(
        text(contenido)
            .size(12)
            .color(p.secundario)
            .wrapping(Wrapping::None),
    )
    .width(Fill)
    .clip(true)
    .into()
}

/// Etiqueta a la izquierda y cifra a la derecha.
pub fn dato<'a>(
    etiqueta: impl text::IntoFragment<'a>,
    valor: impl text::IntoFragment<'a>,
    color: Color,
) -> Element<'a, Aviso> {
    row![
        text(etiqueta).size(12).width(Fill),
        text(valor).size(12).font(MONO).color(color),
    ]
    .spacing(8)
    .align_y(Center)
    .into()
}

/// Cifra destacada con su etiqueta encima.
pub fn cifra<'a>(etiqueta: &'a str, valor: String, p: &'static Paleta) -> Element<'a, Aviso> {
    column![
        text(etiqueta).size(11).color(p.secundario),
        text(valor).size(16).font(MONO),
    ]
    .spacing(2)
    .width(Fill)
    .into()
}

/// Dato breve dentro de una cápsula.
pub fn chip<'a>(contenido: impl text::IntoFragment<'a>, p: &'static Paleta) -> Element<'a, Aviso> {
    container(text(contenido).size(11).color(p.secundario))
        .padding([3, 8])
        .style(move |_| caja(p.fondo, p.borde, 10.0))
        .into()
}

pub fn medidor<'a>(porcentaje: u8, color: Color, p: &'static Paleta) -> Element<'a, Aviso> {
    progress_bar(0.0..=100.0, f32::from(porcentaje))
        .girth(4)
        .style(move |_| progress_bar::Style {
            background: p.pista.into(),
            bar: color.into(),
            border: Border::default().rounded(2),
        })
        .into()
}

/// Nombre, porcentaje, barra y hora de reinicio de un límite.
pub fn limite<'a>(
    l: &Limite,
    sin_dato: &'a str,
    hoy: Dia,
    p: &'static Paleta,
) -> Element<'a, Aviso> {
    let (cifra, uso, color, pie) = match l.consumido {
        Some(c) => (
            format!("{}%", c.porcentaje),
            c.porcentaje,
            p.de_uso(c.porcentaje),
            c.reinicia
                .map_or_else(|| "Empieza con tu próximo uso".into(), |r| reinicio(r, hoy)),
        ),
        None => ("—".into(), 0, p.secundario, sin_dato.into()),
    };
    column![
        dato(l.periodo.nombre(), cifra, color),
        medidor(uso, color, p),
        nota(pie, p),
    ]
    .spacing(4)
    .into()
}

/// Barra partida en proporción. Las partes en cero no se dibujan.
pub fn reparto<'a>(partes: impl IntoIterator<Item = (u32, Color)>) -> Element<'a, Aviso> {
    let partes = partes.into_iter().filter(|(peso, _)| *peso > 0);
    Row::with_children(partes.map(|(peso, color)| {
        container(space())
            .width(FillPortion(peso.min(u16::MAX.into()) as u16))
            .height(8)
            .style(move |_| {
                container::Style::default()
                    .background(color)
                    .border(Border::default().rounded(3))
            })
            .into()
    }))
    .spacing(2)
    .into()
}

/// Colores del reparto, en orden y distinguibles sin salir de la paleta.
pub fn tonos(p: &Paleta) -> [Color; 4] {
    [p.verde, p.secundario, p.ambar, p.pista]
}

pub fn punto<'a>(color: Color) -> Element<'a, Aviso> {
    container(space())
        .width(8)
        .height(8)
        .style(move |_| {
            container::Style::default()
                .background(color)
                .border(Border::default().rounded(4))
        })
        .into()
}

pub fn estilo_campo(estado: text_input::Status, p: &Paleta) -> text_input::Style {
    let borde = match estado {
        text_input::Status::Focused { .. } => p.verde,
        text_input::Status::Hovered => p.gris,
        _ => p.borde,
    };
    text_input::Style {
        background: p.fondo.into(),
        border: Border::default().color(borde).width(1).rounded(8),
        icon: p.secundario,
        placeholder: p.gris,
        value: p.texto,
        selection: p.verde.scale_alpha(0.35),
    }
}

pub fn estilo_deslizador(estado: slider::Status, p: &Paleta) -> slider::Style {
    let radio = match estado {
        slider::Status::Active => 7.0,
        _ => 8.0,
    };
    slider::Style {
        rail: slider::Rail {
            backgrounds: (p.verde.into(), p.pista.into()),
            width: 4.0,
            border: Border::default().rounded(2),
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Circle { radius: radio },
            background: p.verde.into(),
            border_width: 2.0,
            border_color: p.tarjeta,
        },
    }
}

pub fn interruptor(activo: bool, p: &Paleta) -> toggler::Style {
    let (fondo, borde, bola) = if activo {
        (p.verde, p.verde, p.tarjeta)
    } else {
        (p.pista, p.gris, p.secundario)
    };
    toggler::Style {
        background: fondo.into(),
        background_border_width: 1.0,
        background_border_color: borde,
        foreground: bola.into(),
        foreground_border_width: 0.0,
        foreground_border_color: Color::TRANSPARENT,
        text_color: None,
        border_radius: None,
        padding_ratio: 0.15,
    }
}

pub fn barra(estado: scrollable::Status, p: &Paleta) -> scrollable::Style {
    let color = match estado {
        scrollable::Status::Active { .. } => p.pista,
        _ => p.gris,
    };
    let carril = Rail {
        background: None,
        border: Border::default(),
        scroller: Scroller {
            background: Background::Color(color),
            border: Border::default().rounded(2),
        },
    };
    scrollable::Style {
        container: container::Style::default(),
        vertical_rail: carril,
        horizontal_rail: carril,
        gap: None,
        auto_scroll: AutoScroll {
            background: p.tarjeta.into(),
            border: Border::default().color(p.borde).width(1).rounded(12),
            shadow: Shadow::default(),
            icon: p.texto,
        },
    }
}
