//! Pone el ícono, el nombre y la versión en el ejecutable de Windows.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icons/app/icon.ico");
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("assets/icons/app/icon.ico")
        .set("ProductName", "LumeQuota")
        .set("FileDescription", "LumeQuota")
        .set("LegalCopyright", "MIT © 2026 DennisRom001")
        .set_language(0x0C0A)
        .compile()
        .expect("no se pudo incrustar el ícono");
}
