//! Proyectos y sesiones, de todos los proveedores o de uno.

use iced::widget::{Column, Row, column, container, row, text};
use iced::{Center, Element, Fill};

use crate::componentes::*;
use crate::datos::{Proyecto, Sesion, abreviar, dinero, hace};
use crate::iconos;
use crate::modelo::Proveedor;
use crate::panel::{Aviso, Contexto};
use crate::tema::{INTER_FUERTE, MONO, Paleta};

/// Sesiones que se muestran como máximo.
const SESIONES: usize = 30;

pub fn tarjetas(c: Contexto<'_>, filtro: Option<Proveedor>) -> Vec<Element<'_, Aviso>> {
    let p = c.p;
    let mut lista: Vec<(Proveedor, &Proyecto)> = c
        .datos
        .iter()
        .filter(|d| filtro.is_none_or(|f| f == d.proveedor))
        .flat_map(|d| d.proyectos.iter().map(|x| (d.proveedor, x)))
        .collect();
    lista.sort_by_key(|(_, x)| x.hace_min());

    let por_sesiones = c.interfaz.por_sesiones;
    let mut sesiones: Vec<(Proveedor, &Proyecto, &Sesion)> = lista
        .iter()
        .flat_map(|(v, x)| x.recientes.iter().map(|s| (*v, *x, s)))
        .collect();
    sesiones.sort_by_key(|(_, _, s)| s.hace_min);
    sesiones.truncate(SESIONES);

    let contador = if por_sesiones {
        let total: u32 = lista.iter().map(|(_, x)| x.sesiones).sum();
        format!(
            "{} recientes de {}",
            sesiones.len(),
            plural(total, "sesión", "sesiones")
        )
    } else {
        plural(lista.len() as u32, "proyecto", "proyectos")
    };
    let mut salida = vec![marco(
        column![
            selector(
                [
                    ("Proyectos", !por_sesiones, Aviso::PorSesiones(false)),
                    ("Sesiones", por_sesiones, Aviso::PorSesiones(true)),
                ],
                p,
            ),
            text(contador).size(12).color(p.secundario),
        ]
        .spacing(10),
        p,
    )];
    if por_sesiones {
        salida.extend(sesiones.into_iter().map(|(v, x, s)| suelta(v, x, s, p)));
    } else {
        salida.extend(lista.into_iter().map(|(v, x)| proyecto(v, x, p)));
    }
    salida
}

pub fn plural(n: u32, uno: &str, varios: &str) -> String {
    format!("{n} {}", if n == 1 { uno } else { varios })
}

fn proyecto<'a>(v: Proveedor, x: &'a Proyecto, p: &'static Paleta) -> Element<'a, Aviso> {
    let chips = [
        plural(x.sesiones, "sesión", "sesiones"),
        format!("{} tokens", abreviar(x.tokens)),
        format!("caché {}%", x.cache),
        x.modelo.clone(),
    ];
    let recientes = x.recientes.iter().map(|s| {
        row![
            linea(&s.titulo, p),
            text(hace(s.hace_min)).size(11).color(p.secundario),
        ]
        .spacing(8)
        .align_y(Center)
        .into()
    });
    marco(
        column![
            row![
                dibujo(iconos::de(v), 16.0, p.texto),
                text(&x.nombre).size(13).font(INTER_FUERTE).width(Fill),
                text(dinero(x.costo)).size(13).font(MONO),
            ]
            .spacing(8)
            .align_y(Center),
            row![
                linea(format!("{} · {}", x.ruta, hace(x.hace_min())), p),
                text!("hoy {}", dinero(x.hoy)).size(12).color(p.secundario),
            ]
            .spacing(8),
            Row::with_children(chips.map(|t| chip(t, p)))
                .spacing(5)
                .wrap(),
            separador(p),
            Column::with_children(recientes).spacing(6),
        ]
        .spacing(9),
        p,
    )
}

fn suelta<'a>(
    v: Proveedor,
    x: &'a Proyecto,
    s: &'a Sesion,
    p: &'static Paleta,
) -> Element<'a, Aviso> {
    marco(
        column![
            row![
                dibujo(iconos::de(v), 16.0, p.texto),
                text(&s.titulo).size(12).font(INTER_FUERTE).width(Fill),
                text(dinero(s.costo)).size(12).font(MONO),
            ]
            .spacing(8),
            linea(
                format!(
                    "{} · {} tokens · {}",
                    x.nombre,
                    abreviar(s.tokens),
                    hace(s.hace_min)
                ),
                p
            ),
        ]
        .spacing(6),
        p,
    )
}

fn separador<'a>(p: &'static Paleta) -> Element<'a, Aviso> {
    container(iced::widget::space())
        .width(Fill)
        .height(1)
        .style(move |_| container::Style::default().background(p.borde))
        .into()
}
