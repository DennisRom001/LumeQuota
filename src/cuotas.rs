//! Límites de Claude y de ChatGPT, preguntados a sus programas oficiales.
//!
//! LumeQuota no ve ni guarda credenciales: abre el Claude Code o el Codex que ya
//! está instalado, le pregunta los porcentajes y lo cierra. La sesión es de ese
//! programa. Preguntar no envía mensajes a ningún modelo ni gasta uso.

use std::env;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::enlaces;
use crate::estimacion::local;
use crate::modelo::{Consumido, Limite, Periodo, Proveedor};
use crate::registros::{ahora, instante};

const RESPUESTA: Duration = Duration::from_secs(30);
/// Lo que se espera a que el usuario termine en el navegador.
const INICIO_SESION: Duration = Duration::from_secs(300);
/// Cada cuánto se vuelve a preguntar, en segundos.
const INTERVALO: i64 = 300;
/// Un porcentaje más viejo que esto ya no se muestra si fallan las consultas.
const CADUCA: i64 = 1_800;

const FALLO: &str = "No se pudo consultar; se reintenta solo";
const RECHAZO: &str = "No respondió como se esperaba: actualiza el programa";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cuota {
    pub plan: String,
    pub limites: Vec<Limite>,
    /// Segundos desde 1970.
    pub leida: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lectura {
    Consultando,
    /// El usuario está iniciando sesión fuera de LumeQuota.
    Conectando,
    SinPrograma,
    SinSesion,
    Fallo(&'static str),
    Lista(Cuota),
}

#[derive(Debug)]
struct Consulta {
    lectura: Lectura,
    ocupada: bool,
    intento: i64,
}

/// Última respuesta de cada proveedor y cuándo toca volver a preguntar.
#[derive(Debug)]
pub struct Cuotas {
    claude: Consulta,
    codex: Consulta,
}

impl Cuotas {
    pub const PROVEEDORES: [Proveedor; 2] = [Proveedor::Claude, Proveedor::Codex];

    pub fn nuevas() -> Self {
        let consulta = || Consulta {
            lectura: Lectura::Consultando,
            ocupada: false,
            intento: 0,
        };
        Self {
            claude: consulta(),
            codex: consulta(),
        }
    }

    fn una(&mut self, proveedor: Proveedor) -> Option<&mut Consulta> {
        match proveedor {
            Proveedor::Claude => Some(&mut self.claude),
            Proveedor::Codex => Some(&mut self.codex),
            _ => None,
        }
    }

    pub fn de(&self, proveedor: Proveedor) -> Option<&Lectura> {
        match proveedor {
            Proveedor::Claude => Some(&self.claude.lectura),
            Proveedor::Codex => Some(&self.codex.lectura),
            _ => None,
        }
    }

    pub fn ocupada(&self) -> bool {
        self.claude.ocupada || self.codex.ocupada
    }

    /// Reserva la consulta si toca. Con `ya` no espera al intervalo.
    pub fn empezar(&mut self, proveedor: Proveedor, ahora: i64, ya: bool) -> bool {
        let Some(c) = self.una(proveedor) else {
            return false;
        };
        let reiniciado = matches!(&c.lectura, Lectura::Lista(q) if q.limites.iter()
            .filter_map(|l| l.consumido?.reinicia)
            .any(|r| (local(c.intento)..=local(ahora)).contains(&r)));
        if c.ocupada || !(ya || reiniciado || ahora - c.intento >= INTERVALO) {
            return false;
        }
        c.ocupada = true;
        c.intento = ahora;
        true
    }

    pub fn conectando(&mut self, proveedor: Proveedor) {
        if let Some(c) = self.una(proveedor) {
            c.lectura = Lectura::Conectando;
        }
    }

    /// Un fallo pasajero no borra un porcentaje reciente.
    pub fn terminar(&mut self, proveedor: Proveedor, nueva: Lectura, ahora: i64) {
        let Some(c) = self.una(proveedor) else {
            return;
        };
        c.ocupada = false;
        let reciente = matches!(&c.lectura, Lectura::Lista(q) if ahora - q.leida < CADUCA);
        if !(reciente && matches!(nueva, Lectura::Fallo(_))) {
            c.lectura = nueva;
        }
    }
}

/// Pregunta los límites. Bloquea: va fuera del hilo de la interfaz.
pub fn leer(proveedor: Proveedor) -> Lectura {
    let Some(programa) = Programa::buscar(proveedor) else {
        return Lectura::SinPrograma;
    };
    match proveedor {
        Proveedor::Claude => leer_claude(&programa),
        _ => Codex::abrir(&programa).map_or(Lectura::Fallo(RECHAZO), |mut c| c.leer()),
    }
}

/// Lanza el inicio de sesión oficial, espera a que termine y pregunta los límites.
pub fn conectar(proveedor: Proveedor) -> Lectura {
    let Some(programa) = Programa::buscar(proveedor) else {
        return Lectura::SinPrograma;
    };
    match proveedor {
        Proveedor::Claude => match programa.terminal(&["auth", "login"]) {
            Ok(ventana) => {
                programa.esperar_sesion(ventana);
                leer_claude(&programa)
            }
            Err(_) => Lectura::Fallo("Ejecuta «claude auth login» en una terminal"),
        },
        _ => Codex::abrir(&programa).map_or(Lectura::Fallo(RECHAZO), |mut c| c.conectar()),
    }
}

// --- Claude Code ---

fn leer_claude(programa: &Programa) -> Lectura {
    let orden = programa.orden(&[
        "-p",
        "--input-format",
        "stream-json",
        "--output-format",
        "stream-json",
        "--verbose",
        "--no-session-persistence",
        // Sin los complementos ni los ganchos del usuario: solo es una pregunta.
        "--safe-mode",
    ]);
    let Some(mut d) = Dialogo::abrir(orden) else {
        return Lectura::Fallo(FALLO);
    };
    for (id, tipo) in [("inicio", "initialize"), ("uso", "get_usage")] {
        d.enviar(&json!({
            "type": "control_request", "request_id": id, "request": {"subtype": tipo}
        }));
    }
    let respuesta = d.esperar(RESPUESTA, |v| {
        let r = &v["response"];
        (v["type"] == "control_response" && r["request_id"] == "uso").then(|| r.clone())
    });
    match respuesta {
        None => Lectura::Fallo(if d.cerrado { RECHAZO } else { FALLO }),
        Some(r) if r["subtype"] == "success" => de_claude(&r["response"], ahora()),
        Some(_) => Lectura::Fallo(RECHAZO),
    }
}

fn de_claude(r: &Value, leida: i64) -> Lectura {
    let Some(plan) = r["subscription_type"].as_str() else {
        return Lectura::SinSesion;
    };
    if r["rate_limits"].is_null() && r["rate_limits_available"] == true {
        return Lectura::Fallo(FALLO);
    }
    let limite = |periodo, clave: &str| {
        let v = &r["rate_limits"][clave];
        let uso = v["utilization_precise"]
            .as_f64()
            .or_else(|| v["utilization"].as_f64());
        Limite {
            periodo,
            consumido: uso.map(|uso| Consumido {
                porcentaje: entero(uso),
                reinicia: v["resets_at"].as_str().and_then(instante).map(al_minuto),
            }),
        }
    };
    Lectura::Lista(Cuota {
        plan: mayuscula(plan),
        limites: vec![
            limite(Periodo::Corto, "five_hour"),
            limite(Periodo::Semanal, "seven_day"),
        ],
        leida,
    })
}

// --- Codex ---

struct Codex(Dialogo);

impl Codex {
    fn abrir(programa: &Programa) -> Option<Self> {
        let mut c = Self(Dialogo::abrir(programa.orden(&["app-server"]))?);
        c.pedir(
            "initialize",
            json!({"clientInfo": {
                "name": "lumequota", "title": "LumeQuota", "version": env!("CARGO_PKG_VERSION")
            }}),
        )?
        .ok()?;
        c.0.enviar(&json!({"method": "initialized"}));
        Some(c)
    }

    /// `None` si no contesta; `Err` si contesta con un error.
    fn pedir(&mut self, metodo: &str, datos: Value) -> Option<Result<Value, ()>> {
        self.0
            .enviar(&json!({"id": metodo, "method": metodo, "params": datos}));
        self.0.esperar(RESPUESTA, |v| {
            (v["id"] == metodo).then(|| v.get("result").cloned().ok_or(()))
        })
    }

    fn leer(&mut self) -> Lectura {
        match self.pedir("account/read", json!({})) {
            None => return Lectura::Fallo(FALLO),
            Some(Err(())) => return Lectura::Fallo(RECHAZO),
            Some(Ok(r)) if r["account"]["type"] != "chatgpt" => return Lectura::SinSesion,
            Some(Ok(_)) => {}
        }
        match self.pedir("account/rateLimits/read", Value::Null) {
            Some(Ok(r)) => Lectura::Lista(de_codex(&r["rateLimits"], ahora())),
            _ => Lectura::Fallo(FALLO),
        }
    }

    fn conectar(&mut self) -> Lectura {
        let Some(Ok(r)) = self.pedir("account/login/start", json!({"type": "chatgpt"})) else {
            return Lectura::Fallo(FALLO);
        };
        let url = r["authUrl"].as_str().unwrap_or_default();
        if !url.starts_with("https://auth.openai.com/") {
            return Lectura::Fallo(RECHAZO);
        }
        enlaces::abrir_url(url.to_owned());
        let listo = self.0.esperar(INICIO_SESION, |v| {
            (v["method"] == "account/login/completed" && v["params"]["loginId"] == r["loginId"])
                .then(|| v["params"]["success"] == true)
        });
        if listo == Some(true) {
            return self.leer();
        }
        if listo.is_none() {
            let _ = self.pedir("account/login/cancel", json!({"loginId": r["loginId"]}));
        }
        Lectura::SinSesion
    }
}

fn de_codex(r: &Value, leida: i64) -> Cuota {
    let mut limites: Vec<Limite> = ["primary", "secondary"]
        .iter()
        .filter_map(|clave| {
            let v = &r[*clave];
            let uso = v["usedPercent"].as_f64()?;
            // La duración manda: no todos los planes tienen las mismas ventanas.
            let periodo = match v["windowDurationMins"].as_i64() {
                Some(..=720) => Periodo::Corto,
                Some(..=1_440) => Periodo::Diario,
                Some(..=10_080) => Periodo::Semanal,
                Some(_) => Periodo::Ciclo,
                None if *clave == "primary" => Periodo::Corto,
                None => Periodo::Semanal,
            };
            Some(Limite {
                periodo,
                consumido: Some(Consumido {
                    porcentaje: entero(uso),
                    reinicia: v["resetsAt"].as_i64().map(al_minuto),
                }),
            })
        })
        .collect();
    limites.sort_by_key(|l| l.periodo);
    Cuota {
        plan: mayuscula(r["planType"].as_str().unwrap_or("ChatGPT")),
        limites,
        leida,
    }
}

fn entero(uso: f64) -> u8 {
    uso.round().clamp(0.0, 100.0) as u8
}

/// A hora local y sin los segundos sueltos que a veces trae el reinicio.
fn al_minuto(segundos: i64) -> i64 {
    local((segundos + 30).div_euclid(60) * 60)
}

fn mayuscula(texto: &str) -> String {
    let mut letras = texto.chars();
    letras.next().map_or_else(String::new, |l| {
        l.to_uppercase().chain(letras).collect::<String>()
    })
}

// --- Programas ---

struct Programa {
    ruta: PathBuf,
    /// Un programa con ventanas no siempre hereda el PATH de la terminal.
    camino: std::ffi::OsString,
}

impl Programa {
    fn buscar(proveedor: Proveedor) -> Option<Self> {
        let nombre = match proveedor {
            Proveedor::Claude => "claude",
            Proveedor::Codex => "codex",
            _ => return None,
        };
        let mut carpetas: Vec<PathBuf> = env::var_os("PATH")
            .map(|p| env::split_paths(&p).collect())
            .unwrap_or_default();
        if let Some(casa) = env::home_dir() {
            carpetas.push(casa.join(".local/bin"));
            carpetas.push(casa.join(".npm-global/bin"));
        }
        if let Some(datos) = env::var_os("APPDATA") {
            carpetas.push(PathBuf::from(datos).join("npm"));
        }
        if cfg!(unix) {
            carpetas.extend(["/usr/local/bin", "/opt/homebrew/bin"].map(PathBuf::from));
        }
        // Nunca desde la carpeta actual: podría haber otro con el mismo nombre.
        carpetas.retain(|c| c.is_absolute());
        let ruta = en_carpetas(nombre, &carpetas)?;
        let camino = env::join_paths(&carpetas).ok()?;
        Some(Self { ruta, camino })
    }

    fn base(&self, argumentos: &[&str]) -> Command {
        let mut orden = Command::new(&self.ruta);
        orden
            .args(argumentos)
            .env("PATH", &self.camino)
            .current_dir(env::temp_dir());
        if env::var_os("APPIMAGE").is_some() {
            orden.env_remove("LD_LIBRARY_PATH").env_remove("PYTHONHOME");
        }
        orden
    }

    /// Sin ventana de consola.
    fn orden(&self, argumentos: &[&str]) -> Command {
        #[allow(unused_mut)]
        let mut orden = self.base(argumentos);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;
            orden.creation_flags(CREATE_NO_WINDOW);
        }
        orden
    }

    /// En una ventana propia: ahí se pega el código, si el navegador da uno.
    #[cfg(windows)]
    fn terminal(&self, argumentos: &[&str]) -> std::io::Result<Child> {
        use std::os::windows::process::CommandExt;
        use windows_sys::Win32::System::Threading::CREATE_NEW_CONSOLE;
        self.base(argumentos)
            .creation_flags(CREATE_NEW_CONSOLE)
            .spawn()
    }

    #[cfg(target_os = "macos")]
    fn terminal(&self, argumentos: &[&str]) -> std::io::Result<Child> {
        use std::os::unix::fs::PermissionsExt;
        // Terminal ejecuta los archivos `.command` sin pedir permisos aparte.
        let guion = env::temp_dir().join("lumequota-iniciar-sesion.command");
        let ruta = self.ruta.to_string_lossy().replace('\'', r"'\''");
        let texto = format!("#!/bin/sh\nexec '{ruta}' {}\n", argumentos.join(" "));
        std::fs::write(&guion, texto)?;
        std::fs::set_permissions(&guion, std::fs::Permissions::from_mode(0o700))?;
        Command::new("open").arg(guion).spawn()
    }

    #[cfg(target_os = "linux")]
    fn terminal(&self, argumentos: &[&str]) -> std::io::Result<Child> {
        let mut error = std::io::ErrorKind::NotFound.into();
        for (terminal, separador) in [
            ("x-terminal-emulator", "-e"),
            ("gnome-terminal", "--"),
            ("konsole", "-e"),
            ("xterm", "-e"),
        ] {
            let mut orden = Command::new(terminal);
            orden
                .arg(separador)
                .arg(&self.ruta)
                .args(argumentos)
                .env("PATH", &self.camino);
            match orden.spawn() {
                Ok(hijo) => return Ok(hijo),
                Err(e) => error = e,
            }
        }
        Err(error)
    }

    /// Hasta que haya sesión, se cierre la ventana o se agote el plazo.
    fn esperar_sesion(&self, mut ventana: Child) {
        let inicio = Instant::now();
        while inicio.elapsed() < INICIO_SESION {
            std::thread::sleep(Duration::from_secs(3));
            // Fuera de Windows, el lanzador termina antes que la terminal.
            let cerrada = matches!(ventana.try_wait(), Ok(Some(_)));
            if cfg!(windows) && cerrada {
                return;
            }
            let estado = self
                .orden(&["auth", "status"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
            if estado.is_ok_and(|e| e.success()) {
                return;
            }
        }
    }
}

fn en_carpetas(nombre: &str, carpetas: &[PathBuf]) -> Option<PathBuf> {
    let extensiones: &[&str] = if cfg!(windows) {
        &[".exe", ".cmd"]
    } else {
        &[""]
    };
    let candidatos = |c: &Path| {
        let c = c.to_owned();
        extensiones
            .iter()
            .map(move |e| c.join(format!("{nombre}{e}")))
    };
    carpetas
        .iter()
        .flat_map(|c| candidatos(c))
        .find(|r| r.is_file())
}

/// Conversación por líneas JSON con un programa.
struct Dialogo {
    hijo: Child,
    entrada: Option<ChildStdin>,
    lineas: Receiver<Value>,
    cerrado: bool,
}

impl Dialogo {
    fn abrir(mut orden: Command) -> Option<Self> {
        let mut hijo = orden
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let entrada = hijo.stdin.take();
        let salida = hijo.stdout.take()?;
        let (envio, lineas) = channel();
        std::thread::spawn(move || {
            for linea in BufReader::new(salida).lines().map_while(Result::ok) {
                if let Ok(v) = serde_json::from_str(&linea)
                    && envio.send(v).is_err()
                {
                    return;
                }
            }
        });
        Some(Self {
            hijo,
            entrada,
            lineas,
            cerrado: false,
        })
    }

    /// Si el programa ya se cerró, se nota al esperar su respuesta.
    fn enviar(&mut self, mensaje: &Value) {
        if let Some(entrada) = &mut self.entrada {
            let _ = entrada.write_all(format!("{mensaje}\n").as_bytes());
        }
    }

    fn esperar<T>(&mut self, plazo: Duration, busca: impl Fn(&Value) -> Option<T>) -> Option<T> {
        use std::sync::mpsc::RecvTimeoutError;
        let fin = Instant::now() + plazo;
        loop {
            match self
                .lineas
                .recv_timeout(fin.saturating_duration_since(Instant::now()))
            {
                Ok(v) => {
                    if let Some(hallado) = busca(&v) {
                        return Some(hallado);
                    }
                }
                Err(RecvTimeoutError::Timeout) => return None,
                Err(RecvTimeoutError::Disconnected) => {
                    self.cerrado = true;
                    return None;
                }
            }
        }
    }
}

impl Drop for Dialogo {
    /// Ambos programas terminan solos al cerrarles la entrada.
    fn drop(&mut self) {
        self.entrada = None;
        for _ in 0..50 {
            if !matches!(self.hijo.try_wait(), Ok(None)) {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let _ = self.hijo.kill();
        let _ = self.hijo.wait();
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn usos(l: &[Limite]) -> Vec<(Periodo, Option<u8>)> {
        l.iter()
            .map(|l| (l.periodo, l.consumido.map(|c| c.porcentaje)))
            .collect()
    }

    #[test]
    fn claude_da_las_dos_ventanas() {
        let r = json!({"subscription_type": "max", "rate_limits_available": true, "rate_limits": {
            "five_hour": {"utilization": 8, "utilization_precise": 7.1, "resets_at": "2026-12-30T22:59:59.7+00:00"},
            "seven_day": {"utilization": 23, "resets_at": null}
        }});
        let Lectura::Lista(c) = de_claude(&r, 5) else {
            panic!("sin límites");
        };
        assert_eq!((c.plan.as_str(), c.leida), ("Max", 5));
        assert_eq!(
            usos(&c.limites),
            [(Periodo::Corto, Some(7)), (Periodo::Semanal, Some(23))]
        );
        let once = instante("2026-12-30T23:00:00Z").unwrap();
        assert_eq!(c.limites[0].consumido.unwrap().reinicia, Some(local(once)));
        assert_eq!(c.limites[1].consumido.unwrap().reinicia, None);
    }

    #[test]
    fn claude_sin_sesion_no_es_un_fallo() {
        let r =
            json!({"subscription_type": null, "rate_limits_available": false, "rate_limits": null});
        assert_eq!(de_claude(&r, 0), Lectura::SinSesion);
        let r =
            json!({"subscription_type": "pro", "rate_limits_available": true, "rate_limits": null});
        assert_eq!(de_claude(&r, 0), Lectura::Fallo(FALLO));
    }

    #[test]
    fn codex_clasifica_por_la_duracion() {
        let ventana = |uso: u8, minutos: i64| json!({"usedPercent": uso, "windowDurationMins": minutos, "resetsAt": 1_798_700_000});
        let r = json!({"planType": "plus", "primary": ventana(12, 300), "secondary": ventana(40, 10_080)});
        let c = de_codex(&r, 0);
        assert_eq!(c.plan, "Plus");
        assert_eq!(
            usos(&c.limites),
            [(Periodo::Corto, Some(12)), (Periodo::Semanal, Some(40))]
        );
        // Un plan con una sola ventana semanal no llena el anillo.
        let r = json!({"planType": "free", "primary": ventana(140, 10_080), "secondary": null});
        assert_eq!(
            usos(&de_codex(&r, 0).limites),
            [(Periodo::Semanal, Some(100))]
        );
    }

    #[test]
    fn un_fallo_pasajero_conserva_lo_reciente() {
        let mut c = Cuotas::nuevas();
        let lista = |leida| {
            Lectura::Lista(Cuota {
                plan: "Max".into(),
                limites: Vec::new(),
                leida,
            })
        };
        assert!(c.empezar(Proveedor::Claude, 1_000, false));
        assert!(!c.empezar(Proveedor::Claude, 1_000, true));
        c.terminar(Proveedor::Claude, lista(1_000), 1_000);
        assert!(!c.empezar(Proveedor::Claude, 1_299, false));
        assert!(c.empezar(Proveedor::Claude, 1_300, false));
        c.terminar(Proveedor::Claude, Lectura::Fallo(FALLO), 1_300);
        assert_eq!(c.de(Proveedor::Claude), Some(&lista(1_000)));
        c.terminar(Proveedor::Claude, Lectura::Fallo(FALLO), 2_800);
        assert_eq!(c.de(Proveedor::Claude), Some(&Lectura::Fallo(FALLO)));
        assert!(!c.empezar(Proveedor::Cursor, 9_999, true));
    }

    /// Un programa falso que contesta como los de verdad.
    #[cfg(unix)]
    #[test]
    fn conversa_con_un_programa() {
        let mut orden = Command::new("sh");
        orden.args([
            "-c",
            r#"read a; echo ruido; echo '{"id":"x"}'; echo "{\"id\":\"y\",\"eco\":$a}"; read fin"#,
        ]);
        let mut d = Dialogo::abrir(orden).unwrap();
        d.enviar(&json!({"n": 1}));
        let eco = d.esperar(RESPUESTA, |v| (v["id"] == "y").then(|| v["eco"].clone()));
        assert_eq!(eco, Some(json!({"n": 1})));
        assert_eq!(d.esperar(Duration::from_millis(50), |_| Some(())), None);
        assert!(!d.cerrado);
    }
}
