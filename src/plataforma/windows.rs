use iced::window::Window;
use iced::{Point, Rectangle, Size};
use windows_sys::Win32::Foundation::{LPARAM, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetCursorPos, MONITORINFOF_PRIMARY};
use windows_sys::core::BOOL;

use super::Clase;

pub fn iniciar() {}

pub fn preparar(_: &dyn Window, _: Clase, escala: f32) -> Vec<Rectangle> {
    areas_fisicas()
        .into_iter()
        .map(|area| area * (1.0 / escala))
        .collect()
}

/// Escritorio de cada monitor sin la barra de tareas, en píxeles físicos.
/// El principal va primero.
fn areas_fisicas() -> Vec<Rectangle> {
    let mut areas: Vec<(bool, Rectangle)> = Vec::new();
    // SAFETY: `anotar` solo se ejecuta durante esta llamada, así que el puntero
    // a `areas` es válido y exclusivo todo ese tiempo.
    unsafe {
        EnumDisplayMonitors(
            std::ptr::null_mut(),
            std::ptr::null(),
            Some(anotar),
            &raw mut areas as LPARAM,
        );
    }
    areas.sort_by_key(|(principal, _)| !principal);
    areas.into_iter().map(|(_, area)| area).collect()
}

unsafe extern "system" fn anotar(monitor: HMONITOR, _: HDC, _: *mut RECT, datos: LPARAM) -> BOOL {
    // SAFETY: `datos` es el `&raw mut areas` que pasa `areas_fisicas`.
    let areas = unsafe { &mut *(datos as *mut Vec<(bool, Rectangle)>) };
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `monitor` viene de Windows e `info` declara su tamaño.
    if unsafe { GetMonitorInfoW(monitor, &mut info) } != 0 {
        let r = info.rcWork;
        areas.push((
            info.dwFlags & MONITORINFOF_PRIMARY != 0,
            Rectangle::new(
                Point::new(r.left as f32, r.top as f32),
                Size::new((r.right - r.left) as f32, (r.bottom - r.top) as f32),
            ),
        ));
    }
    1
}

/// Posición absoluta del cursor.
pub fn cursor(escala: f32) -> Option<Point> {
    let mut p = POINT { x: 0, y: 0 };
    // SAFETY: `p` es válido durante la llamada.
    (unsafe { GetCursorPos(&mut p) } != 0)
        .then(|| Point::new(p.x as f32 / escala, p.y as f32 / escala))
}
