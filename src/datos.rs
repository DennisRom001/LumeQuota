//! Gasto, modelos y proyectos de cada proveedor. Sin dependencias de la interfaz.

use crate::modelo::{Limite, Proveedor, duracion};

pub const DIAS: usize = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Conexion {
    EnVivo,
    /// Leído de los registros del equipo.
    Local,
    SesionCaducada,
    SinSesion,
    Manual,
    Leyendo,
    SinRegistros,
    NoDisponible,
}

impl Conexion {
    pub fn texto(self) -> &'static str {
        match self {
            Self::EnVivo => "En vivo",
            Self::Local => "Registros locales",
            Self::SesionCaducada => "Local — Sesión caducada",
            Self::SinSesion => "Sin sesión",
            Self::Manual => "Estimación manual",
            Self::Leyendo => "Leyendo registros…",
            Self::SinRegistros => "Sin registros de Claude Code",
            Self::NoDisponible => "Todavía no disponible",
        }
    }
}

/// Todos los importes van en centavos, para que las sumas sean exactas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Modelo {
    pub nombre: String,
    pub entrada: u64,
    pub salida: u64,
    /// `None` si no se conoce el precio del modelo.
    pub costo: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sesion {
    pub titulo: String,
    pub hace_min: u32,
    pub tokens: u64,
    pub costo: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proyecto {
    pub nombre: String,
    pub ruta: String,
    pub sesiones: u32,
    pub tokens: u64,
    pub cache: u8,
    pub modelo: String,
    pub costo: u32,
    pub hoy: u32,
    pub recientes: Vec<Sesion>,
}

impl Proyecto {
    pub fn hace_min(&self) -> u32 {
        self.recientes.iter().map(|s| s.hace_min).min().unwrap_or(0)
    }
}

/// Gasto de 30 días con la caché y sin ella.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cache {
    pub real: u32,
    pub sin: u32,
    /// Porcentaje de aciertos con el que se gastó `real`.
    pub aciertos: u8,
    pub aciertos_7d: u8,
}

impl Cache {
    /// Supone que el ahorro crece en proporción a los aciertos.
    pub fn costo(&self, aciertos: u8) -> u32 {
        if aciertos == self.aciertos {
            return self.real;
        }
        if self.aciertos == 0 {
            return self.sin;
        }
        let ahorro = (i64::from(self.sin) - i64::from(self.real)) * i64::from(aciertos.min(100))
            / i64::from(self.aciertos);
        (i64::from(self.sin) - ahorro).clamp(0, u32::MAX.into()) as u32
    }

    pub fn ahorro(&self) -> u32 {
        self.sin.saturating_sub(self.real)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detalle {
    pub proveedor: Proveedor,
    pub conexion: Conexion,
    pub limites: Vec<Limite>,
    /// Gasto de cada día; el último es hoy.
    pub diario: Vec<u32>,
    pub cache: Option<Cache>,
    pub modelos: Vec<Modelo>,
    pub proyectos: Vec<Proyecto>,
}

impl Detalle {
    pub fn hoy(&self) -> u32 {
        self.diario.last().copied().unwrap_or(0)
    }

    pub fn ultimos(&self, dias: usize) -> &[u32] {
        &self.diario[self.diario.len().saturating_sub(dias)..]
    }

    pub fn total(&self, dias: usize) -> u32 {
        self.ultimos(dias).iter().sum()
    }

    pub fn tokens(&self) -> u64 {
        self.modelos.iter().map(|m| m.entrada + m.salida).sum()
    }
}

/// Reparte 100 puntos en proporción a cada parte.
pub fn porcentajes(partes: &[u32]) -> Vec<u32> {
    let partes: Vec<u64> = partes.iter().map(|p| (*p).into()).collect();
    repartir(100, &partes)
}

/// Reparte `total` en proporción, sin que el redondeo cambie la suma.
pub fn repartir(total: u32, partes: &[u64]) -> Vec<u32> {
    let suma: u128 = partes.iter().map(|p| u128::from(*p)).sum();
    if suma == 0 {
        return vec![0; partes.len()];
    }
    let exacto = |p: &u64| u128::from(*p) * u128::from(total);
    let mut enteros: Vec<u32> = partes.iter().map(|p| (exacto(p) / suma) as u32).collect();
    let mut orden: Vec<usize> = (0..partes.len()).collect();
    orden.sort_by_key(|i| std::cmp::Reverse(exacto(&partes[*i]) % suma));
    let faltan = (total - enteros.iter().sum::<u32>()) as usize;
    for i in orden.into_iter().take(faltan) {
        enteros[i] += 1;
    }
    enteros
}

pub fn dinero(centavos: u32) -> String {
    format!("${}.{:02}", centavos / 100, centavos % 100)
}

pub fn abreviar(tokens: u64) -> String {
    let (valor, unidad) = match tokens {
        0..1_000 => return tokens.to_string(),
        1_000..999_950 => (tokens as f64 / 1e3, "k"),
        _ => (tokens as f64 / 1e6, "M"),
    };
    let cifra = format!("{valor:.1}");
    format!("{} {unidad}", cifra.trim_end_matches(".0"))
}

pub fn hace(minutos: u32) -> String {
    if minutos == 0 {
        "ahora".into()
    } else {
        format!("hace {}", duracion(minutos))
    }
}

/// Lo que se sabe sin leer nada: solo la estimación manual de Cursor.
pub fn vacios() -> Vec<Detalle> {
    let conexion = |proveedor| match proveedor {
        Proveedor::Claude => Conexion::Leyendo,
        Proveedor::Cursor => Conexion::Manual,
        Proveedor::Codex | Proveedor::Gemini => Conexion::NoDisponible,
    };
    Proveedor::TODOS.map(|v| vacio(v, conexion(v))).into()
}

/// Datos inventados y fijos, para pruebas y capturas.
pub fn ejemplo() -> Vec<Detalle> {
    vec![
        claude(),
        codex(),
        vacio(Proveedor::Gemini, Conexion::SinSesion),
        vacio(Proveedor::Cursor, Conexion::Manual),
    ]
}

pub fn vacio(proveedor: Proveedor, conexion: Conexion) -> Detalle {
    Detalle {
        proveedor,
        conexion,
        limites: Vec::new(),
        diario: Vec::new(),
        cache: None,
        modelos: Vec::new(),
        proyectos: Vec::new(),
    }
}

fn sesion(titulo: &str, hace_min: u32, tokens: u64, costo: u32) -> Sesion {
    Sesion {
        titulo: titulo.into(),
        hace_min,
        tokens,
        costo,
    }
}

fn claude() -> Detalle {
    Detalle {
        proveedor: Proveedor::Claude,
        conexion: Conexion::EnVivo,
        limites: Vec::new(),
        diario: vec![
            210, 340, 280, 90, 60, 410, 520, 380, 460, 300, 120, 80, 440, 610, 490, 530, 370, 150,
            110, 480, 560, 620, 450, 390, 170, 130, 580, 640, 710, 520,
        ],
        cache: Some(Cache {
            real: 11_200,
            sin: 29_200,
            aciertos: 80,
            aciertos_7d: 80,
        }),
        modelos: vec![
            Modelo {
                nombre: "Opus".into(),
                entrada: 38_400_000,
                salida: 1_120_000,
                costo: Some(7_840),
            },
            Modelo {
                nombre: "Sonnet".into(),
                entrada: 21_700_000,
                salida: 860_000,
                costo: Some(3_360),
            },
        ],
        proyectos: vec![
            Proyecto {
                nombre: "tienda-web".into(),
                ruta: "~/proyectos/tienda-web".into(),
                sesiones: 42,
                tokens: 39_580_000,
                cache: 84,
                modelo: "Opus".into(),
                costo: 7_150,
                hoy: 390,
                recientes: vec![
                    sesion(
                        "Corregir el total del carrito con descuentos",
                        4,
                        1_240_000,
                        260,
                    ),
                    sesion("Añadir pruebas al proceso de pago", 95, 610_000, 130),
                    sesion("Ordenar los estilos de la portada", 1_560, 420_000, 88),
                ],
            },
            Proyecto {
                nombre: "api-inventario".into(),
                ruta: "~/proyectos/api-inventario".into(),
                sesiones: 19,
                tokens: 22_500_000,
                cache: 72,
                modelo: "Sonnet".into(),
                costo: 4_050,
                hoy: 130,
                recientes: vec![
                    sesion("Paginar el listado de productos", 210, 730_000, 130),
                    sesion(
                        "Revisar los índices de la base de datos",
                        2_980,
                        510_000,
                        92,
                    ),
                ],
            },
        ],
    }
}

fn codex() -> Detalle {
    Detalle {
        proveedor: Proveedor::Codex,
        conexion: Conexion::SesionCaducada,
        limites: Vec::new(),
        diario: vec![
            150, 180, 220, 40, 30, 260, 240, 190, 210, 280, 50, 20, 230, 310, 270, 250, 200, 60,
            40, 290, 320, 260, 240, 300, 70, 30, 310, 340, 380, 230,
        ],
        cache: Some(Cache {
            real: 6_000,
            sin: 11_400,
            aciertos: 60,
            aciertos_7d: 60,
        }),
        modelos: vec![Modelo {
            nombre: "GPT Codex".into(),
            entrada: 27_300_000,
            salida: 940_000,
            costo: Some(6_000),
        }],
        proyectos: vec![
            Proyecto {
                nombre: "panel-ventas".into(),
                ruta: "~/proyectos/panel-ventas".into(),
                sesiones: 27,
                tokens: 18_900_000,
                cache: 63,
                modelo: "GPT Codex".into(),
                costo: 4_020,
                hoy: 230,
                recientes: vec![
                    sesion("Exportar el informe mensual a CSV", 38, 880_000, 187),
                    sesion("Acelerar la carga de los gráficos", 1_490, 640_000, 136),
                ],
            },
            Proyecto {
                nombre: "guiones".into(),
                ruta: "~/proyectos/guiones".into(),
                sesiones: 11,
                tokens: 9_340_000,
                cache: 54,
                modelo: "GPT Codex".into(),
                costo: 1_980,
                hoy: 0,
                recientes: vec![sesion(
                    "Limpiar copias de seguridad antiguas",
                    4_400,
                    390_000,
                    83,
                )],
            },
        ],
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn los_totales_de_ejemplo_cuadran_en_todas_las_tarjetas() {
        for d in ejemplo().into_iter().filter(|d| !d.diario.is_empty()) {
            assert_eq!(d.diario.len(), DIAS);
            let total = d.total(DIAS);
            assert_eq!(d.modelos.iter().filter_map(|m| m.costo).sum::<u32>(), total);
            assert_eq!(d.proyectos.iter().map(|p| p.costo).sum::<u32>(), total);
            assert_eq!(d.proyectos.iter().map(|p| p.hoy).sum::<u32>(), d.hoy());
            assert_eq!(
                d.proyectos.iter().map(|p| p.tokens).sum::<u64>(),
                d.tokens()
            );
            let cache = d.cache.unwrap();
            assert_eq!(cache.costo(cache.aciertos), total);
        }
    }

    #[test]
    fn mas_aciertos_nunca_cuestan_mas() {
        let c = Cache {
            real: 750,
            sin: 1_200,
            aciertos: 50,
            aciertos_7d: 50,
        };
        assert_eq!((c.costo(0), c.costo(50), c.costo(100)), (1_200, 750, 300));
        assert_eq!(c.ahorro(), 450);
        assert!((0..100).all(|a| c.costo(a + 1) <= c.costo(a)));
    }

    #[test]
    fn sin_aciertos_no_se_simula_ahorro() {
        let c = Cache {
            real: 1_300,
            sin: 1_200,
            aciertos: 0,
            aciertos_7d: 0,
        };
        assert_eq!((c.costo(0), c.costo(90), c.ahorro()), (1_300, 1_200, 0));
    }

    #[test]
    fn los_porcentajes_suman_cien() {
        assert_eq!(porcentajes(&[1, 1, 1]).iter().sum::<u32>(), 100);
        assert_eq!(porcentajes(&[11_200, 6_000]), [65, 35]);
        assert_eq!(porcentajes(&[5]), [100]);
        assert_eq!(porcentajes(&[0, 0]), [0, 0]);
    }

    #[test]
    fn los_formatos_son_cortos() {
        assert_eq!(dinero(11_205), "$112.05");
        assert_eq!(abreviar(940), "940");
        assert_eq!(abreviar(1_500), "1.5 k");
        assert_eq!(abreviar(860_000), "860 k");
        assert_eq!(abreviar(999_960), "1 M");
        assert_eq!(hace(0), "ahora");
        assert_eq!(hace(95), "hace 1h 35m");
    }

    #[test]
    fn pedir_mas_dias_de_los_que_hay_no_falla() {
        assert_eq!(vacio(Proveedor::Gemini, Conexion::SinSesion).total(7), 0);
    }
}
