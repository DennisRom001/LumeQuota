//! Tarjetas de la sección Ajustes del panel.

use iced::widget::{Column, column, row, space, text, toggler};
use iced::{Center, Element, Fill};

use crate::actualizaciones::{Estado, VERSION};
use crate::componentes::{dibujo, interruptor, nota, pulsador, selector, tarjeta};
use crate::enlaces::Enlace;
use crate::iconos;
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
        "Solo GitHub Releases, únicamente para buscar actualizaciones. Lo puedes desactivar.",
    ),
    (
        "Sin secretos en texto plano",
        "Los datos sensibles no se escriben en registros ni se exportan.",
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
        Estado::AlDia | Estado::Disponible(_) => p.verde,
        Estado::SinConexion | Estado::Fallo => p.ambar,
        Estado::SinComprobar | Estado::Buscando => p.secundario,
    };
    let accion = match estado {
        Estado::Disponible(_) => pulsador("Ver descarga", Some(Aviso::Abrir(Enlace::Versiones)), p),
        Estado::Buscando => pulsador("Buscar actualizaciones", None, p),
        _ => pulsador("Buscar actualizaciones", Some(Aviso::Buscar), p),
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
            "De Claude se leen los registros que Claude Code guarda en este equipo: tokens, modelo, \
             fecha, carpeta y título de cada sesión, no el texto de tus conversaciones. Los demás \
             se integrarán solo por una vía autorizada, sin métodos ocultos ni scraping.",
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
