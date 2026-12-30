//! Comparación entre proveedores.

use iced::widget::{Column, column, row, text};
use iced::{Center, Element, Fill};

use crate::componentes::*;
use crate::datos::{DIAS, abreviar, dinero, porcentajes};
use crate::iconos;
use crate::panel::{Aviso, Contexto};
use crate::tema::{INTER_FUERTE, MONO};

pub fn tarjetas(c: Contexto<'_>) -> Vec<Element<'_, Aviso>> {
    let p = c.p;
    let costos: Vec<u32> = c.datos.iter().map(|d| d.total(DIAS)).collect();
    let partes = porcentajes(&costos);
    let tokens: u64 = c.datos.iter().map(|d| d.tokens()).sum();
    let filas = c
        .datos
        .iter()
        .zip(&partes)
        .zip(tonos(p))
        .map(|((d, parte), tono)| {
            let vacio = d.diario.is_empty();
            let nombre = row![
                punto(if vacio { p.pista } else { tono }),
                dibujo(iconos::de(d.proveedor), 16.0, p.texto),
                text(d.proveedor.nombre())
                    .size(12)
                    .font(INTER_FUERTE)
                    .width(Fill),
            ]
            .spacing(8)
            .align_y(Center);
            if vacio {
                return nombre
                    .push(text("Sin datos").size(12).color(p.secundario))
                    .into();
            }
            column![
                nombre.push(text(dinero(d.total(DIAS))).size(12).font(MONO)),
                linea(format!("{parte}% · {} tokens", abreviar(d.tokens())), p),
            ]
            .spacing(3)
            .into()
        });
    vec![tarjeta(
        "Reparto del gasto, 30 días",
        column![
            row![
                cifra("Total", dinero(costos.iter().sum()), p),
                cifra("Tokens", abreviar(tokens), p),
            ]
            .spacing(8),
            reparto(costos.iter().copied().zip(tonos(p))),
            Column::with_children(filas).spacing(10),
        ]
        .spacing(12),
        p,
    )]
}
