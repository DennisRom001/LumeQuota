//! Uso real de Claude, sacado de los registros que Claude Code deja en el equipo.
//!
//! De cada línea solo interesan los tokens, el modelo, la fecha, la carpeta y el
//! título de la sesión. El texto de las conversaciones se salta y no se guarda;
//! las credenciales ni se abren, y nada de esto sale por la red.

use std::collections::hash_map::{DefaultHasher, Entry};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::hash::{Hash, Hasher};
use std::io::{self, BufRead, BufReader, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use memchr::memmem;
use serde::Deserialize;

use crate::datos::{Cache, Conexion, DIAS, Detalle, Modelo, Proyecto, Sesion, repartir};
use crate::estimacion::{Dia, dia, dia_local, local};
use crate::modelo::{Consumido, Limite, Periodo, Proveedor};
use crate::precios::{self, Costo, Tokens};

/// Sesiones recientes que se muestran de cada proyecto.
const RECIENTES: usize = 5;
/// Una búsqueda web cuesta 0,01 dólares.
const BUSQUEDA: u64 = 10_000_000;

#[derive(Deserialize)]
struct Linea {
    #[serde(rename = "type")]
    tipo: String,
    timestamp: Option<String>,
    cwd: Option<String>,
    #[serde(rename = "requestId")]
    peticion: Option<String>,
    #[serde(rename = "customTitle")]
    titulo: Option<String>,
    #[serde(rename = "quotaLimits")]
    cuota: Option<Cuota>,
    message: Option<Mensaje>,
}

/// Aviso que Claude Code anota al chocar con un límite.
#[derive(Deserialize)]
struct Cuota {
    status: Option<String>,
    #[serde(rename = "rateLimitType")]
    tipo: Option<String>,
    #[serde(rename = "resetsAt")]
    reinicia: Option<i64>,
}

#[derive(Deserialize)]
struct Mensaje {
    id: Option<String>,
    model: Option<String>,
    usage: Option<Consumo>,
}

#[derive(Deserialize)]
struct Consumo {
    input_tokens: Option<u64>,
    output_tokens: Option<u64>,
    cache_read_input_tokens: Option<u64>,
    cache_creation_input_tokens: Option<u64>,
    cache_creation: Option<Escritura>,
    speed: Option<String>,
    server_tool_use: Option<Servidor>,
}

#[derive(Deserialize)]
struct Escritura {
    ephemeral_1h_input_tokens: Option<u64>,
}

#[derive(Deserialize)]
struct Servidor {
    web_search_requests: Option<u64>,
}

/// Suma de respuestas con el mismo día, sesión y modelo.
#[derive(Debug, Clone, Copy, Default)]
struct Suma {
    recibidos: u64,
    lectura: u64,
    salida: u64,
    costo: Costo,
    con_precio: bool,
}

impl Suma {
    fn mas(&mut self, o: &Self) {
        self.recibidos += o.recibidos;
        self.lectura += o.lectura;
        self.salida += o.salida;
        self.costo.real += o.costo.real;
        self.costo.sin_cache += o.costo.sin_cache;
        self.con_precio |= o.con_precio;
    }

    fn tokens(&self) -> u64 {
        self.recibidos + self.salida
    }

    fn aciertos(&self) -> u8 {
        (self.lectura * 100 + self.recibidos / 2)
            .checked_div(self.recibidos)
            .unwrap_or(0) as u8
    }
}

#[derive(Debug, Default)]
struct Origen {
    /// Carpeta de `projects` que agrupa las sesiones de un proyecto.
    carpeta: String,
    ruta: Option<String>,
    titulo: Option<String>,
    /// Segundos desde 1970 de la última respuesta.
    ultima: i64,
}

type Clave = (Dia, String, String);

/// Recuerda hasta dónde leyó cada archivo: la siguiente vez solo lee lo nuevo.
#[derive(Debug)]
pub struct Lector {
    raiz: PathBuf,
    leidos: HashMap<PathBuf, u64>,
    /// Una respuesta ocupa varias líneas y puede repetirse en otra sesión.
    vistas: HashSet<u64>,
    sesiones: HashMap<String, Origen>,
    sumas: HashMap<Clave, Suma>,
    /// Cuándo se reinicia cada límite agotado: 5 horas y semanal.
    agotados: [Option<i64>; 2],
}

/// Carpeta de registros de Claude Code.
pub fn carpeta() -> Option<PathBuf> {
    let base = std::env::var_os("CLAUDE_CONFIG_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| Some(std::env::home_dir()?.join(".claude")))?;
    Some(base.join("projects"))
}

pub fn ahora() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

impl Lector {
    pub fn nuevo(raiz: PathBuf) -> Self {
        Self {
            raiz,
            leidos: HashMap::new(),
            vistas: HashSet::new(),
            sesiones: HashMap::new(),
            sumas: HashMap::new(),
            agotados: [None; 2],
        }
    }

    /// Lee lo nuevo y resume los últimos 30 días. `None` si no hay registros.
    pub fn leer(&mut self, ahora: i64) -> Option<Detalle> {
        let hoy = dia_local(ahora);
        let desde = hoy - DIAS as Dia + 1;
        // Un día de margen por la diferencia horaria.
        let limite = ahora - (DIAS as i64 + 1) * 86_400;
        let mut archivos = Vec::new();
        buscar(&self.raiz, limite, &mut archivos);
        // Lo más antiguo primero: una respuesta copiada cuenta en su sesión original.
        archivos.sort();
        for (_, ruta, largo) in archivos {
            let inicio = self.leidos.get(&ruta).copied().unwrap_or(0);
            if largo == inicio {
                continue;
            }
            // Si encogió, se reescribió: se relee, y lo ya visto no se repite.
            let inicio = if largo < inicio { 0 } else { inicio };
            if let Ok(fin) = self.archivo(&ruta, inicio, desde) {
                self.leidos.insert(ruta, fin);
            }
        }
        self.sumas.retain(|(d, _, _), _| *d >= desde);
        if self.leidos.is_empty() {
            return None;
        }
        Some(self.resumir(hoy, ahora))
    }

    /// Procesa las líneas completas desde `inicio` y devuelve dónde se quedó.
    fn archivo(&mut self, ruta: &Path, inicio: u64, desde: Dia) -> io::Result<u64> {
        let Some((carpeta, sesion)) = self.origen(ruta) else {
            return Ok(inicio);
        };
        let respuesta = memmem::Finder::new(r#""type":"assistant""#);
        let titulo = memmem::Finder::new(r#""type":"custom-title""#);
        let mut archivo = File::open(ruta)?;
        archivo.seek(SeekFrom::Start(inicio))?;
        let mut lector = BufReader::with_capacity(64 * 1024, archivo);
        let mut fin = inicio;
        let mut bytes = Vec::new();
        loop {
            bytes.clear();
            let n = lector.read_until(b'\n', &mut bytes)?;
            // La última línea puede estar a medio escribir: queda para después.
            if n == 0 || bytes.last() != Some(&b'\n') {
                return Ok(fin);
            }
            fin += n as u64;
            if respuesta.find(&bytes).is_none() && titulo.find(&bytes).is_none() {
                continue;
            }
            if let Ok(linea) = serde_json::from_slice::<Linea>(&bytes) {
                self.linea(linea, &carpeta, &sesion, desde);
            }
        }
    }

    /// `<carpeta>/<sesión>.jsonl`; los subagentes van en `<carpeta>/<sesión>/…`.
    fn origen(&self, ruta: &Path) -> Option<(String, String)> {
        let mut partes = ruta.strip_prefix(&self.raiz).ok()?.iter();
        let carpeta = partes.next()?.to_string_lossy().into_owned();
        let sesion = partes.next()?.to_string_lossy();
        let sesion = sesion.strip_suffix(".jsonl").unwrap_or(&sesion).to_owned();
        Some((carpeta, sesion))
    }

    fn linea(&mut self, l: Linea, carpeta: &str, sesion: &str, desde: Dia) {
        let origen = match self.sesiones.entry(sesion.to_owned()) {
            Entry::Occupied(e) => e.into_mut(),
            Entry::Vacant(e) => e.insert(Origen {
                carpeta: carpeta.to_owned(),
                ..Origen::default()
            }),
        };
        if l.tipo == "custom-title" {
            origen.titulo = l.titulo.filter(|t| !t.trim().is_empty());
            return;
        }
        if l.tipo != "assistant" {
            return;
        }
        if let Some(Cuota {
            status: Some(estado),
            tipo: Some(tipo),
            reinicia,
        }) = l.cuota
            && estado == "rejected"
        {
            match tipo.as_str() {
                "five_hour" => self.agotados[0] = self.agotados[0].max(reinicia),
                "seven_day" => self.agotados[1] = self.agotados[1].max(reinicia),
                _ => {}
            }
        }
        // Una sesión puede cambiar de carpeta: vale la que da nombre al proyecto.
        if let Some(cwd) = l.cwd {
            let coincide = codificar(&cwd) == carpeta;
            if coincide || origen.ruta.is_none() {
                origen.ruta = Some(cwd);
            }
        }
        let Some(segundos) = l.timestamp.as_deref().and_then(instante) else {
            return;
        };
        let Some(Mensaje {
            id,
            model: Some(modelo),
            usage: Some(uso),
        }) = l.message
        else {
            return;
        };
        if modelo.starts_with('<') {
            return; // Mensaje generado en el equipo, sin modelo.
        }
        let dia = dia_local(segundos);
        if dia < desde {
            return;
        }
        if let Some(id) = id {
            let mut h = DefaultHasher::new();
            (id, l.peticion).hash(&mut h);
            if !self.vistas.insert(h.finish()) {
                return;
            }
        }
        origen.ultima = origen.ultima.max(segundos);
        let suma = uso.suma(&modelo);
        self.sumas
            .entry((dia, sesion.to_owned(), modelo))
            .or_default()
            .mas(&suma);
    }

    fn resumir(&self, hoy: Dia, ahora: i64) -> Detalle {
        let mut total = Suma::default();
        let mut semana = Suma::default();
        let mut dias = [0; DIAS];
        let mut modelos: HashMap<&str, Suma> = HashMap::new();
        let mut proyectos: HashMap<&str, Grupo> = HashMap::new();
        for ((dia, sesion, modelo), s) in &self.sumas {
            let Some(origen) = self.sesiones.get(sesion) else {
                continue;
            };
            // Un registro con fecha futura cuenta como de hoy.
            let hace = (hoy - dia).clamp(0, DIAS as Dia - 1) as usize;
            total.mas(s);
            if hace < 7 {
                semana.mas(s);
            }
            dias[DIAS - 1 - hace] += s.costo.real;
            modelos.entry(modelo).or_default().mas(s);
            let g = proyectos.entry(&origen.carpeta).or_default();
            g.suma.mas(s);
            if hace == 0 {
                g.hoy += s.costo.real;
            }
            g.modelos.entry(modelo).or_default().mas(s);
            g.sesiones.entry(sesion).or_default().mas(s);
        }

        // Mismo total en todas las tarjetas, sin centavos sueltos del redondeo.
        let real = centavos(total.costo.real);
        let diario = repartir(real, &dias);
        let modelos = ordenar(modelos);
        let costos: Vec<u64> = modelos.iter().map(|(_, s)| s.costo.real).collect();
        let modelos = modelos
            .iter()
            .zip(repartir(real, &costos))
            .map(|((m, s), costo)| Modelo {
                nombre: precios::nombre(m),
                entrada: s.recibidos,
                salida: s.salida,
                costo: s.con_precio.then_some(costo),
            })
            .collect();

        let mut grupos: Vec<_> = proyectos.into_iter().collect();
        grupos.sort_by(|a, b| a.0.cmp(b.0));
        let costos: Vec<u64> = grupos.iter().map(|(_, g)| g.suma.costo.real).collect();
        let de_hoy: Vec<u64> = grupos.iter().map(|(_, g)| g.hoy).collect();
        let proyectos = grupos
            .into_iter()
            .zip(repartir(real, &costos))
            .zip(repartir(diario[DIAS - 1], &de_hoy))
            .map(|(((carpeta, g), costo), hoy)| self.proyecto(carpeta, g, costo, hoy, ahora))
            .collect();

        Detalle {
            proveedor: Proveedor::Claude,
            conexion: Conexion::Local,
            limites: self.limites(ahora),
            diario,
            cache: (total.recibidos > 0).then(|| Cache {
                real,
                sin: centavos(total.costo.sin_cache),
                aciertos: total.aciertos(),
                aciertos_7d: semana.aciertos(),
            }),
            modelos,
            proyectos,
        }
    }

    /// Los registros no dicen el porcentaje en curso; solo cuándo se agotó.
    fn limites(&self, ahora: i64) -> Vec<Limite> {
        [Periodo::Corto, Periodo::Semanal]
            .into_iter()
            .zip(self.agotados)
            .map(|(periodo, agotado)| Limite {
                periodo,
                consumido: agotado.filter(|r| *r > ahora).map(|r| Consumido {
                    porcentaje: 100,
                    reinicia: local(r),
                }),
            })
            .collect()
    }

    fn proyecto(&self, carpeta: &str, g: Grupo<'_>, costo: u32, hoy: u32, ahora: i64) -> Proyecto {
        let mut sesiones: Vec<(&Origen, Suma)> = g
            .sesiones
            .iter()
            .filter_map(|(id, s)| Some((self.sesiones.get(*id)?, *s)))
            .collect();
        sesiones.sort_by_key(|(o, _)| std::cmp::Reverse(o.ultima));
        // La carpeta codificada solo se muestra si ninguna línea trae la ruta.
        let ruta = sesiones
            .iter()
            .filter_map(|(o, _)| o.ruta.as_deref())
            .find(|r| codificar(r) == carpeta)
            .or_else(|| sesiones.iter().find_map(|(o, _)| o.ruta.as_deref()))
            .unwrap_or(carpeta);
        let nombre = ruta
            .rsplit(['/', '\\'])
            .find(|p| !p.is_empty())
            .unwrap_or(ruta);
        Proyecto {
            nombre: nombre.to_owned(),
            ruta: abreviar_casa(ruta),
            sesiones: sesiones.len() as u32,
            tokens: g.suma.tokens(),
            cache: g.suma.aciertos(),
            modelo: ordenar(g.modelos)
                .first()
                .map_or_else(String::new, |(m, _)| precios::nombre(m)),
            costo,
            hoy,
            recientes: sesiones
                .iter()
                .take(RECIENTES)
                .map(|(o, s)| Sesion {
                    titulo: o.titulo.clone().unwrap_or_else(|| "Sin título".into()),
                    hace_min: ((ahora - o.ultima).max(0) / 60) as u32,
                    tokens: s.tokens(),
                    costo: centavos(s.costo.real),
                })
                .collect(),
        }
    }
}

#[derive(Default)]
struct Grupo<'a> {
    suma: Suma,
    hoy: u64,
    modelos: HashMap<&'a str, Suma>,
    sesiones: HashMap<&'a str, Suma>,
}

impl Consumo {
    fn suma(&self, modelo: &str) -> Suma {
        let escritura = self.cache_creation_input_tokens.unwrap_or(0);
        let hora = self
            .cache_creation
            .as_ref()
            .and_then(|c| c.ephemeral_1h_input_tokens)
            .unwrap_or(0)
            .min(escritura);
        let tokens = Tokens {
            entrada: self.input_tokens.unwrap_or(0),
            lectura: self.cache_read_input_tokens.unwrap_or(0),
            escritura_5m: escritura - hora,
            escritura_1h: hora,
            salida: self.output_tokens.unwrap_or(0),
        };
        let costo = precios::costo(modelo, &tokens, self.speed.as_deref() == Some("fast"));
        let busquedas = self
            .server_tool_use
            .as_ref()
            .and_then(|s| s.web_search_requests)
            .unwrap_or(0)
            * BUSQUEDA;
        Suma {
            recibidos: tokens.recibidos(),
            lectura: tokens.lectura,
            salida: tokens.salida,
            con_precio: costo.is_some(),
            costo: costo.map_or_else(Costo::default, |c| Costo {
                real: c.real + busquedas,
                sin_cache: c.sin_cache + busquedas,
            }),
        }
    }
}

/// De mayor a menor costo; a igual costo, más tokens y luego por nombre.
fn ordenar(modelos: HashMap<&str, Suma>) -> Vec<(&str, Suma)> {
    let mut lista: Vec<_> = modelos.into_iter().collect();
    lista.sort_by_key(|(m, s)| (std::cmp::Reverse((s.costo.real, s.tokens())), *m));
    lista
}

fn centavos(milmillonesimas: u64) -> u32 {
    u32::try_from((milmillonesimas + 5_000_000) / 10_000_000).unwrap_or(u32::MAX)
}

/// Registros `.jsonl` modificados después de `limite`: fecha, ruta y tamaño.
fn buscar(carpeta: &Path, limite: i64, lista: &mut Vec<(i64, PathBuf, u64)>) {
    let Ok(entradas) = fs::read_dir(carpeta) else {
        return;
    };
    for entrada in entradas.flatten() {
        let Ok(tipo) = entrada.file_type() else {
            continue;
        };
        let ruta = entrada.path();
        if tipo.is_dir() {
            buscar(&ruta, limite, lista);
        } else if tipo.is_file() && ruta.extension().is_some_and(|e| e == "jsonl") {
            // Con el archivo abierto en otro programa, Windows retrasa los datos
            // de la carpeta; los del propio archivo están al día.
            let Ok(datos) = fs::metadata(&ruta) else {
                continue;
            };
            let fecha = datos
                .modified()
                .ok()
                .and_then(|m| m.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_secs() as i64);
            if fecha >= limite {
                lista.push((fecha, ruta, datos.len()));
            }
        }
    }
}

/// Así nombra Claude Code la carpeta de cada proyecto.
fn codificar(ruta: &str) -> String {
    ruta.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

fn abreviar_casa(ruta: &str) -> String {
    let casa = std::env::home_dir();
    match casa.as_deref().and_then(Path::to_str) {
        Some(casa) if !casa.is_empty() => match ruta.strip_prefix(casa) {
            Some(resto) if resto.is_empty() || resto.starts_with(['/', '\\']) => {
                format!("~{resto}")
            }
            _ => ruta.to_owned(),
        },
        _ => ruta.to_owned(),
    }
}

/// `2026-12-29T14:05:09.123Z` en segundos desde 1970.
fn instante(texto: &str) -> Option<i64> {
    let numero = |r: std::ops::Range<usize>| texto.get(r)?.parse::<i64>().ok();
    let (ano, mes, d) = (numero(0..4)?, numero(5..7)?, numero(8..10)?);
    let (h, m, s) = (numero(11..13)?, numero(14..16)?, numero(17..19)?);
    if !texto.ends_with('Z') || !(1..=12).contains(&mes) || !(1..=31).contains(&d) {
        return None;
    }
    Some(dia(ano, mes, d) * 86_400 + h * 3_600 + m * 60 + s)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::io::Write;
    use std::sync::atomic::{AtomicU32, Ordering};

    const AHORA: &str = "2026-12-29T15:00:00.000Z";

    struct Carpeta(PathBuf);

    impl Carpeta {
        fn nueva() -> Self {
            static N: AtomicU32 = AtomicU32::new(0);
            let n = N.fetch_add(1, Ordering::Relaxed);
            let ruta = std::env::temp_dir().join(format!("lq-{}-{n}", std::process::id()));
            let _ = fs::remove_dir_all(&ruta);
            fs::create_dir_all(&ruta).unwrap();
            Self(ruta)
        }

        fn anadir(&self, archivo: &str, texto: &str) {
            let ruta = self.0.join(archivo);
            fs::create_dir_all(ruta.parent().unwrap()).unwrap();
            let mut f = File::options()
                .create(true)
                .append(true)
                .open(ruta)
                .unwrap();
            f.write_all(texto.as_bytes()).unwrap();
        }
    }

    impl Drop for Carpeta {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn respuesta(id: &str, fecha: &str, modelo: &str, salida: u64) -> String {
        format!(
            r#"{{"type":"assistant","timestamp":"{fecha}","cwd":"/x/tienda","requestId":"r{id}","message":{{"id":"{id}","model":"{modelo}","content":[{{"type":"text","text":"privado"}}],"usage":{{"input_tokens":1000,"cache_read_input_tokens":8000,"cache_creation_input_tokens":1000,"cache_creation":{{"ephemeral_5m_input_tokens":0,"ephemeral_1h_input_tokens":1000}},"output_tokens":{salida},"speed":"standard"}}}}}}"#
        ) + "\n"
    }

    fn leer(l: &mut Lector) -> Detalle {
        // Las fechas de los archivos son las de hoy; las de las líneas, fijas.
        l.leer(instante(AHORA).unwrap()).unwrap()
    }

    #[test]
    fn suma_una_vez_cada_respuesta_y_cuadra_en_todas_las_tarjetas() {
        let c = Carpeta::nueva();
        let a = respuesta("a", "2026-12-29T14:00:00.000Z", "claude-opus-5-6", 100_000);
        c.anadir("-x-tienda/s1.jsonl", &format!("{a}{a}"));
        c.anadir(
            "-x-tienda/s1.jsonl",
            "{\"type\":\"custom-title\",\"customTitle\":\"Carrito\",\"sessionId\":\"s1\"}\n",
        );
        c.anadir(
            "-x-tienda/s1/subagents/agent-1.jsonl",
            &respuesta("b", "2026-12-28T14:00:00.000Z", "claude-haiku-5-5", 100_000),
        );
        // Copia de otra sesión, un modelo sin precio y una línea rota.
        let raro = respuesta("c", "2026-12-20T14:00:00.000Z", "claude-nuevo-7", 50);
        c.anadir("-x-otra/s2.jsonl", &format!("{a}{raro}no es json\n"));
        let d = leer(&mut Lector::nuevo(c.0.clone()));

        // Opus: 4000 + 1600 + 8000 µ$ de entrada y 2 $ de salida. Haiku: 0,05 $.
        assert_eq!(d.total(DIAS), 206);
        assert_eq!(d.hoy(), 201);
        assert_eq!(d.modelos[0].nombre, "Opus 5.6");
        let nuevo = d.modelos.iter().find(|m| m.nombre == "Nuevo 7").unwrap();
        assert_eq!((nuevo.costo, nuevo.entrada), (None, 10_000));
        assert_eq!(
            d.modelos.iter().filter_map(|m| m.costo).sum::<u32>(),
            d.total(DIAS)
        );
        assert_eq!(
            d.proyectos.iter().map(|p| p.costo).sum::<u32>(),
            d.total(DIAS)
        );
        assert_eq!(d.proyectos.iter().map(|p| p.hoy).sum::<u32>(), d.hoy());
        let tokens: u64 = d.proyectos.iter().map(|p| p.tokens).sum();
        assert_eq!(tokens, d.tokens());
        assert_eq!(d.cache.unwrap().aciertos, 80);
    }

    #[test]
    fn un_limite_agotado_se_ve_hasta_que_se_reinicia() {
        let c = Carpeta::nueva();
        let ahora = instante(AHORA).unwrap();
        let aviso = |estado: &str, tipo: &str, reinicia: i64| {
            format!(
                r#"{{"type":"assistant","quotaLimits":{{"status":"{estado}","resetsAt":{reinicia},"rateLimitType":"{tipo}"}},"message":{{"model":"<synthetic>"}}}}"#
            ) + "\n"
        };
        c.anadir(
            "-x-tienda/s1.jsonl",
            &aviso("allowed", "seven_day", ahora + 60),
        );
        let mut l = Lector::nuevo(c.0.clone());
        let porcentajes = |d: Detalle| -> Vec<_> {
            let uso = |l: Limite| l.consumido.map(|c| c.porcentaje);
            d.limites.into_iter().map(uso).collect()
        };
        assert_eq!(porcentajes(leer(&mut l)), [None, None]);
        c.anadir(
            "-x-tienda/s1.jsonl",
            &aviso("rejected", "five_hour", ahora + 60),
        );
        assert_eq!(porcentajes(leer(&mut l)), [Some(100), None]);
        assert_eq!(porcentajes(l.leer(ahora + 60).unwrap()), [None, None]);
    }

    #[test]
    fn el_subagente_cuenta_en_su_sesion_y_el_titulo_se_lee() {
        let c = Carpeta::nueva();
        c.anadir(
            "-x-tienda/s1.jsonl",
            &respuesta("a", "2026-12-29T14:00:00.000Z", "claude-opus-5-6", 10),
        );
        c.anadir(
            "-x-tienda/s1.jsonl",
            "{\"type\":\"custom-title\",\"customTitle\":\"Carrito\"}\n",
        );
        c.anadir(
            "-x-tienda/s1/subagents/agent-1.jsonl",
            &respuesta("b", "2026-12-29T14:30:00.000Z", "claude-opus-5-6", 10),
        );
        let d = leer(&mut Lector::nuevo(c.0.clone()));
        let p = &d.proyectos[0];
        assert_eq!(
            (p.nombre.as_str(), p.ruta.as_str()),
            ("tienda", "/x/tienda")
        );
        assert_eq!((p.sesiones, p.recientes.len()), (1, 1));
        assert_eq!(p.recientes[0].titulo, "Carrito");
        assert_eq!(p.recientes[0].hace_min, 30);
        // Nada del texto de la conversación llega a lo que se muestra.
        assert!(!format!("{d:?}").contains("privado"));
    }

    #[test]
    fn la_segunda_lectura_solo_suma_lo_nuevo() {
        let c = Carpeta::nueva();
        let linea = |id| respuesta(id, "2026-12-29T14:00:00.000Z", "claude-opus-5-6", 50_000);
        c.anadir("-x-tienda/s1.jsonl", &linea("a"));
        let mut l = Lector::nuevo(c.0.clone());
        let uno = leer(&mut l).total(DIAS);
        assert_eq!(leer(&mut l).total(DIAS), uno);
        // Una línea a medio escribir espera a estar completa.
        let b = linea("b");
        let (inicio, fin) = b.split_at(80);
        c.anadir("-x-tienda/s1.jsonl", inicio);
        assert_eq!(leer(&mut l).total(DIAS), uno);
        c.anadir("-x-tienda/s1.jsonl", fin);
        assert_eq!(leer(&mut l).tokens(), 120_000);
        // Reescrito más corto: no se cuenta dos veces.
        fs::write(c.0.join("-x-tienda/s1.jsonl"), linea("a")).unwrap();
        assert_eq!(leer(&mut l).tokens(), 120_000);
    }

    #[test]
    fn lo_anterior_a_30_dias_no_cuenta() {
        let c = Carpeta::nueva();
        c.anadir(
            "-x-tienda/s1.jsonl",
            &respuesta("a", "2026-11-20T14:00:00.000Z", "claude-opus-5-6", 50_000),
        );
        let d = leer(&mut Lector::nuevo(c.0.clone()));
        assert_eq!((d.total(DIAS), d.proyectos.len()), (0, 0));
        assert_eq!(d.diario.len(), DIAS);
    }

    #[test]
    fn sin_carpeta_no_hay_datos() {
        let mut l = Lector::nuevo("/no/existe".into());
        assert!(l.leer(ahora()).is_none());
    }

    #[test]
    fn las_fechas_se_interpretan_en_utc() {
        assert_eq!(instante("1970-01-02T00:00:01.000Z"), Some(86_401));
        assert_eq!(instante(AHORA), Some(1_798_556_400));
        assert_eq!(instante("ayer"), None);
    }
}
