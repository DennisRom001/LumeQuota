use iced::window::Window;
use iced::window::raw_window_handle::RawWindowHandle;
use iced::{Point, Rectangle, Size};
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSColor, NSEvent, NSScreen, NSView,
};

use super::Clase;

/// Sin ícono en el Dock ni en Cmd+Tab.
pub fn iniciar() {
    if let Some(hilo) = MainThreadMarker::new() {
        NSApplication::sharedApplication(hilo)
            .setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    }
}

/// softbuffer pinta sin canal alfa: las esquinas las recorta la capa nativa.
pub fn preparar(ventana: &dyn Window, clase: Clase, _: f32) -> Vec<Rectangle> {
    let Some(hilo) = MainThreadMarker::new() else {
        return Vec::new();
    };
    if let Ok(RawWindowHandle::AppKit(h)) = ventana.window_handle().map(|h| h.as_raw()) {
        // SAFETY: winit garantiza un NSView vivo mientras exista la ventana, y
        // estamos en el hilo principal.
        let vista: &NSView = unsafe { h.ns_view.cast().as_ref() };
        vista.setWantsLayer(true);
        if let Some(capa) = vista.layer() {
            capa.setCornerRadius(match clase {
                Clase::Pildora => f64::from(crate::pildora::medidas::ALTO) / 2.0,
                Clase::Panel => 16.0,
            });
            capa.setMasksToBounds(true);
        }
        if let Some(ventana) = vista.window() {
            ventana.setOpaque(false);
            ventana.setBackgroundColor(Some(&NSColor::clearColor()));
            ventana.invalidateShadow();
        }
    }

    // AppKit mide desde abajo; iced, desde arriba de la pantalla principal.
    let pantallas = NSScreen::screens(hilo);
    let alto = pantallas
        .firstObject()
        .map_or(0.0, |p| p.frame().size.height);
    pantallas
        .iter()
        .map(|p| {
            let v = p.visibleFrame();
            Rectangle::new(
                Point::new(
                    v.origin.x as f32,
                    (alto - v.origin.y - v.size.height) as f32,
                ),
                Size::new(v.size.width as f32, v.size.height as f32),
            )
        })
        .collect()
}

/// Posición absoluta del cursor, medida desde arriba como en iced.
pub fn cursor(_: f32) -> Option<Point> {
    let alto = NSScreen::screens(MainThreadMarker::new()?)
        .firstObject()?
        .frame()
        .size
        .height;
    let p = NSEvent::mouseLocation();
    Some(Point::new(p.x as f32, (alto - p.y) as f32))
}
