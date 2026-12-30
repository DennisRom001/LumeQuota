//! Descarga, verifica e instala una versión nueva.
//!
//! El instalador se comprueba en memoria con la llave pública del proyecto y solo
//! llega al disco si la firma es válida. La firma cubre también el nombre del
//! archivo, que lleva la versión: no se puede hacer pasar una versión vieja, aunque
//! esté bien firmada, por la que se ofrece.

use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{env, fs};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use minisign_verify::{PublicKey, Signature};
use semver::Version;

use crate::actualizaciones::agente;

const LLAVE: &str = include_str!("../firma/lumequota.key.pub");
const DESCARGAS: &str = "https://github.com/DennisRom001/LumeQuota/releases/download";
/// Muy por encima de lo que pesan: solo evita llenar la memoria.
const TAMANO_MAXIMO: u64 = 100 * 1024 * 1024;
const PLAZO: Duration = Duration::from_secs(1_800);

/// Cómo está instalada esta copia y qué archivo la actualiza.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Destino {
    /// Nombre de la plataforma en `latest.json`.
    pub clave: &'static str,
    sufijo: &'static str,
    /// Lo que se reemplaza. En Windows lo decide el instalador.
    #[cfg_attr(windows, allow(dead_code))]
    ruta: PathBuf,
    /// Carpeta de trabajo, borrada al empezar y al terminar.
    trabajo: PathBuf,
}

/// Una versión publicada que se puede instalar aquí si trae firma.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Oferta {
    pub version: Version,
    /// `None` si esta copia no se puede actualizar sola.
    pub firma: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motivo {
    Descarga,
    Firma,
    Instalacion,
}

impl Motivo {
    pub fn texto(self) -> &'static str {
        match self {
            Self::Descarga => "La descarga se interrumpió",
            Self::Firma => "Firma no válida: no se instaló",
            Self::Instalacion => "No se pudo instalar aquí",
        }
    }
}

#[derive(Debug)]
pub enum Paso {
    /// Porcentaje descargado.
    Avance(u8),
    Lista(Preparada),
    Fallo(Motivo),
}

/// Una versión verificada, lista para reemplazar a esta.
#[derive(Debug)]
pub struct Preparada {
    destino: Destino,
    nueva: PathBuf,
}

impl Preparada {
    /// Si va bien, hay que cerrar la app enseguida: la nueva se abre sola.
    pub fn lanzar(&self) -> io::Result<()> {
        sistema::lanzar(&self.destino, &self.nueva)
    }
}

impl Destino {
    /// `None` en una copia portable, un `.deb` o una compilación propia.
    pub fn actual() -> Option<Self> {
        sistema::destino(&env::current_exe().ok()?)
    }

    fn archivo(&self, version: &Version) -> String {
        format!("LumeQuota_{version}_{}", self.sufijo)
    }
}

/// Borra lo que dejó la actualización anterior. En Windows el instalador no puede
/// borrarse a sí mismo.
pub fn limpiar() {
    if let Some(destino) = Destino::actual() {
        let _ = fs::remove_dir_all(destino.trabajo);
    }
}

/// Bloquea mientras descarga: va fuera del hilo de la interfaz.
pub fn preparar(oferta: &Oferta, avisar: impl Fn(Paso)) {
    let resultado = Destino::actual()
        .ok_or(Motivo::Instalacion)
        .and_then(|d| intentar(d, oferta, |p| avisar(Paso::Avance(p))));
    let paso = match resultado {
        Ok(preparada) => Paso::Lista(preparada),
        Err(motivo) => Paso::Fallo(motivo),
    };
    avisar(paso);
}

fn intentar(
    destino: Destino,
    oferta: &Oferta,
    avance: impl FnMut(u8),
) -> Result<Preparada, Motivo> {
    let firma = oferta.firma.as_deref().ok_or(Motivo::Instalacion)?;
    // Antes de descargar: si aquí no se puede escribir, no vale la pena.
    let _ = fs::remove_dir_all(&destino.trabajo);
    fs::create_dir(&destino.trabajo).map_err(|_| Motivo::Instalacion)?;
    let archivo = destino.archivo(&oferta.version);
    let resultado = descargar(&oferta.version, &archivo, avance).and_then(|datos| {
        if !verificar(&datos, firma, &archivo, LLAVE) {
            return Err(Motivo::Firma);
        }
        sistema::guardar(&destino, &archivo, &datos).map_err(|_| Motivo::Instalacion)
    });
    match resultado {
        Ok(nueva) => Ok(Preparada { destino, nueva }),
        Err(motivo) => {
            let _ = fs::remove_dir_all(&destino.trabajo);
            Err(motivo)
        }
    }
}

fn descargar(
    version: &Version,
    archivo: &str,
    mut avance: impl FnMut(u8),
) -> Result<Vec<u8>, Motivo> {
    // La dirección no sale del manifiesto: siempre es la de este repositorio.
    let respuesta = agente(PLAZO)
        .get(format!("{DESCARGAS}/v{version}/{archivo}"))
        .call()
        .map_err(|_| Motivo::Descarga)?;
    let cuerpo = respuesta.into_body();
    let total = cuerpo.content_length();
    let lector = cuerpo.into_with_config().limit(TAMANO_MAXIMO).reader();
    leer(lector, total, &mut avance).map_err(|_| Motivo::Descarga)
}

fn leer(
    mut lector: impl Read,
    total: Option<u64>,
    avance: &mut impl FnMut(u8),
) -> io::Result<Vec<u8>> {
    let mut datos = Vec::new();
    let mut parte = vec![0; 64 * 1024];
    let mut anterior = 0;
    loop {
        let n = lector.read(&mut parte)?;
        if n == 0 {
            return Ok(datos);
        }
        datos.extend_from_slice(&parte[..n]);
        let porcentaje = total.map_or(0, |t| (datos.len() as u64 * 100 / t.max(1)).min(100) as u8);
        if porcentaje != anterior {
            anterior = porcentaje;
            avance(porcentaje);
        }
    }
}

/// `firma` y `llave` son archivos de minisign codificados en base64.
fn verificar(datos: &[u8], firma: &str, archivo: &str, llave: &str) -> bool {
    let texto = |codificado: &str| String::from_utf8(STANDARD.decode(codificado.trim()).ok()?).ok();
    let leidas = || {
        let llave = PublicKey::decode(&texto(llave)?).ok()?;
        Some((llave, Signature::decode(&texto(firma)?).ok()?))
    };
    let Some((llave, firma)) = leidas() else {
        return false;
    };
    // El comentario solo es de fiar después de comprobar la firma, que lo cubre.
    llave.verify(datos, &firma, false).is_ok()
        && firma
            .trusted_comment()
            .split('\t')
            .any(|campo| campo.strip_prefix("file:") == Some(archivo))
}

#[cfg(windows)]
mod sistema {
    use super::*;
    use std::process::{Child, Command};

    pub fn destino(exe: &Path) -> Option<Destino> {
        let carpeta = exe.parent()?;
        let programas = env::var_os("ProgramFiles").map(PathBuf::from);
        let (clave, sufijo) = if carpeta.join("uninstall.exe").is_file() {
            ("windows-x86_64-nsis", "x64-setup.exe")
        } else if programas.is_some_and(|p| carpeta == p.join("LumeQuota")) {
            ("windows-x86_64-msi", "x64_en-US.msi")
        } else {
            return None;
        };
        Some(Destino {
            clave,
            sufijo,
            ruta: exe.to_owned(),
            trabajo: env::temp_dir().join("LumeQuota-actualizacion"),
        })
    }

    pub fn guardar(destino: &Destino, archivo: &str, datos: &[u8]) -> io::Result<PathBuf> {
        let ruta = destino.trabajo.join(archivo);
        fs::write(&ruta, datos)?;
        Ok(ruta)
    }

    pub fn lanzar(destino: &Destino, nueva: &Path) -> io::Result<()> {
        if destino.clave.ends_with("msi") {
            // Su asistente pide permiso de administrador y al final ofrece abrir la app.
            let sistema = env::var_os("SystemRoot").ok_or(io::ErrorKind::NotFound)?;
            let asistente = Command::new(PathBuf::from(sistema).join(r"System32\msiexec.exe"))
                .arg("/i")
                .arg(nueva)
                .spawn()?;
            poner_delante(&asistente);
        } else {
            // Solo muestra el avance, abre la app al terminar y no repone los accesos
            // directos que se hayan borrado.
            Command::new(nueva).args(["/P", "/R", "/NS"]).spawn()?;
        }
        Ok(())
    }

    /// Si la app se cierra antes de que aparezca el asistente, Windows lo deja detrás
    /// de las demás ventanas. Se le cede el primer plano y se espera a que lo tome.
    fn poner_delante(asistente: &Child) {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            AllowSetForegroundWindow, GetForegroundWindow, GetWindowThreadProcessId,
        };
        let id = asistente.id();
        // SAFETY: solo recibe un número de proceso.
        unsafe { AllowSetForegroundWindow(id) };
        for _ in 0..50 {
            let mut delante = 0;
            // SAFETY: admite una ventana nula, y `delante` vive durante la llamada.
            unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut delante) };
            if delante == id {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

#[cfg(target_os = "macos")]
mod sistema {
    use super::*;
    use std::process::Command;

    pub fn destino(exe: &Path) -> Option<Destino> {
        // LumeQuota.app/Contents/MacOS/lumequota
        let app = exe.ancestors().nth(3)?;
        // macOS abre desde una copia de solo lectura lo que no se movió a Aplicaciones.
        let copia = exe
            .components()
            .any(|c| c.as_os_str() == "AppTranslocation");
        if copia || app.extension()? != "app" {
            return None;
        }
        Some(Destino {
            clave: if cfg!(target_arch = "aarch64") {
                "darwin-aarch64-app"
            } else {
                "darwin-x86_64-app"
            },
            sufijo: "universal.app.tar.gz",
            ruta: app.to_owned(),
            trabajo: app.parent()?.join(".LumeQuota-actualizacion"),
        })
    }

    pub fn guardar(destino: &Destino, archivo: &str, datos: &[u8]) -> io::Result<PathBuf> {
        let paquete = destino.trabajo.join(archivo);
        fs::write(&paquete, datos)?;
        let estado = Command::new("/usr/bin/tar")
            .arg("-xzf")
            .arg(&paquete)
            .arg("-C")
            .arg(&destino.trabajo)
            .status()?;
        let nueva = destino.trabajo.join("LumeQuota.app");
        if estado.success() && nueva.join("Contents/MacOS/lumequota").is_file() {
            Ok(nueva)
        } else {
            Err(io::ErrorKind::InvalidData.into())
        }
    }

    pub fn lanzar(destino: &Destino, nueva: &Path) -> io::Result<()> {
        reemplazar(destino, nueva)?;
        Command::new("/usr/bin/open")
            .arg("-n")
            .arg(&destino.ruta)
            .spawn()?;
        Ok(())
    }

    pub fn reemplazar(destino: &Destino, nueva: &Path) -> io::Result<()> {
        let anterior = destino.trabajo.join("anterior.app");
        fs::rename(&destino.ruta, &anterior)?;
        if let Err(error) = fs::rename(nueva, &destino.ruta) {
            fs::rename(&anterior, &destino.ruta)?;
            return Err(error);
        }
        let _ = fs::remove_dir_all(&destino.trabajo);
        Ok(())
    }
}

#[cfg(target_os = "linux")]
mod sistema {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;

    pub fn destino(exe: &Path) -> Option<Destino> {
        // Otra AppImage puede haber abierto esta copia y dejarle sus variables.
        let montada = PathBuf::from(env::var_os("APPDIR")?);
        if !exe.starts_with(montada.canonicalize().ok()?) {
            return None;
        }
        // Si es un enlace, se reemplaza el archivo al que apunta.
        en_imagen(
            &PathBuf::from(env::var_os("APPIMAGE")?)
                .canonicalize()
                .ok()?,
        )
    }

    pub fn en_imagen(imagen: &Path) -> Option<Destino> {
        Some(Destino {
            clave: "linux-x86_64-appimage",
            sufijo: "amd64.AppImage",
            ruta: imagen.to_owned(),
            trabajo: imagen.parent()?.join(".LumeQuota-actualizacion"),
        })
    }

    pub fn guardar(destino: &Destino, archivo: &str, datos: &[u8]) -> io::Result<PathBuf> {
        let ruta = destino.trabajo.join(archivo);
        fs::write(&ruta, datos)?;
        fs::set_permissions(&ruta, fs::Permissions::from_mode(0o755))?;
        Ok(ruta)
    }

    pub fn lanzar(destino: &Destino, nueva: &Path) -> io::Result<()> {
        reemplazar(destino, nueva)?;
        let mut orden = Command::new(&destino.ruta);
        for variable in ["APPDIR", "APPIMAGE", "LD_LIBRARY_PATH", "PYTHONHOME"] {
            orden.env_remove(variable);
        }
        orden.spawn()?;
        Ok(())
    }

    pub fn reemplazar(destino: &Destino, nueva: &Path) -> io::Result<()> {
        fs::rename(nueva, &destino.ruta)?;
        let _ = fs::remove_dir_all(&destino.trabajo);
        Ok(())
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Llave desechable: su parte privada no se guardó. Firma el texto «hola».
    const LLAVE_PRUEBA: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXkgNkM2RjFGMzZFNUEzRkUwQQpSV1FLL3FQbE5oOXZiTmZOZVV2QWZSVHBMUSthZDRoczNNTTRocnkyandxdXFncStYWjUvSmU1Qwo=";
    const FIRMA: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIG1pbmlzaWduIHNlY3JldCBrZXkKUlVRSy9xUGxOaDl2YkVlMnNNTWRBNDkwNmVzTk40UXg5bXpUcy9IRXZOTVdmaDVtZ2Q0eHJlNmQzV2hzcWtuRE1GT0xkdTBrNFVweVNId0lLeFZxM3ljR29ONi9RT1RHWkFVPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxCWZpbGU6THVtZVF1b3RhXzkuOS45X3g2NC1zZXR1cC5leGUKZXEyd3BTaGRLSlBCS3VORjkycTBRMXVHeHA3UXV1c29kRHAzeDM1SkViNW1xMUxxQXppelZtaEp2OXBRaEo3ZitOQ0VVUDczeWE3TGc2SkViWTBUQVE9PQo=";
    const ARCHIVO: &str = "LumeQuota_9.9.9_x64-setup.exe";

    #[test]
    fn solo_vale_el_archivo_firmado_con_la_llave_correcta() {
        assert!(verificar(b"hola", FIRMA, ARCHIVO, LLAVE_PRUEBA));
        assert!(!verificar(b"hola!", FIRMA, ARCHIVO, LLAVE_PRUEBA));
        assert!(!verificar(b"hola", FIRMA, ARCHIVO, LLAVE));
        for firma in ["", "????", "aG9sYQ=="] {
            assert!(!verificar(b"hola", firma, ARCHIVO, LLAVE_PRUEBA));
        }
    }

    #[test]
    fn una_version_vieja_no_pasa_por_nueva() {
        let otro = "LumeQuota_10.0.0_x64-setup.exe";
        assert!(!verificar(b"hola", FIRMA, otro, LLAVE_PRUEBA));
        // Tampoco cambiando el nombre dentro de la firma.
        let texto = String::from_utf8(STANDARD.decode(FIRMA).unwrap()).unwrap();
        let falsa = STANDARD.encode(texto.replace("9.9.9", "10.0.0"));
        assert!(!verificar(b"hola", &falsa, otro, LLAVE_PRUEBA));
    }

    #[test]
    fn la_llave_del_proyecto_es_valida() {
        let texto = String::from_utf8(STANDARD.decode(LLAVE.trim()).unwrap()).unwrap();
        assert!(PublicKey::decode(&texto).is_ok());
    }

    #[test]
    fn el_avance_llega_al_final_sin_repetirse() {
        let mut pasos = Vec::new();
        let datos = vec![7; 1_000_000];
        let leido = leer(&datos[..], Some(1_000_000), &mut |p| pasos.push(p)).unwrap();
        assert_eq!(leido, datos);
        assert_eq!(pasos.last(), Some(&100));
        assert!(pasos.windows(2).all(|p| p[0] < p[1]));
    }

    #[test]
    fn una_compilacion_propia_no_se_actualiza_sola() {
        assert_eq!(Destino::actual(), None);
    }

    #[cfg(unix)]
    fn carpeta(nombre: &str) -> PathBuf {
        let c = env::temp_dir().join(format!("lumequota-{nombre}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&c);
        fs::create_dir_all(&c).unwrap();
        c
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn la_appimage_nueva_ocupa_el_lugar_de_la_anterior() {
        use std::os::unix::fs::PermissionsExt;
        let c = carpeta("imagen");
        let imagen = c.join("Mi LumeQuota.AppImage");
        fs::write(&imagen, "vieja").unwrap();
        let destino = sistema::en_imagen(&imagen).unwrap();
        fs::create_dir(&destino.trabajo).unwrap();
        let nueva = sistema::guardar(&destino, "x.AppImage", b"nueva").unwrap();
        sistema::reemplazar(&destino, &nueva).unwrap();
        assert_eq!(fs::read(&imagen).unwrap(), b"nueva");
        assert_eq!(
            fs::metadata(&imagen).unwrap().permissions().mode() & 0o777,
            0o755
        );
        assert!(!destino.trabajo.exists());
        fs::remove_dir_all(c).unwrap();
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn la_app_nueva_ocupa_el_lugar_de_la_anterior() {
        let c = carpeta("app");
        let crear = |base: &Path, texto: &str| {
            let exe = base.join("LumeQuota.app/Contents/MacOS/lumequota");
            fs::create_dir_all(exe.parent().unwrap()).unwrap();
            fs::write(&exe, texto).unwrap();
            exe
        };
        crear(&c.join("origen"), "nueva");
        let paquete = c.join("paquete.tar.gz");
        let empacado = std::process::Command::new("tar")
            .arg("-czf")
            .arg(&paquete)
            .arg("-C")
            .arg(c.join("origen"))
            .arg("LumeQuota.app")
            .status()
            .unwrap();
        assert!(empacado.success());

        let exe = crear(&c, "vieja");
        let destino = sistema::destino(&exe).unwrap();
        fs::create_dir(&destino.trabajo).unwrap();
        let datos = fs::read(&paquete).unwrap();
        let nueva = sistema::guardar(&destino, "x.tar.gz", &datos).unwrap();
        sistema::reemplazar(&destino, &nueva).unwrap();
        assert_eq!(fs::read(&exe).unwrap(), b"nueva");
        assert!(!destino.trabajo.exists());
        assert!(sistema::guardar(&destino, "x.tar.gz", b"roto").is_err());
        fs::remove_dir_all(c).unwrap();
    }

    /// Con la última versión publicada en GitHub: `cargo test -- --ignored`.
    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "descarga de GitHub"]
    fn instala_la_version_publicada() {
        use crate::actualizaciones::{Estado, comprobar};
        let c = carpeta("publicada");
        let app = c.join("LumeQuota.app");
        fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
        let destino = sistema::destino(&app.join("Contents/MacOS/lumequota")).unwrap();
        let Estado::Disponible(oferta) = comprobar("1.9.0", Some(destino.clave)) else {
            panic!("sin versión publicada");
        };
        let mut ultimo = 0;
        let lista = intentar(destino, &oferta, |p| ultimo = p).unwrap();
        assert_eq!(ultimo, 100);
        sistema::reemplazar(&lista.destino, &lista.nueva).unwrap();
        let firma = std::process::Command::new("codesign")
            .args(["--verify", "--deep", "--strict"])
            .arg(&app)
            .status()
            .unwrap();
        assert!(firma.success());
        fs::remove_dir_all(c).unwrap();
    }
}
