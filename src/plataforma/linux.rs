use std::error::Error;

use iced::window::Window;
use iced::window::raw_window_handle::RawWindowHandle;
use iced::{Point, Rectangle, Size};
use x11rb::connection::Connection;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _, PropMode};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

use super::Clase;

pub fn iniciar() {}

/// Quita la ventana de la barra de tareas y devuelve las áreas útiles.
/// Se llama con la ventana aún oculta, antes de que el gestor la vea.
pub fn preparar(ventana: &dyn Window, _: Clase, escala: f32) -> Vec<Rectangle> {
    let id = match ventana.window_handle().map(|h| h.as_raw()) {
        Ok(RawWindowHandle::Xlib(h)) => h.window as u32,
        Ok(RawWindowHandle::Xcb(h)) => h.window.get(),
        _ => return Vec::new(),
    };
    consultar(id, escala).unwrap_or_else(|error| {
        eprintln!("LumeQuota: no se pudo consultar X11: {error}");
        Vec::new()
    })
}

fn consultar(ventana: u32, escala: f32) -> Result<Vec<Rectangle>, Box<dyn Error>> {
    let (x, pantalla) = x11rb::connect(None)?;
    let raiz = x.setup().roots[pantalla].root;

    let estados = [
        atomo(&x, "_NET_WM_STATE_ABOVE")?,
        atomo(&x, "_NET_WM_STATE_SKIP_TASKBAR")?,
        atomo(&x, "_NET_WM_STATE_SKIP_PAGER")?,
        atomo(&x, "_NET_WM_STATE_STICKY")?,
    ];
    let mapeada = x.get_window_attributes(ventana)?.reply()?.map_state
        != x11rb::protocol::xproto::MapState::UNMAPPED;
    // Una vez visible, el estado pertenece al gestor de ventanas.
    if !mapeada {
        for (propiedad, valor) in [
            ("_NET_WM_STATE", &estados[..]),
            (
                "_NET_WM_WINDOW_TYPE",
                &[atomo(&x, "_NET_WM_WINDOW_TYPE_UTILITY")?][..],
            ),
        ] {
            x.change_property32(
                PropMode::REPLACE,
                ventana,
                atomo(&x, propiedad)?,
                AtomEnum::ATOM,
                valor,
            )?
            .check()?;
        }
    }

    let util: Vec<f32> = x
        .get_property(
            false,
            raiz,
            atomo(&x, "_NET_WORKAREA")?,
            AtomEnum::CARDINAL,
            0,
            4,
        )?
        .reply()?
        .value32()
        .map(|v| v.map(|n| n as f32).collect())
        .unwrap_or_default();
    let util = match util[..] {
        [x, y, w, h] => Some(Rectangle::new(Point::new(x, y), Size::new(w, h))),
        _ => None,
    };

    let mut monitores = x.randr_get_monitors(raiz, true)?.reply()?.monitors;
    monitores.sort_by_key(|m| !m.primary);
    Ok(monitores
        .iter()
        .map(|m| {
            let monitor = Rectangle::new(
                Point::new(f32::from(m.x), f32::from(m.y)),
                Size::new(f32::from(m.width), f32::from(m.height)),
            );
            let area = util
                .and_then(|u| u.intersection(&monitor))
                .unwrap_or(monitor);
            area * (1.0 / escala)
        })
        .collect())
}

fn atomo(x: &RustConnection, nombre: &str) -> Result<u32, Box<dyn Error>> {
    Ok(x.intern_atom(false, nombre.as_bytes())?.reply()?.atom)
}

/// Posición absoluta del cursor. Reutiliza la conexión entre llamadas.
pub fn cursor(escala: f32) -> Option<Point> {
    thread_local! {
        static X11: Option<(RustConnection, usize)> = x11rb::connect(None).ok();
    }
    X11.with(|x11| {
        let (x, pantalla) = x11.as_ref()?;
        let raiz = x.setup().roots[*pantalla].root;
        let p = x.query_pointer(raiz).ok()?.reply().ok()?;
        Some(Point::new(
            f32::from(p.root_x) / escala,
            f32::from(p.root_y) / escala,
        ))
    })
}
