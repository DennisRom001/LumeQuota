//! Tarjetas de la sección Ajustes del panel.

use iced::widget::{Column, column, row, space, text, toggler};
use iced::{Center, Element, Fill};

use crate::actualizaciones::{Estado, VERSION};
use crate::componentes::{dibujo, interruptor, medidor, nota, pulsador, selector, tarjeta};
use crate::enlaces::Enlace;
use crate::iconos;
use crate::instalador::Motivo;
use crate::modelo::Proveedor;
use crate::panel::Aviso;
use crate::prefs::Prefs;
use crate::tema::{INTER_FUERTE, MONO, Paleta, Preferencia};

const PRIVACIDAD: [(&str, &str); 4] = [
    (
        "100 % local",
        "Tus ajustes y el seguimiento de uso se procesan y guardan solo en tu equipo.",
    ),
    (
        "Sin servidor propio ni telemetría",
        "LumeQuota no envía tus datos ni métricas a servidores propios.",
    ),
    (
        "Conexiones externas",
        "LumeQuota solo consulta GitHub Releases, para buscar y descargar \
         actualizaciones; puedes desactivar la búsqueda. Claude Code y Codex consultan \
         tus límites con su propia sesión.",
    ),
    (
        "Sin tus credenciales",
        "Inicias sesión en los programas oficiales. LumeQuota no la ve ni la guarda.",
    ),
];

const NO_AFILIACION: &str = "LumeQuota es un proyecto independiente. No está afiliado, \
    patrocinado ni respaldado por Anthropic (Claude), OpenAI (ChatGPT/Codex), Google (Gemini) \
    ni Anysphere (Cursor). Todas las marcas pertenecen a sus respectivos propietarios.";

pub fn tarjetas<'a>(
    prefs: &Prefs,
    estado: &'a Estado,
    p: &'static Paleta,
) -> Vec<Element<'a, Aviso>> {
    vec![
        tarjeta("Tema", temas(prefs.tema, p), p),
        tarjeta(
            "Actualizaciones",
            actualizaciones(prefs.buscar_al_abrir, estado, p),
            p,
        ),
        tarjeta("Proveedores", proveedores(p), p),
        tarjeta("Privacidad y datos locales", privacidad(p), p),
        tarjeta("Acerca de LumeQuota", acerca_de(p), p),
    ]
}

fn temas<'a>(actual: Preferencia, p: &'static Paleta) -> Element<'a, Aviso> {
    selector(
        Preferencia::TODAS.map(|t| (t.nombre(), t == actual, Aviso::Tema(t))),
        p,
    )
}

fn actualizaciones<'a>(
    al_abrir: bool,
    estado: &'a Estado,
    p: &'static Paleta,
) -> Element<'a, Aviso> {
    let color = match estado {
        Estado::AlDia | Estado::Disponible(_) | Estado::Descargando(..) => p.verde,
        Estado::SinConexion | Estado::Fallo | Estado::Fallida(..) => p.ambar,
        Estado::SinComprobar | Estado::Buscando => p.secundario,
    };
    let accion = match estado {
        Estado::Disponible(oferta) if oferta.firma.is_some() => {
            pulsador("Actualizar ahora", Some(Aviso::Instalar), p)
        }
        Estado::Fallida(_, Motivo::Descarga) => pulsador("Reintentar", Some(Aviso::Instalar), p),
        Estado::Disponible(_) | Estado::Fallida(..) => {
            pulsador("Ver descarga", Some(Aviso::Abrir(Enlace::Versiones)), p)
        }
        Estado::Descargando(_, porcentaje) => medidor(*porcentaje, p.verde, p),
        Estado::Buscando => pulsador("Buscar actualizaciones", None, p),
        _ => pulsador("Buscar actualizaciones", Some(Aviso::Buscar), p),
    };
    let aclaracion = match estado {
        Estado::Disponible(oferta) if oferta.firma.is_some() => {
            Some("LumeQuota se cerrará para instalarla.")
        }
        Estado::Disponible(_) => Some("Esta copia no se actualiza sola: descárgala de GitHub."),
        _ => None,
    };
    column![
        row![
            text("Comprobar al abrir").size(12).width(Fill),
            toggler(al_abrir)
                .size(18)
                .on_toggle(Aviso::BuscarAlAbrir)
                .style(move |_, _| interruptor(al_abrir, p)),
        ]
        .align_y(Center),
        row![
            text("Versión actual").size(12).width(Fill),
            text(VERSION).size(12).font(MONO).color(p.secundario),
        ]
        .align_y(Center),
        row![
            text(estado.texto()).size(12).color(color).width(Fill),
            accion
        ]
        .spacing(8)
        .align_y(Center),
    ]
    .push(aclaracion.map(|a| nota(a, p)))
    .spacing(10)
    .into()
}

fn proveedores<'a>(p: &'static Paleta) -> Element<'a, Aviso> {
    let filas = Proveedor::TODOS.map(|proveedor| {
        row![
            dibujo(iconos::de(proveedor), 16.0, p.texto),
            text(proveedor.nombre()).size(12).width(Fill),
            text(proveedor.integracion()).size(12).color(p.secundario),
        ]
        .spacing(8)
        .align_y(Center)
        .into()
    });
    column![
        Column::with_children(filas).spacing(8),
        nota(
            "Los límites se preguntan cada 5 minutos a Claude Code y a Codex, instalados en este \
             equipo. El costo sale de los registros de Claude Code: tokens, modelo, fecha, carpeta \
             y título de cada sesión, no el texto de tus conversaciones.",
            p
        ),
    ]
    .spacing(10)
    .into()
}

fn privacidad<'a>(p: &'static Paleta) -> Element<'a, Aviso> {
    let puntos = PRIVACIDAD.map(|(titulo, detalle)| {
        column![
            text(titulo).size(12).font(INTER_FUERTE),
            text(detalle).size(12).color(p.secundario),
        ]
        .spacing(2)
        .into()
    });
    Column::with_children(puntos).spacing(10).into()
}

fn acerca_de<'a>(p: &'static Paleta) -> Element<'a, Aviso> {
    column![
        text(
            "Monitor nativo y ligero de cuotas de IA en Rust + iced, sin Chromium ni \
             WebView2."
        )
        .size(12),
        row![
            column![
                text!("Versión {VERSION}").size(12).color(p.secundario),
                text("MIT © 2026 DennisRom001").size(12).color(p.secundario),
            ]
            .spacing(2),
            space().width(Fill),
            pulsador("GitHub", Some(Aviso::Abrir(Enlace::Repositorio)), p),
        ]
        .align_y(Center),
        nota(NO_AFILIACION, p),
    ]
    .spacing(10)
    .into()
}
