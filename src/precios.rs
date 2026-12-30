//! Precios públicos de la API de Anthropic, para estimar el costo.
//! Fuente: platform.claude.com/docs/en/about-claude/pricing (29-12-2026).

/// Tokens de una respuesta, separados como se cobran.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tokens {
    pub entrada: u64,
    pub lectura: u64,
    pub escritura_5m: u64,
    pub escritura_1h: u64,
    pub salida: u64,
}

impl Tokens {
    /// Todo lo que recibió el modelo, saliera o no de caché.
    pub fn recibidos(&self) -> u64 {
        self.entrada + self.lectura + self.escritura_5m + self.escritura_1h
    }
}

/// Milésimas de dólar por millón de tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Tarifa {
    entrada: u64,
    lectura: u64,
    salida: u64,
}

/// Desde esta longitud de entrada, Haiku 5.5 cuesta más.
const HAIKU_LARGO: u64 = 100_000;

fn tarifa(modelo: &str, recibidos: u64) -> Option<Tarifa> {
    let (entrada, lectura, salida) = match modelo {
        "fable-5-2" | "mythos-5-2" => (8_000, 200, 40_000),
        "fable-5-1" | "mythos-5-1" => (10_000, 250, 50_000),
        "fable-5" | "mythos-5" => (10_000, 1_000, 50_000),
        "opus-5-6" | "opus-5-5" => (4_000, 200, 20_000),
        "opus-5" | "opus-4-8" | "opus-4-7" | "opus-4-6" | "opus-4-5" => (5_000, 500, 25_000),
        "opus-4-1" | "opus-4" => (15_000, 1_500, 75_000),
        "sonnet-5-6" | "sonnet-5-5" => (2_000, 100, 10_000),
        "sonnet-5" => (2_000, 200, 10_000),
        "sonnet-4-6" | "sonnet-4-5" | "sonnet-4" => (3_000, 300, 15_000),
        "haiku-5-5" if recibidos > HAIKU_LARGO => (500, 50, 2_500),
        "haiku-5-5" => (100, 10, 500),
        "haiku-4-5" => (1_000, 100, 5_000),
        _ => return None,
    };
    Some(Tarifa {
        entrada,
        lectura,
        salida,
    })
}

/// Costo en milmillonésimas de dólar.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Costo {
    pub real: u64,
    /// Lo mismo si nada hubiera pasado por la caché.
    pub sin_cache: u64,
}

/// `None` si no se conoce el precio del modelo: no se inventa.
pub fn costo(modelo: &str, t: &Tokens, rapido: bool) -> Option<Costo> {
    let modelo = base(modelo);
    let p = tarifa(modelo, t.recibidos())?;
    let factor = match (rapido, modelo) {
        (false, _) => 1,
        (true, "fable-5-2" | "mythos-5-2" | "opus-5-6" | "opus-5-5" | "opus-5") => 2,
        (true, _) => return None,
    };
    let salida = t.salida * p.salida;
    // Escribir en caché cuesta 1,25 veces la entrada (5 min) o el doble (1 h).
    let real = t.entrada * p.entrada
        + t.lectura * p.lectura
        + t.escritura_5m * p.entrada * 5 / 4
        + t.escritura_1h * p.entrada * 2
        + salida;
    Some(Costo {
        real: real * factor,
        sin_cache: (t.recibidos() * p.entrada + salida) * factor,
    })
}

/// `claude-opus-4-5-20251101` y `claude-opus-4-5[1m]` son `opus-4-5`.
fn base(modelo: &str) -> &str {
    let modelo = modelo.strip_prefix("claude-").unwrap_or(modelo);
    let modelo = modelo.split('[').next().unwrap_or(modelo);
    match modelo.rsplit_once('-') {
        Some((resto, f)) if f.len() == 8 && f.bytes().all(|b| b.is_ascii_digit()) => resto,
        _ => modelo,
    }
}

/// `Opus 5.6`.
pub fn nombre(modelo: &str) -> String {
    let base = base(modelo);
    let (familia, version) = base.split_once('-').unwrap_or((base, ""));
    let mut letras = familia.chars();
    let inicial = letras.next().map(|c| c.to_ascii_uppercase());
    let familia: String = inicial.into_iter().chain(letras).collect();
    format!("{familia} {}", version.replace('-', "."))
        .trim_end()
        .to_owned()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const MILLON: Tokens = Tokens {
        entrada: 1_000_000,
        lectura: 1_000_000,
        escritura_5m: 1_000_000,
        escritura_1h: 1_000_000,
        salida: 1_000_000,
    };

    #[test]
    fn cada_tipo_de_token_tiene_su_precio() {
        // Opus 5.6: 4 + 0,20 + 5 + 8 + 20 dólares.
        let c = costo("claude-opus-5-6", &MILLON, false).unwrap();
        assert_eq!((c.real, c.sin_cache), (37_200_000_000, 36_000_000_000));
        let rapido = costo("claude-opus-5-6", &MILLON, true).unwrap();
        assert_eq!(rapido.real, c.real * 2);
        assert_eq!(costo("claude-opus-4-8", &MILLON, true), None);
    }

    #[test]
    fn haiku_cobra_mas_las_entradas_largas() {
        let con = |entrada| {
            let t = Tokens {
                entrada,
                ..Tokens::default()
            };
            costo("claude-haiku-5-5", &t, false).unwrap().real
        };
        assert_eq!(con(100_000), 10_000_000);
        assert_eq!(con(100_001), 50_000_500);
    }

    #[test]
    fn un_modelo_desconocido_no_tiene_precio() {
        assert_eq!(costo("claude-opus-9", &MILLON, false), None);
        assert_eq!(costo("<synthetic>", &MILLON, false), None);
    }

    #[test]
    fn los_nombres_se_acortan() {
        assert_eq!(nombre("claude-opus-5-6"), "Opus 5.6");
        assert_eq!(nombre("claude-haiku-4-5-20251001"), "Haiku 4.5");
        assert_eq!(nombre("claude-opus-4-8[1m]"), "Opus 4.8");
        assert_eq!(nombre(""), "");
    }
}
