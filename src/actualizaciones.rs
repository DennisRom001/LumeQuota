//! Pregunta a GitHub Releases si hay una versión nueva. No descarga ni instala.

use std::time::Duration;

use semver::Version;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const MANIFIESTO: &str =
    "https://github.com/DennisRom001/LumeQuota/releases/latest/download/latest.json";
const TAMANO_MAXIMO: u64 = 256 * 1024;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Estado {
    #[default]
    SinComprobar,
    Buscando,
    AlDia,
    Disponible(Version),
    SinConexion,
    /// Hubo respuesta, pero no la esperada.
    Fallo,
}

impl Estado {
    pub fn texto(&self) -> String {
        match self {
            Self::SinComprobar => "Sin comprobar todavía".into(),
            Self::Buscando => "Buscando…".into(),
            Self::AlDia => "Al día".into(),
            Self::Disponible(v) => format!("Versión {v} disponible"),
            Self::SinConexion => "Sin conexión".into(),
            Self::Fallo => "No se pudo comprobar".into(),
        }
    }
}

/// Bloquea hasta 10 segundos: hay que llamarla fuera del hilo de la interfaz.
pub fn buscar() -> Estado {
    let agente = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .https_only(true)
        .user_agent("LumeQuota")
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .new_agent();
    let mut respuesta = match agente.get(MANIFIESTO).call() {
        Ok(respuesta) => respuesta,
        Err(ureq::Error::StatusCode(_)) => return Estado::Fallo,
        Err(_) => return Estado::SinConexion,
    };
    match respuesta
        .body_mut()
        .with_config()
        .limit(TAMANO_MAXIMO)
        .read_to_string()
    {
        Ok(texto) => interpretar(&texto, VERSION),
        Err(ureq::Error::BodyExceedsLimit(_)) => Estado::Fallo,
        Err(_) => Estado::SinConexion,
    }
}

fn interpretar(manifiesto: &str, actual: &str) -> Estado {
    let publicada = serde_json::from_str::<serde_json::Value>(manifiesto)
        .ok()
        .and_then(|m| Version::parse(m["version"].as_str()?.trim_start_matches('v')).ok());
    match (publicada, Version::parse(actual)) {
        (Some(nueva), Ok(actual)) if nueva > actual => Estado::Disponible(nueva),
        (Some(_), Ok(_)) => Estado::AlDia,
        _ => Estado::Fallo,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn con(publicada: &str, actual: &str) -> Estado {
        interpretar(&format!(r#"{{"version":"{publicada}"}}"#), actual)
    }

    #[test]
    fn solo_avisa_de_versiones_posteriores() {
        let nueva = |v: &str| Estado::Disponible(Version::parse(v).unwrap());
        assert_eq!(con("1.6.1", "2.0.0-alpha.1"), Estado::AlDia);
        assert_eq!(con("2.0.0", "2.0.0"), Estado::AlDia);
        assert_eq!(con("2.0.0", "2.0.0-alpha.1"), nueva("2.0.0"));
        assert_eq!(con("v2.10.0", "2.9.0"), nueva("2.10.0"));
    }

    #[test]
    fn una_respuesta_inesperada_no_se_toma_por_estar_al_dia() {
        for texto in ["", "<html>", "{}", r#"{"version":2}"#, r#"{"version":"x"}"#] {
            assert_eq!(interpretar(texto, "2.0.0"), Estado::Fallo);
        }
    }

    #[test]
    fn la_version_propia_es_valida() {
        assert!(Version::parse(VERSION).is_ok());
    }
}
