//! Abre páginas en el navegador.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enlace {
    Repositorio,
    Versiones,
    ClaudeCode,
    Codex,
}

impl Enlace {
    fn url(self) -> &'static str {
        match self {
            Self::Repositorio => "https://github.com/DennisRom001/LumeQuota",
            Self::Versiones => "https://github.com/DennisRom001/LumeQuota/releases/latest",
            Self::ClaudeCode => "https://code.claude.com/docs/en/setup",
            Self::Codex => "https://developers.openai.com/codex/cli",
        }
    }
}

pub fn abrir(enlace: Enlace) {
    abrir_url(enlace.url().to_owned());
}

#[cfg(windows)]
pub fn abrir_url(direccion: String) {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    use windows_sys::w;

    let url: Vec<u16> = direccion.encode_utf16().chain([0]).collect();
    // SAFETY: ambas cadenas terminan en cero y viven durante la llamada.
    let codigo = unsafe {
        ShellExecuteW(
            null_mut(),
            w!("open"),
            url.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        )
    };
    if codigo as usize <= 32 {
        eprintln!("LumeQuota: no se pudo abrir el navegador");
    }
}

#[cfg(not(windows))]
pub fn abrir_url(direccion: String) {
    let programa = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    // Un hilo aparte espera al lanzador para no dejar un proceso zombi.
    std::thread::spawn(move || {
        let mut orden = std::process::Command::new(programa);
        orden.arg(direccion);
        if std::env::var_os("APPIMAGE").is_some() {
            // La AppImage apunta a sus propias bibliotecas y a su Python; el
            // navegador debe usar los del sistema.
            orden.env_remove("LD_LIBRARY_PATH").env_remove("PYTHONHOME");
        }
        if let Err(error) = orden.status() {
            eprintln!("LumeQuota: no se pudo abrir el navegador: {error}");
        }
    });
}
