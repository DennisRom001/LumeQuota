//! Abre páginas en el navegador. Solo admite direcciones fijas del programa.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enlace {
    Repositorio,
    Versiones,
}

impl Enlace {
    fn url(self) -> &'static str {
        match self {
            Self::Repositorio => "https://github.com/DennisRom001/LumeQuota",
            Self::Versiones => "https://github.com/DennisRom001/LumeQuota/releases/latest",
        }
    }
}

#[cfg(windows)]
pub fn abrir(enlace: Enlace) {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    use windows_sys::w;

    let url: Vec<u16> = enlace.url().encode_utf16().chain([0]).collect();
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
        eprintln!("LumeQuota: no se pudo abrir {}", enlace.url());
    }
}

#[cfg(not(windows))]
pub fn abrir(enlace: Enlace) {
    let programa = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    // Un hilo aparte espera al lanzador para no dejar un proceso zombi.
    std::thread::spawn(move || {
        if let Err(error) = std::process::Command::new(programa)
            .arg(enlace.url())
            .status()
        {
            eprintln!("LumeQuota: no se pudo abrir {}: {error}", enlace.url());
        }
    });
}
