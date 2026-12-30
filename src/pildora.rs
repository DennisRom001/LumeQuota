//! Píldora flotante dibujada en una ventana transparente de iced.

use std::f32::consts::{FRAC_PI_2, TAU};

use iced::advanced::svg::Svg;
use iced::widget::canvas::path::Arc;
use iced::widget::canvas::{LineCap, Stroke};
use iced::widget::{Action, canvas};
use iced::{
    Color, Element, Event, Fill, Point, Radians, Rectangle, Renderer, Size, Theme, mouse, window,
};

use crate::gesto::{self, Fin, Gesto};
use crate::iconos;
use crate::modelo::Cuenta;
use crate::plataforma;
use crate::tema::Paleta;

/// Medidas en puntos.
pub mod medidas {
    pub const CELDA: f32 = 34.0;
    pub const RELLENO: f32 = 9.0;
    pub const ALTO: f32 = 38.0;
    pub const ICONO: f32 = 16.0;
    /// Radio y grosor del anillo que rodea cada ícono.
    pub const RADIO: f32 = 13.5;
    pub const TRAZO: f32 = 2.25;
    pub const ANCHO: f32 = CELDA * 4.0 + RELLENO * 2.0;

    /// Esquina superior izquierda del ícono `i`.
    pub fn icono(i: usize) -> (f32, f32) {
        let x = RELLENO + CELDA * i as f32 + (CELDA - ICONO) / 2.0;
        (x, (ALTO - ICONO) / 2.0)
    }

    /// Centro del ícono `i` y de su anillo.
    pub fn centro(i: usize) -> (f32, f32) {
        let (x, y) = icono(i);
        (x + ICONO / 2.0, y + ICONO / 2.0)
    }
}

pub const TAMANO: Size = Size::new(medidas::ANCHO, medidas::ALTO);

#[derive(Debug, Clone, Copy)]
pub enum Aviso {
    Mover(Point),
    Clic,
    Soltada(Point),
}

pub fn vista<'a>(
    cuentas: &'a [Cuenta],
    paleta: &'static Paleta,
    escala: f32,
) -> Element<'a, Aviso> {
    canvas(Pildora {
        cuentas,
        paleta,
        escala,
    })
    .width(Fill)
    .height(Fill)
    .into()
}

struct Pildora<'a> {
    cuentas: &'a [Cuenta],
    paleta: &'static Paleta,
    escala: f32,
}

#[derive(Default)]
struct Seguimiento {
    ventana: Point,
    cursor: Point,
    gesto: Gesto,
}

impl canvas::Program<Aviso> for Pildora<'_> {
    type State = Seguimiento;

    fn update(
        &self,
        s: &mut Seguimiento,
        evento: &Event,
        _: Rectangle,
        _: mouse::Cursor,
    ) -> Option<Action<Aviso>> {
        let aviso = match *evento {
            Event::Window(
                window::Event::Moved(p)
                | window::Event::Opened {
                    position: Some(p), ..
                },
            ) => {
                s.ventana = p;
                None
            }
            Event::Window(window::Event::Unfocused) => {
                s.gesto.cancelar();
                None
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                s.cursor = position;
                if !s.gesto.activo() {
                    return None;
                }
                s.gesto
                    .mover(s.pantalla(self.escala), gesto::UMBRAL)
                    .map(Aviso::Mover)
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                // Con la ventana quieta, sus coordenadas son fiables y son las del
                // momento del clic; el cursor del sistema ya puede haber avanzado.
                s.gesto.pulsar(s.relativa(), s.ventana);
                None
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if !s.gesto.activo() {
                    return None;
                }
                let cursor = s.pantalla(self.escala);
                s.gesto.soltar(cursor).map(|fin| match fin {
                    Fin::Clic => Aviso::Clic,
                    Fin::Soltada(p) => Aviso::Soltada(p),
                })
            }
            _ => None,
        }?;
        Some(Action::publish(aviso).and_capture())
    }

    fn draw(
        &self,
        _: &Seguimiento,
        renderer: &Renderer,
        _: &Theme,
        limites: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        use medidas::*;
        let p = self.paleta;
        let mut marco = canvas::Frame::new(renderer, limites.size());

        let capsula = |sangria: f32| {
            canvas::Path::rounded_rectangle(
                Point::new(sangria, sangria),
                Size::new(ANCHO - sangria * 2.0, ALTO - sangria * 2.0),
                (ALTO / 2.0 - sangria).into(),
            )
        };
        marco.fill(&capsula(0.0), p.borde);
        marco.fill(&capsula(1.0), p.fondo);

        for (i, cuenta) in self.cuentas.iter().enumerate() {
            let (x, y) = icono(i);
            marco.draw_svg(
                Rectangle::new(Point::new(x, y), Size::new(ICONO, ICONO)),
                Svg::new(iconos::iced(iconos::de(cuenta.proveedor))).color(tinta(p, cuenta)),
            );
            let (x, y) = centro(i);
            let centro = Point::new(x, y);
            let trazo = |color| {
                Stroke::default()
                    .with_color(color)
                    .with_width(TRAZO)
                    .with_line_cap(LineCap::Round)
            };
            let circulo = canvas::Path::circle(centro, RADIO);
            match cuenta.corto() {
                None => marco.stroke(&circulo, trazo(p.pista.scale_alpha(0.6))),
                Some(uso @ 100..) => marco.stroke(&circulo, trazo(p.de_uso(uso))),
                Some(uso) => {
                    marco.stroke(&circulo, trazo(p.pista));
                    if uso > 0 {
                        // Empieza arriba y avanza como un reloj.
                        let arco = canvas::Path::new(|b| {
                            b.arc(Arc {
                                center: centro,
                                radius: RADIO,
                                start_angle: Radians(-FRAC_PI_2),
                                end_angle: Radians(TAU * f32::from(uso) / 100.0 - FRAC_PI_2),
                            });
                        });
                        marco.stroke(&arco, trazo(p.de_uso(uso)));
                    }
                }
            }
        }
        vec![marco.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        _: &Seguimiento,
        _: Rectangle,
        _: mouse::Cursor,
    ) -> mouse::Interaction {
        mouse::Interaction::Pointer
    }
}

impl Seguimiento {
    /// Cursor en coordenadas de pantalla. Se pregunta al sistema: en X11 el
    /// ratón puede avisar antes que el movimiento de la ventana, y sumar ambos
    /// hace que la píldora rebote al arrastrarla.
    fn pantalla(&self, escala: f32) -> Point {
        plataforma::cursor(escala).unwrap_or(self.relativa())
    }

    fn relativa(&self) -> Point {
        Point::new(
            self.ventana.x + self.cursor.x,
            self.ventana.y + self.cursor.y,
        )
    }
}

/// Un proveedor inactivo también atenúa su ícono.
pub fn tinta(paleta: &Paleta, cuenta: &Cuenta) -> Color {
    if cuenta.activa() {
        paleta.texto
    } else {
        paleta.gris
    }
}
