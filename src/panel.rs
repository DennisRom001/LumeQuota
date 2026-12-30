//! Ventana del panel: marco redondeado, cabecera, columnas y navegación.

use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::text;
use iced::widget::{Column, button, column, container, mouse_area, row, scrollable, space, stack};
use iced::{Center, Element, Fill, Size, Theme, mouse, window};

use crate::actualizaciones::Estado;
use crate::componentes::{barra, boton, caja, dibujo, icono_boton, medidor, pulsador};
use crate::datos::{Detalle, dinero};
use crate::enlaces::Enlace;
use crate::estimacion::{Campos, Dia};
use crate::iconos;
use crate::modelo::{Cuenta, Proveedor, Sesion, Uso};
use crate::pildora::tinta;
use crate::prefs::Prefs;
use crate::tema::{INTER_FUERTE, MONO, Paleta, Preferencia};
use crate::{ajustes, comparar, detalle, proyectos};

const ANCHO: f32 = 336.0;
const MARGEN: f32 = 12.0;
const HUECO: f32 = 8.0;
const CABECERA: f32 = 36.0;
const TARJETA: f32 = 80.0;
const SIN_SESION: f32 = 48.0;
/// Desde este ancho caben dos columnas tan cómodas como la compacta.
const DOS_COLUMNAS: f32 = 640.0;
/// Zonas invisibles para estirar la ventana.
const AGARRE: f32 = 5.0;
const AGARRE_ESQUINA: f32 = 14.0;
/// Identifica el contenido desplazable.
pub const CONTENIDO: &str = "contenido";

/// En macOS lo recorta la capa nativa, porque softbuffer pinta sin alfa.
const RADIO: f32 = if cfg!(target_os = "macos") { 0.0 } else { 16.0 };

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Seccion {
    #[default]
    Cuotas,
    Ajustes,
    Detalle(Proveedor),
    /// Con un proveedor, solo muestra lo suyo.
    Proyectos(Option<Proveedor>),
    Comparar,
}

#[derive(Debug, Clone)]
pub enum Aviso {
    Ir(Seccion),
    Volver,
    /// Abre las sesiones de un proveedor.
    Historial(Proveedor),
    Estirar(window::Direction),
    Tema(Preferencia),
    /// Qué hará `Conectar` está por decidir; aquí no hace nada.
    Conectar,
    BuscarAlAbrir(bool),
    Buscar,
    Abrir(Enlace),
    /// Vuelve a leer los registros del equipo.
    Actualizar,
    Semana(bool),
    SinCache(bool),
    Aciertos(u8),
    PorSesiones(bool),
    CampoUso(String),
    CampoLimite(String),
    CampoInicio(String),
    Calibrar,
}

/// Lo que se ve en el panel y no se guarda entre sesiones.
#[derive(Debug, Default)]
pub struct Interfaz {
    pub seccion: Seccion,
    anteriores: Vec<Seccion>,
    /// El gráfico muestra 7 días en vez de 30.
    pub semana: bool,
    pub sin_cache: bool,
    /// Tasa simulada; `None` usa la real.
    pub aciertos: Option<u8>,
    pub por_sesiones: bool,
    pub actualizar_pulsado: bool,
    pub leyendo: bool,
    pub campos: Campos,
    pub error: Option<&'static str>,
}

impl Interfaz {
    pub fn ir(&mut self, seccion: Seccion) {
        self.anteriores.push(self.seccion);
        self.entrar(seccion);
    }

    pub fn volver(&mut self) {
        let seccion = self.anteriores.pop().unwrap_or_default();
        self.entrar(seccion);
    }

    fn entrar(&mut self, seccion: Seccion) {
        self.seccion = seccion;
        self.aciertos = None;
        self.actualizar_pulsado = false;
        self.error = None;
    }
}

/// Todo lo que las vistas necesitan leer.
#[derive(Clone, Copy)]
pub struct Contexto<'a> {
    pub cuentas: &'a [Cuenta],
    pub datos: &'a [Detalle],
    pub interfaz: &'a Interfaz,
    pub prefs: &'a Prefs,
    pub ejemplo: bool,
    pub version: &'a Estado,
    pub hoy: Dia,
    pub ancho: f32,
    pub p: &'static Paleta,
}

/// Tamaño compacto, con el alto exacto de su contenido. También es el mínimo.
pub fn tamano(cuentas: &[Cuenta]) -> Size {
    let tarjetas: f32 = cuentas.iter().map(|c| alto(c) + HUECO).sum();
    Size::new(ANCHO, MARGEN * 2.0 + CABECERA + tarjetas)
}

fn alto(cuenta: &Cuenta) -> f32 {
    match cuenta.sesion {
        // Las de Claude miden lo mismo: pueden cambiar con el panel abierto.
        Sesion::Inactiva(_)
        | Sesion::Activa(_)
        | Sesion::Leyendo
        | Sesion::Local { .. }
        | Sesion::SinRegistros => TARJETA,
        Sesion::Ausente | Sesion::SinCalibrar | Sesion::NoDisponible => SIN_SESION,
    }
}

pub fn vista(c: Contexto<'_>) -> Element<'_, Aviso> {
    let p = c.p;
    let (titulo, tarjetas) = match c.interfaz.seccion {
        Seccion::Cuotas => ("LumeQuota", inicio(c)),
        Seccion::Ajustes => ("Ajustes", ajustes::tarjetas(c.prefs, c.version, p)),
        Seccion::Detalle(proveedor) => (proveedor.nombre(), detalle::tarjetas(c, proveedor)),
        Seccion::Proyectos(filtro) => (
            filtro.map_or("Proyectos", Proveedor::nombre),
            proyectos::tarjetas(c, filtro),
        ),
        Seccion::Comparar => ("Comparar", comparar::tarjetas(c)),
    };
    // Ocupa todo el ancho para que la barra quede en el margen, sin tapar nada.
    let contenido = scrollable(container(columnas(tarjetas, c.ancho)).padding([0.0, MARGEN]))
        .id(CONTENIDO)
        .direction(Direction::Vertical(
            Scrollbar::new().width(4).scroller_width(4).margin(4),
        ))
        .width(Fill)
        .height(Fill)
        .style(move |_: &Theme, estado| barra(estado, p));
    let marco = container(column![cabecera(titulo, c), contenido].spacing(HUECO))
        .padding([MARGEN, 0.0])
        .width(Fill)
        .height(Fill)
        .style(move |_| caja(p.fondo, p.borde, RADIO).color(p.texto));
    stack![marco, agarres()].into()
}

/// Las tarjetas de proveedor; con dos columnas también cabe un resumen.
fn inicio(c: Contexto<'_>) -> Vec<Element<'_, Aviso>> {
    let mut lista: Vec<_> = c.cuentas.iter().map(|x| tarjeta(x, c.p)).collect();
    if c.ancho >= DOS_COLUMNAS {
        lista.extend(comparar::tarjetas(c));
        let proyectos = c.datos.iter().flat_map(|d| &d.proyectos);
        lista.push(detalle::proyectos(proyectos, None, c.p));
    }
    lista
}

/// Una columna o, si hay ancho, dos: impares a la derecha.
fn columnas<'a>(tarjetas: Vec<Element<'a, Aviso>>, ancho: f32) -> Element<'a, Aviso> {
    if ancho < DOS_COLUMNAS || tarjetas.len() < 2 {
        return Column::with_children(tarjetas).spacing(HUECO).into();
    }
    let (mut izquierda, mut derecha) = (Vec::new(), Vec::new());
    for (i, tarjeta) in tarjetas.into_iter().enumerate() {
        if i % 2 == 1 {
            derecha.push(tarjeta);
        } else {
            izquierda.push(tarjeta);
        }
    }
    let columna = |lado| Column::with_children(lado).spacing(HUECO).width(Fill);
    row![columna(izquierda), columna(derecha)]
        .spacing(HUECO)
        .into()
}

fn cabecera<'a>(titulo: &'a str, c: Contexto<'a>) -> Element<'a, Aviso> {
    let p = c.p;
    let titulo = text(titulo).size(15).font(INTER_FUERTE);
    let fila = if c.interfaz.seccion == Seccion::Cuotas {
        // Con una versión nueva, el ícono de Ajustes se pone verde.
        let ajustes = match c.version {
            Estado::Disponible(_) => p.verde,
            _ => p.secundario,
        };
        let ir = |icono, color, seccion| icono_boton(icono, color, Aviso::Ir(seccion), p);
        row![
            titulo,
            space().width(Fill),
            ir(iconos::COMPARAR, p.secundario, Seccion::Comparar),
            ir(iconos::PROYECTOS, p.secundario, Seccion::Proyectos(None)),
            ir(iconos::AJUSTES, ajustes, Seccion::Ajustes),
        ]
        .padding([0.0, MARGEN + 4.0])
    } else {
        row![
            icono_boton(iconos::VOLVER, p.secundario, Aviso::Volver, p),
            titulo,
        ]
        .spacing(4)
        .padding([0.0, MARGEN])
    };
    fila.height(CABECERA).align_y(Center).into()
}

fn tarjeta<'a>(cuenta: &'a Cuenta, p: &'static Paleta) -> Element<'a, Aviso> {
    let nombre = cuenta.proveedor.nombre();
    let contenido = match &cuenta.sesion {
        Sesion::Inactiva(uso) | Sesion::Activa(uso) => con_uso(cuenta, uso, p),
        Sesion::Local { hoy, semana } => local(
            cuenta,
            dinero(*hoy),
            "Hoy, estimado a precio de API",
            format!("7d · {}", dinero(*semana)),
            p,
        ),
        Sesion::Leyendo => local(
            cuenta,
            String::new(),
            "Leyendo registros…",
            String::new(),
            p,
        ),
        Sesion::SinRegistros => local(
            cuenta,
            String::new(),
            "Sin registros de Claude Code en este equipo",
            String::new(),
            p,
        ),
        Sesion::Ausente => sin_uso(
            cuenta,
            "Sin sesión",
            pulsador("Conectar", Some(Aviso::Conectar), p),
            p,
        ),
        Sesion::SinCalibrar => sin_uso(
            cuenta,
            nombre,
            pulsador(
                "Calibrar",
                Some(Aviso::Ir(Seccion::Detalle(cuenta.proveedor))),
                p,
            ),
            p,
        ),
        Sesion::NoDisponible => sin_uso(
            cuenta,
            nombre,
            text("No disponible aún")
                .size(12)
                .color(p.secundario)
                .into(),
            p,
        ),
    };
    button(container(contenido).center_y(Fill))
        .padding([0, 12])
        .width(Fill)
        .height(alto(cuenta))
        .on_press(Aviso::Ir(Seccion::Detalle(cuenta.proveedor)))
        .style(move |_, estado| {
            let borde = match estado {
                button::Status::Hovered | button::Status::Pressed => p.gris,
                _ => p.borde,
            };
            // Al pasar por encima cambia el borde, no el fondo: hay texto fino.
            boton(button::Status::Active, p.tarjeta, borde, 12.0, p)
        })
        .into()
}

fn con_uso<'a>(cuenta: &'a Cuenta, uso: &'a Uso, p: &'static Paleta) -> Element<'a, Aviso> {
    let estado = cuenta.estado();
    let color = p.de_estado(estado);
    column![
        row![
            dibujo(iconos::de(cuenta.proveedor), 18.0, tinta(p, estado)),
            text(cuenta.proveedor.nombre()).size(14).font(INTER_FUERTE),
            text!("· {}", uso.plan).size(14).color(p.secundario),
            space().width(Fill),
            text!("{}%", uso.porcentaje)
                .size(14)
                .font(MONO)
                .color(color),
        ]
        .spacing(6)
        .align_y(Center),
        medidor(uso.porcentaje, color, p),
        row![
            text(uso.detalle()).size(12).color(p.secundario),
            space().width(Fill),
            text(uso.semanal.map_or(String::new(), |s| format!("7d · {s}%")))
                .size(12)
                .font(MONO)
                .color(p.secundario),
        ],
    ]
    .spacing(7)
    .into()
}

/// Costo leído del equipo: sin porcentaje, porque los registros no lo traen.
fn local<'a>(
    cuenta: &'a Cuenta,
    cifra: String,
    detalle: &'a str,
    semana: String,
    p: &'static Paleta,
) -> Element<'a, Aviso> {
    column![
        row![
            dibujo(iconos::de(cuenta.proveedor), 18.0, p.texto),
            text(cuenta.proveedor.nombre()).size(14).font(INTER_FUERTE),
            text("· Claude Code").size(14).color(p.secundario),
            space().width(Fill),
            text(cifra).size(14).font(MONO),
        ]
        .spacing(6)
        .align_y(Center),
        row![
            text(detalle).size(12).color(p.secundario),
            space().width(Fill),
            text(semana).size(12).font(MONO).color(p.secundario),
        ],
    ]
    .spacing(9)
    .into()
}

fn sin_uso<'a>(
    cuenta: &'a Cuenta,
    texto: &'a str,
    accion: Element<'a, Aviso>,
    p: &'static Paleta,
) -> Element<'a, Aviso> {
    row![
        dibujo(iconos::de(cuenta.proveedor), 18.0, p.texto),
        text(texto).size(14).color(p.secundario),
        space().width(Fill),
        accion,
    ]
    .spacing(8)
    .align_y(Center)
    .into()
}

/// Bordes y esquinas invisibles que estiran la ventana. El centro deja pasar.
fn agarres<'a>() -> Element<'a, Aviso> {
    use iced::Length;
    use mouse::Interaction::{
        ResizingDiagonallyDown, ResizingDiagonallyUp, ResizingHorizontally, ResizingVertically,
    };
    use window::Direction::*;

    fn zona<'a>(
        ancho: impl Into<Length>,
        alto: impl Into<Length>,
        cursor: mouse::Interaction,
        lado: window::Direction,
    ) -> Element<'a, Aviso> {
        mouse_area(space().width(ancho).height(alto))
            .interaction(cursor)
            .on_press(Aviso::Estirar(lado))
            .into()
    }
    let (e, g) = (AGARRE_ESQUINA, AGARRE);
    let fila = |izquierda, centro, derecha| row![izquierda, centro, derecha];
    column![
        fila(
            zona(e, e, ResizingDiagonallyDown, NorthWest),
            zona(Fill, g, ResizingVertically, North),
            zona(e, e, ResizingDiagonallyUp, NorthEast),
        ),
        fila(
            zona(g, Fill, ResizingHorizontally, West),
            space().width(Fill).height(Fill).into(),
            zona(g, Fill, ResizingHorizontally, East),
        )
        .height(Fill),
        fila(
            zona(e, e, ResizingDiagonallyUp, SouthWest),
            zona(Fill, g, ResizingVertically, South),
            zona(e, e, ResizingDiagonallyDown, SouthEast),
        )
        .align_y(iced::Bottom),
    ]
    .into()
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::modelo::ejemplo;

    #[test]
    fn el_alto_suma_una_tarjeta_por_proveedor() {
        let c = ejemplo();
        assert_eq!(tamano(&c).height, 24.0 + 36.0 + 3.0 * 88.0 + 56.0);
    }

    #[test]
    fn volver_deshace_el_camino_y_acaba_en_las_cuotas() {
        let mut i = Interfaz::default();
        let detalle = Seccion::Detalle(Proveedor::Claude);
        i.ir(detalle);
        i.ir(Seccion::Proyectos(Some(Proveedor::Claude)));
        i.volver();
        assert_eq!(i.seccion, detalle);
        i.volver();
        i.volver();
        assert_eq!(i.seccion, Seccion::Cuotas);
    }
}
