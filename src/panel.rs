//! Ventana del panel: marco redondeado, cabecera, columnas y navegación.

use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::text;
use iced::widget::{Column, button, column, container, mouse_area, row, scrollable, space, stack};
use iced::{Center, Element, Fill, Size, Theme, mouse, window};

use crate::actualizaciones::Estado;
use crate::componentes::{barra, boton, caja, dibujo, icono_boton, limite, pulsador};
use crate::cuotas::Cuotas;
use crate::datos::Detalle;
use crate::enlaces::Enlace;
use crate::estimacion::{Campos, Dia};
use crate::iconos;
use crate::modelo::{Cuenta, Limite, Periodo, Proveedor, Sesion};
use crate::pildora::tinta;
use crate::prefs::Prefs;
use crate::tema::{INTER_FUERTE, Paleta, Preferencia};
use crate::{ajustes, comparar, detalle, proyectos};

const ANCHO: f32 = 336.0;
const MARGEN: f32 = 12.0;
const HUECO: f32 = 8.0;
const CABECERA: f32 = 36.0;
/// Una tarjeta con límites: lo fijo y lo que añade cada uno.
const TARJETA: f32 = 42.0;
const LIMITE: f32 = 52.0;
const SIN_SESION: f32 = 48.0;
/// Desde este ancho caben dos columnas tan cómodas como la compacta.
const DOS_COLUMNAS: f32 = 640.0;
/// Zonas invisibles para estirar la ventana.
const AGARRE: f32 = 5.0;
const AGARRE_ESQUINA: f32 = 14.0;
pub const SIN_DATO: &str = "Sin dato en este momento";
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
    /// Inicia sesión con el programa oficial del proveedor.
    Conectar(Proveedor),
    BuscarAlAbrir(bool),
    Buscar,
    /// Descarga e instala la versión disponible.
    Instalar,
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
    /// `None` con datos inventados.
    pub cuotas: Option<&'a Cuotas>,
    pub ahora: i64,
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

/// Límites de un proveedor mientras no se sabe nada de ellos.
pub const SIN_LEER: [Limite; 2] = [
    Limite {
        periodo: Periodo::Corto,
        consumido: None,
    },
    Limite {
        periodo: Periodo::Semanal,
        consumido: None,
    },
];

fn alto(cuenta: &Cuenta) -> f32 {
    match &cuenta.sesion {
        Sesion::Inactiva(uso) | Sesion::Activa(uso) => TARJETA + LIMITE * uso.limites.len() as f32,
        Sesion::Esperando(_) => TARJETA + LIMITE * SIN_LEER.len() as f32,
        Sesion::Ausente
        | Sesion::Conectando
        | Sesion::SinPrograma
        | Sesion::SinCalibrar
        | Sesion::NoDisponible => SIN_SESION,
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

/// Las tarjetas de proveedor. Aquí no se muestra dinero: va en el detalle.
fn inicio(c: Contexto<'_>) -> Vec<Element<'_, Aviso>> {
    c.cuentas.iter().map(|x| tarjeta(x, c.hoy, c.p)).collect()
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

fn tarjeta<'a>(cuenta: &'a Cuenta, hoy: Dia, p: &'static Paleta) -> Element<'a, Aviso> {
    let nombre = cuenta.proveedor.nombre();
    let contenido = match &cuenta.sesion {
        Sesion::Inactiva(uso) | Sesion::Activa(uso) => {
            con_limites(cuenta, &uso.plan, &uso.limites, SIN_DATO, hoy, p)
        }
        Sesion::Esperando(motivo) => con_limites(
            cuenta,
            cuenta.proveedor.integracion(),
            &SIN_LEER,
            motivo,
            hoy,
            p,
        ),
        Sesion::Conectando => sin_uso(cuenta, nombre, aparte("Termina de iniciar sesión", p), p),
        Sesion::SinPrograma => sin_uso(cuenta, nombre, aparte("Falta instalar su programa", p), p),
        Sesion::Ausente => sin_uso(
            cuenta,
            nombre,
            pulsador("Conectar", Some(Aviso::Conectar(cuenta.proveedor)), p),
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
        Sesion::NoDisponible => sin_uso(cuenta, nombre, aparte("No disponible aún", p), p),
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

fn con_limites<'a>(
    cuenta: &'a Cuenta,
    plan: &str,
    limites: &[Limite],
    sin_dato: &'a str,
    hoy: Dia,
    p: &'static Paleta,
) -> Element<'a, Aviso> {
    let titulo = row![
        dibujo(iconos::de(cuenta.proveedor), 18.0, tinta(p, cuenta)),
        text(cuenta.proveedor.nombre()).size(14).font(INTER_FUERTE),
        text!("· {plan}").size(14).color(p.secundario),
    ]
    .spacing(6)
    .align_y(Center);
    limites
        .iter()
        .fold(column![titulo].spacing(10), |c, l| {
            c.push(limite(l, sin_dato, hoy, p))
        })
        .into()
}

fn aparte<'a>(contenido: &'a str, p: &'static Paleta) -> Element<'a, Aviso> {
    text(contenido).size(12).color(p.secundario).into()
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
        let c = ejemplo(20_000);
        let tarjetas = 2.0 * 154.0 + 56.0 + 102.0;
        assert_eq!(tamano(&c).height, 24.0 + 36.0 + tarjetas);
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
