//! LumeQuota: cuánto cuestan tus herramientas de IA, en una píldora flotante.
//!
//! iced dibuja con la CPU (tiny-skia): la app pasa el día en reposo y no
//! compensa mantener abierto un contexto de GPU.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod actualizaciones;
mod ajustes;
mod app;
mod bandeja;
mod comparar;
mod componentes;
mod cuotas;
mod datos;
mod detalle;
mod ejecutor;
mod enlaces;
mod estimacion;
mod gesto;
mod iconos;
mod instalador;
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

/// iced carga el índice de todas las fuentes del sistema. Aquí solo se usan las
/// incrustadas, así que se cambia por uno que las tiene solo a ellas.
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
