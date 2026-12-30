//! LumeQuota 2: monitor nativo con iced dibujado por CPU.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod actualizaciones;
mod ajustes;
mod app;
mod bandeja;
mod comparar;
mod componentes;
mod datos;
mod detalle;
mod ejecutor;
mod enlaces;
mod estimacion;
mod gesto;
mod iconos;
mod modelo;
mod panel;
mod pantalla;
mod pildora;
mod plataforma;
mod precios;
mod prefs;
mod proyectos;
mod registros;
mod tema;

use std::sync::Arc;

use iced::advanced::graphics::text::cosmic_text::{self, fontdb};
use iced::advanced::graphics::text::font_system;

fn main() -> iced::Result {
    usar_solo_fuentes_propias();
    iced::daemon(app::App::nueva, app::App::actualizar, app::App::vista)
        .title("LumeQuota")
        .subscription(app::App::eventos)
        .style(app::App::estilo)
        .default_font(tema::INTER)
        .executor::<ejecutor::Ejecutor>()
        .run()
}

/// iced indexa todas las fuentes del sistema; aquí sobran y ocupan memoria.
fn usar_solo_fuentes_propias() {
    let mut base = fontdb::Database::new();
    for fuente in tema::FUENTES {
        base.load_font_source(fontdb::Source::Binary(Arc::new(fuente)));
    }
    let nuevo = cosmic_text::FontSystem::new_with_locale_and_db("es".into(), base);
    if let Ok(mut sistema) = font_system().write() {
        *sistema.raw() = nuevo;
    }
}
