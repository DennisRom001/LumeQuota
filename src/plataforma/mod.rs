//! Lo que iced no expone: áreas útiles, tipo de ventana y recorte nativo.

#[cfg_attr(target_os = "linux", path = "linux.rs")]
#[cfg_attr(target_os = "windows", path = "windows.rs")]
#[cfg_attr(target_os = "macos", path = "macos.rs")]
mod sistema;

pub use sistema::{cursor, iniciar, preparar};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clase {
    Pildora,
    Panel,
}
