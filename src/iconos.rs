//! Íconos propios y genéricos en SVG.

use iced::widget::svg;
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg;

use crate::modelo::Proveedor;

pub static AJUSTES: &[u8] = include_bytes!("../assets/icons/ajustes.svg");
pub static VOLVER: &[u8] = include_bytes!("../assets/icons/volver.svg");
pub static PROYECTOS: &[u8] = include_bytes!("../assets/icons/proyectos.svg");
pub static COMPARAR: &[u8] = include_bytes!("../assets/icons/comparar.svg");
static BANDEJA: &[u8] = include_bytes!("../assets/icons/bandeja.svg");

pub fn de(proveedor: Proveedor) -> &'static [u8] {
    match proveedor {
        Proveedor::Claude => include_bytes!("../assets/icons/claude.svg"),
        Proveedor::Codex => include_bytes!("../assets/icons/codex.svg"),
        Proveedor::Gemini => include_bytes!("../assets/icons/gemini.svg"),
        Proveedor::Cursor => include_bytes!("../assets/icons/cursor.svg"),
    }
}

pub fn iced(svg: &'static [u8]) -> svg::Handle {
    svg::Handle::from_memory(svg)
}

/// Rasteriza un SVG incrustado.
fn raster(svg: &[u8], lado: u32) -> Option<Pixmap> {
    let arbol = usvg::Tree::from_data(svg, &usvg::Options::default()).ok()?;
    let mut lienzo = Pixmap::new(lado, lado)?;
    let escala = lado as f32 / arbol.size().width();
    resvg::render(
        &arbol,
        Transform::from_scale(escala, escala),
        &mut lienzo.as_mut(),
    );
    Some(lienzo)
}

/// Ícono de la bandeja en RGBA sin premultiplicar.
pub fn bandeja(lado: u32) -> Vec<u8> {
    let Some(lienzo) = raster(BANDEJA, lado) else {
        return vec![0; (lado * lado * 4) as usize];
    };
    lienzo
        .pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn todos_los_iconos_dibujan_algo() {
        let propios = Proveedor::TODOS.map(de);
        for svg in propios
            .into_iter()
            .chain([AJUSTES, VOLVER, PROYECTOS, COMPARAR])
        {
            let lienzo = raster(svg, 40).expect("SVG válido");
            let visibles = lienzo.pixels().iter().filter(|p| p.alpha() == 255);
            assert!(visibles.count() > 40);
        }
    }

    #[test]
    fn el_icono_de_bandeja_tiene_el_tamano_pedido() {
        let rgba = bandeja(32);
        assert_eq!(rgba.len(), 32 * 32 * 4);
        assert_eq!(rgba[3], 0, "la esquina es transparente");
    }
}
