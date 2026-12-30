//! Pregunta a GitHub Releases si hay una versión nueva.

use std::time::Duration;

use semver::Version;
use ureq::Agent;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

use crate::instalador::{Destino, Motivo, Oferta};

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
    Disponible(Oferta),
    /// Con el porcentaje descargado.
    Descargando(Oferta, u8),
    /// No se instaló nada y esta versión sigue igual.
    Fallida(Oferta, Motivo),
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
            Self::Disponible(v) => format!("Versión {} disponible", v.version),
            Self::Descargando(_, p) => format!("Descargando… {p}%"),
            Self::Fallida(_, motivo) => motivo.texto().into(),
            Self::SinConexion => "Sin conexión".into(),
            Self::Fallo => "No se pudo comprobar".into(),
        }
    }
}

pub fn agente(plazo: Duration) -> Agent {
    Agent::config_builder()
        .timeout_global(Some(plazo))
        // Una conexión parada no espera a que se agote el plazo.
        .timeout_per_read(Some(Duration::from_secs(30)))
        .https_only(true)
        .user_agent("LumeQuota")
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .new_agent()
}

/// Bloquea hasta 10 segundos: hay que llamarla fuera del hilo de la interfaz.
pub fn buscar() -> Estado {
    comprobar(VERSION, Destino::actual().map(|d| d.clave))
}

pub fn comprobar(actual: &str, clave: Option<&str>) -> Estado {
    let mut respuesta = match agente(Duration::from_secs(10)).get(MANIFIESTO).call() {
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
        Ok(texto) => interpretar(&texto, actual, clave),
        Err(ureq::Error::BodyExceedsLimit(_)) => Estado::Fallo,
        Err(_) => Estado::SinConexion,
    }
}

/// `clave` es la de esta copia en el manifiesto, si se puede actualizar sola.
fn interpretar(manifiesto: &str, actual: &str, clave: Option<&str>) -> Estado {
    let manifiesto: serde_json::Value = serde_json::from_str(manifiesto).unwrap_or_default();
    let publicada = manifiesto["version"]
        .as_str()
        .and_then(|v| Version::parse(v.trim_start_matches('v')).ok());
    match (publicada, Version::parse(actual)) {
        (Some(version), Ok(actual)) if version > actual => Estado::Disponible(Oferta {
            version,
            firma: clave
                .and_then(|c| manifiesto["platforms"][c]["signature"].as_str())
                .map(str::to_owned),
        }),
        (Some(_), Ok(_)) => Estado::AlDia,
        _ => Estado::Fallo,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn con(publicada: &str, actual: &str) -> Estado {
        interpretar(&format!(r#"{{"version":"{publicada}"}}"#), actual, None)
    }

    #[test]
    fn solo_avisa_de_versiones_posteriores() {
        let nueva = |v: &str| {
            Estado::Disponible(Oferta {
                version: Version::parse(v).unwrap(),
                firma: None,
            })
        };
        assert_eq!(con("1.6.1", "2.0.0-alpha.1"), Estado::AlDia);
        assert_eq!(con("2.0.0", "2.0.0"), Estado::AlDia);
        assert_eq!(con("2.0.0", "2.0.0-alpha.1"), nueva("2.0.0"));
        assert_eq!(con("v2.10.0", "2.9.0"), nueva("2.10.0"));
    }

    #[test]
    fn toma_la_firma_de_su_plataforma() {
        let m = r#"{"version":"2.1.0","platforms":{"a":{"signature":"A"},"b":{"signature":"B"}}}"#;
        let firma = |clave| match interpretar(m, "2.0.0", clave) {
            Estado::Disponible(oferta) => oferta.firma,
            otro => panic!("{otro:?}"),
        };
        assert_eq!(firma(Some("b")).as_deref(), Some("B"));
        assert_eq!(firma(Some("c")), None);
        assert_eq!(firma(None), None);
    }

    #[test]
    fn una_respuesta_inesperada_no_se_toma_por_estar_al_dia() {
        for texto in ["", "<html>", "{}", r#"{"version":2}"#, r#"{"version":"x"}"#] {
            assert_eq!(interpretar(texto, "2.0.0", None), Estado::Fallo);
        }
    }

    #[test]
    fn la_version_propia_es_valida() {
        assert!(Version::parse(VERSION).is_ok());
    }
}
