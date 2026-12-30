//! Detalle de un proveedor.

use iced::widget::{Column, canvas, column, row, slider, space, text, text_input};
use iced::{Center, Element, Fill, Point, Rectangle, Renderer, Theme, mouse};

use crate::componentes::*;
use crate::cuotas::{Cuotas, Lectura};
use crate::datos::{Cache, Conexion, DIAS, Detalle, Proyecto, abreviar, dinero, hace, porcentajes};
use crate::enlaces::Enlace;
use crate::modelo::{Cuenta, Proveedor};
use crate::panel::{Aviso, Contexto, SIN_DATO, Seccion};
use crate::proyectos::plural;
use crate::tema::{INTER_FUERTE, MONO, Paleta};

pub fn tarjetas(c: Contexto<'_>, proveedor: Proveedor) -> Vec<Element<'_, Aviso>> {
    let p = c.p;
    let Some(d) = c.datos.iter().find(|d| d.proveedor == proveedor) else {
        return Vec::new();
    };
    let mut lista = vec![estado(c, d)];
    if proveedor == Proveedor::Cursor {
        lista.push(estimacion(c));
    }
    if d.diario.is_empty() {
        lista.push(tarjeta(
            "Costo y modelos",
            nota("Todavía no hay datos de este proveedor.", p),
            p,
        ));
        return lista;
    }
    lista.push(costo(d, c.interfaz.semana, p));
    if let Some(datos) = &d.cache {
        lista.push(cache(c, datos));
    }
    lista.push(modelos(d, p));
    lista.push(proyectos(&d.proyectos, Some(proveedor), p));
    lista
}

fn estado<'a>(c: Contexto<'a>, d: &'a Detalle) -> Element<'a, Aviso> {
    let p = c.p;
    let color = match d.conexion {
        Conexion::EnVivo | Conexion::Local => p.verde,
        Conexion::SesionCaducada | Conexion::SinSesion => p.ambar,
        Conexion::Manual | Conexion::Leyendo | Conexion::SinRegistros | Conexion::NoDisponible => {
            p.gris
        }
    };
    let lectura = c.cuotas.and_then(|q| q.de(d.proveedor));
    let (color, titulo) = lectura.map_or_else(
        || (color, d.conexion.texto().to_owned()),
        |l| en_vivo(l, c.ahora, p),
    );
    let mut contenido = Column::new().spacing(10).push(
        row![punto(color), text(titulo).size(13).font(INTER_FUERTE)]
            .spacing(8)
            .align_y(Center),
    );
    let cuenta = c.cuentas.iter().find(|x| x.proveedor == d.proveedor);
    if let Some(uso) = cuenta.and_then(Cuenta::uso) {
        for l in &uso.limites {
            contenido = contenido.push(limite(l, SIN_DATO, c.hoy, p));
        }
    }
    let conectar = |activo: bool| {
        let aviso = activo.then_some(Aviso::Conectar(d.proveedor));
        Some(pulsador("Conectar", aviso, p))
    };
    let accion = match d.conexion {
        _ if matches!(lectura, Some(Lectura::SinSesion)) => conectar(true),
        _ if matches!(lectura, Some(Lectura::Conectando)) => conectar(false),
        _ if matches!(lectura, Some(Lectura::SinPrograma)) => {
            let guia = match d.proveedor {
                Proveedor::Claude => Enlace::ClaudeCode,
                _ => Enlace::Codex,
            };
            Some(pulsador("Cómo instalarlo", Some(Aviso::Abrir(guia)), p))
        }
        Conexion::SinSesion => conectar(true),
        Conexion::Manual | Conexion::NoDisponible if !c.ejemplo && lectura.is_none() => None,
        _ => {
            let listo = !c.interfaz.leyendo && !c.cuotas.is_some_and(Cuotas::ocupada);
            Some(pulsador(
                "Actualizar",
                listo.then_some(Aviso::Actualizar),
                p,
            ))
        }
    };
    if let Some(accion) = accion {
        contenido = contenido.push(
            row![
                pulsador(
                    "Historial",
                    (!d.proyectos.is_empty()).then_some(Aviso::Historial(d.proveedor)),
                    p
                ),
                accion
            ]
            .spacing(6),
        );
    }
    if let Some(aviso) = lectura.and_then(|l| explicacion(d.proveedor, l)) {
        contenido = contenido.push(nota(aviso, p));
    }
    if d.conexion == Conexion::Local {
        contenido = contenido.push(nota(
            "Costo estimado con los tokens que registra Claude Code en este equipo y los precios \
             públicos de la API; no es tu factura.",
            p,
        ));
    }
    if c.interfaz.actualizar_pulsado {
        contenido = contenido.push(nota(
            "Son datos de ejemplo: aún no hay nada que actualizar.",
            p,
        ));
    }
    marco(contenido, p)
}

/// Estado de la consulta al programa oficial.
fn en_vivo(l: &Lectura, ahora: i64, p: &Paleta) -> (iced::Color, String) {
    match l {
        Lectura::Lista(c) => {
            let minutos = ((ahora - c.leida).max(0) / 60) as u32;
            (p.verde, format!("En vivo · {}", hace(minutos)))
        }
        Lectura::Consultando => (p.gris, "Consultando…".into()),
        Lectura::Conectando => (p.ambar, "Termina de iniciar sesión".into()),
        Lectura::SinPrograma => (p.gris, "Falta instalar su programa".into()),
        Lectura::SinSesion => (p.ambar, "Sin sesión".into()),
        Lectura::Fallo(motivo) => (p.ambar, (*motivo).into()),
    }
}

fn explicacion(proveedor: Proveedor, l: &Lectura) -> Option<&'static str> {
    let claude = proveedor == Proveedor::Claude;
    Some(match l {
        Lectura::SinSesion | Lectura::Conectando if claude => {
            "Se abre una ventana del propio Claude Code. Inicia sesión en el navegador y, si te \
             da un código, pégalo en esa ventana. LumeQuota no ve ni guarda tu credencial."
        }
        Lectura::SinSesion | Lectura::Conectando => {
            "Se abre el navegador para que inicies sesión en ChatGPT. La sesión la guarda Codex \
             en tu equipo; LumeQuota no ve ni guarda tu credencial."
        }
        Lectura::SinPrograma if claude => {
            "Los porcentajes los da Claude Code. Instálalo gratis y pulsa Actualizar."
        }
        Lectura::SinPrograma => {
            "Los porcentajes los da Codex, el programa oficial de OpenAI. Instálalo gratis y \
             pulsa Actualizar."
        }
        _ => return None,
    })
}

fn costo<'a>(d: &'a Detalle, semana: bool, p: &'static Paleta) -> Element<'a, Aviso> {
    let dias = if semana { 7 } else { DIAS };
    let puntos = d.ultimos(dias);
    let maximo = puntos.iter().max().copied().unwrap_or(0);
    tarjeta(
        "Costo",
        column![
            row![
                cifra("Hoy", dinero(d.hoy()), p),
                cifra("7 días", dinero(d.total(7)), p),
                cifra("30 días", dinero(d.total(DIAS)), p),
            ]
            .spacing(8),
            canvas(Grafico { puntos, p }).width(Fill).height(84),
            row![
                text!("hace {} d", dias - 1).size(11).color(p.secundario),
                space().width(Fill),
                text!("máx. {}", dinero(maximo))
                    .size(11)
                    .color(p.secundario),
                space().width(Fill),
                text("hoy").size(11).color(p.secundario),
            ],
            selector(
                [
                    ("7 días", semana, Aviso::Semana(true)),
                    ("30 días", !semana, Aviso::Semana(false)),
                ],
                p,
            ),
        ]
        .spacing(10),
        p,
    )
}

/// Área y línea con el gasto de cada día.
struct Grafico<'a> {
    puntos: &'a [u32],
    p: &'static Paleta,
}

impl canvas::Program<Aviso> for Grafico<'_> {
    type State = ();

    fn draw(
        &self,
        (): &(),
        renderer: &Renderer,
        _: &Theme,
        limites: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut marco = canvas::Frame::new(renderer, limites.size());
        let (ancho, alto) = (limites.width, limites.height);
        let base = alto - 1.0;
        marco.fill_rectangle(
            Point::new(0.0, base),
            iced::Size::new(ancho, 1.0),
            self.p.borde,
        );

        let maximo = self.puntos.iter().max().copied().unwrap_or(0).max(1) as f32;
        let paso = ancho / self.puntos.len().saturating_sub(1).max(1) as f32;
        // Deja aire arriba para que el trazo no se corte en el máximo.
        let en = |(i, valor): (usize, &u32)| {
            Point::new(
                i as f32 * paso,
                base - *valor as f32 / maximo * (base - 3.0),
            )
        };
        let trazar = |b: &mut canvas::path::Builder| {
            for (i, punto) in self.puntos.iter().enumerate().map(en).enumerate() {
                if i == 0 {
                    b.move_to(punto);
                } else {
                    b.line_to(punto);
                }
            }
        };
        let area = canvas::Path::new(|b| {
            trazar(b);
            b.line_to(Point::new(ancho, base));
            b.line_to(Point::new(0.0, base));
            b.close();
        });
        marco.fill(&area, self.p.verde.scale_alpha(0.16));
        marco.stroke(
            &canvas::Path::new(trazar),
            canvas::Stroke {
                line_join: canvas::LineJoin::Round,
                ..canvas::Stroke::default()
                    .with_color(self.p.verde)
                    .with_width(1.75)
            },
        );
        vec![marco.into_geometry()]
    }
}

fn cache<'a>(c: Contexto<'a>, datos: &'a Cache) -> Element<'a, Aviso> {
    let p = c.p;
    let sin = c.interfaz.sin_cache;
    let simulado = c.interfaz.aciertos.unwrap_or(datos.aciertos);
    tarjeta(
        "Caché",
        column![
            selector(
                [
                    ("Con caché", !sin, Aviso::SinCache(false)),
                    ("Sin caché", sin, Aviso::SinCache(true)),
                ],
                p,
            ),
            dato(
                "Total, 30 días",
                dinero(if sin { datos.sin } else { datos.real }),
                p.texto
            ),
            dato("Ahorro estimado", dinero(datos.ahorro()), p.verde),
            dato(
                "Aciertos, 7 días",
                format!("{}%", datos.aciertos_7d),
                p.texto
            ),
            slider(0..=100, simulado, Aviso::Aciertos)
                .style(move |_, estado| estilo_deslizador(estado, p)),
            dato(
                format!("Con {simulado}% de aciertos"),
                format!("{} al mes", dinero(datos.costo(simulado))),
                p.texto
            ),
            nota(
                "Simulación: supone que el ahorro crece en proporción a los aciertos.",
                p
            ),
        ]
        .spacing(10),
        p,
    )
}

fn modelos<'a>(d: &'a Detalle, p: &'static Paleta) -> Element<'a, Aviso> {
    let costos: Vec<u32> = d.modelos.iter().map(|m| m.costo.unwrap_or(0)).collect();
    let partes = porcentajes(&costos);
    let filas = d
        .modelos
        .iter()
        .zip(&partes)
        .zip(tonos(p))
        .map(|((m, parte), tono)| {
            column![
                row![
                    punto(tono),
                    text(&m.nombre).size(12).font(INTER_FUERTE),
                    text!("{parte}%").size(12).color(p.secundario),
                    space().width(Fill),
                    text(m.costo.map_or_else(|| "sin precio".into(), dinero))
                        .size(12)
                        .font(MONO),
                ]
                .spacing(8)
                .align_y(Center),
                linea(
                    format!(
                        "Entrada {} · Salida {}",
                        abreviar(m.entrada),
                        abreviar(m.salida)
                    ),
                    p
                ),
            ]
            .spacing(3)
            .into()
        });
    tarjeta(
        "Modelos, 30 días",
        column![
            reparto(costos.iter().copied().zip(tonos(p))),
            Column::with_children(filas).spacing(10),
        ]
        .spacing(10),
        p,
    )
}

/// Los proyectos más recientes, con acceso a la vista completa.
pub fn proyectos<'a>(
    lista: impl IntoIterator<Item = &'a Proyecto>,
    filtro: Option<Proveedor>,
    p: &'static Paleta,
) -> Element<'a, Aviso> {
    let mut lista: Vec<_> = lista.into_iter().collect();
    lista.sort_by_key(|x| x.hace_min());
    let filas = lista.into_iter().take(5).map(|x| {
        column![
            row![
                text(&x.nombre).size(12).font(INTER_FUERTE).width(Fill),
                text(dinero(x.costo)).size(12).font(MONO),
            ],
            linea(&x.ruta, p),
            linea(
                format!(
                    "{} · {} tokens · {}",
                    plural(x.sesiones, "sesión", "sesiones"),
                    abreviar(x.tokens),
                    hace(x.hace_min())
                ),
                p
            ),
        ]
        .spacing(3)
        .into()
    });
    tarjeta(
        "Proyectos",
        column![
            Column::with_children(filas).spacing(12),
            pulsador("Ver todo", Some(Aviso::Ir(Seccion::Proyectos(filtro))), p),
        ]
        .spacing(12),
        p,
    )
}

fn estimacion(c: Contexto<'_>) -> Element<'_, Aviso> {
    let p = c.p;
    let campos = &c.interfaz.campos;
    let campo = |etiqueta, ejemplo, valor, aviso: fn(String) -> Aviso| {
        row![
            text(etiqueta).size(12).width(Fill),
            text_input(ejemplo, valor)
                .on_input(aviso)
                .on_submit(Aviso::Calibrar)
                .width(92)
                .size(12)
                .padding([6, 8])
                .font(MONO)
                .style(move |_, estado| estilo_campo(estado, p)),
        ]
        .spacing(8)
        .align_y(Center)
    };
    let resultado: Element<'_, Aviso> = match (c.interfaz.error, c.prefs.cursor) {
        (Some(error), _) => text(error).size(12).color(p.ambar).into(),
        (None, None) => nota("Sin calibrar.", p),
        (None, Some(calibracion)) => match calibracion.resumen(c.hoy) {
            None => text("Empezó otro ciclo: vuelve a calibrar.")
                .size(12)
                .color(p.ambar)
                .into(),
            Some(r) => {
                let color = if r.proyeccion > 100 { p.ambar } else { p.verde };
                let mut filas = Column::new()
                    .spacing(8)
                    .push(dato(
                        "Ciclo",
                        format!("día {} de {}", r.dia, r.dias),
                        p.texto,
                    ))
                    .push(dato(
                        "Al cierre, a este ritmo",
                        format!("{}%", r.proyeccion),
                        color,
                    ));
                if let Some((usados, limite)) = r.prompts {
                    filas = filas.push(dato(
                        "Prompts aproximados",
                        format!("{usados} de {limite}"),
                        p.texto,
                    ));
                }
                filas.into()
            }
        },
    };
    tarjeta(
        "Estimación de Cursor",
        column![
            nota(
                "Copia aquí el porcentaje que ves en tu panel de Cursor. LumeQuota calcula el \
                 ritmo en tu equipo: no lee tu sesión, no hace scraping ni llama a Cursor.",
                p
            ),
            campo(
                "Uso actual del panel (%)",
                "45",
                &campos.uso,
                Aviso::CampoUso
            ),
            campo(
                "Límite de prompts (opcional)",
                "500",
                &campos.limite,
                Aviso::CampoLimite
            ),
            campo(
                "Día de inicio del ciclo",
                "1",
                &campos.inicio,
                Aviso::CampoInicio
            ),
            pulsador("Calibrar", Some(Aviso::Calibrar), p),
            resultado,
        ]
        .spacing(10),
        p,
    )
}
