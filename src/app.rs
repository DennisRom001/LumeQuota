//! Coordina píldora, panel, bandeja y preferencias.

use std::time::Duration;

use iced::futures::channel::{mpsc, oneshot};
use iced::widget::operation::{self, AbsoluteOffset};
use iced::window::{self, Id, Level, Position};
use iced::{Color, Element, Point, Rectangle, Size, Subscription, Task, system, theme};

use crate::actualizaciones::{self, Estado};
use crate::bandeja::{Bandeja, Orden, Visible};
use crate::cuotas::{self, Cuotas, Lectura};
use crate::datos::{self, Conexion, Detalle};
use crate::enlaces::{self, Enlace};
use crate::estimacion::{self, Campos, Dia};
use crate::instalador::{self, Motivo, Paso};
use crate::modelo::{self, Cuenta, Proveedor};
use crate::panel::{self, Aviso, Contexto, Interfaz, Seccion};
use crate::pantalla;
use crate::pildora;
use crate::plataforma::{self, Clase};
use crate::prefs::Prefs;
use crate::registros::{self, Lector};
use crate::tema::Paleta;

pub enum Mensaje {
    Iniciar,
    #[cfg(target_os = "linux")]
    BandejaLista(Option<Bandeja>),
    Bandeja(Orden),
    TemaSistema(theme::Mode),
    /// Una ventana recién creada, aún oculta, con las áreas de pantalla.
    Creada(Id, f32, Vec<Rectangle>),
    Cerrada(Id),
    Pildora(pildora::Aviso),
    Ajustar(Point, f32, Vec<Rectangle>),
    AbrirPanel(f32, Vec<Rectangle>),
    Panel(panel::Aviso),
    Version(Estado),
    Descarga(Paso),
    /// Vuelve el lector, que recuerda hasta dónde leyó.
    Leido(Box<Lector>, Option<Detalle>),
    Redimensionada(Id, Size),
    Cuota(Proveedor, Lectura),
    /// Toca mirar si algún porcentaje se quedó viejo.
    Minuto,
}

pub struct App {
    prefs: Prefs,
    /// Con `--ejemplo` todo es inventado y no se lee nada.
    ejemplo: bool,
    /// `None` si no hay carpeta que leer o mientras se lee.
    lector: Option<Box<Lector>>,
    cuotas: Cuotas,
    cuentas: Vec<Cuenta>,
    datos: Vec<Detalle>,
    hoy: Dia,
    sistema_claro: bool,
    pildora: Option<Id>,
    posicion: Point,
    escala: f32,
    areas: Vec<Rectangle>,
    panel: Option<Id>,
    tamano_panel: Size,
    /// El tamaño mínimo con el que está abierto el panel.
    compacto: Size,
    interfaz: Interfaz,
    version: Estado,
    bandeja: Option<Bandeja>,
}

impl App {
    pub fn nueva() -> (Self, Task<Mensaje>) {
        let ejemplo = std::env::args().any(|a| a == "--ejemplo");
        let mut app = Self {
            prefs: Prefs::leer(),
            ejemplo,
            lector: registros::carpeta().map(|c| Box::new(Lector::nuevo(c))),
            cuotas: Cuotas::nuevas(),
            cuentas: Vec::new(),
            datos: if ejemplo {
                datos::ejemplo()
            } else {
                datos::vacios()
            },
            hoy: estimacion::hoy(),
            sistema_claro: false,
            pildora: None,
            posicion: Point::ORIGIN,
            escala: 1.0,
            areas: Vec::new(),
            panel: None,
            tamano_panel: Size::ZERO,
            compacto: Size::ZERO,
            interfaz: Interfaz::default(),
            version: Estado::default(),
            bandeja: None,
        };
        app.estimar();
        // La bandeja y las ventanas nativas exigen el bucle ya en marcha.
        (app, Task::done(Mensaje::Iniciar))
    }

    pub fn actualizar(&mut self, mensaje: Mensaje) -> Task<Mensaje> {
        match mensaje {
            Mensaje::Iniciar => {
                plataforma::iniciar();
                instalador::limpiar();
                let pildora = self.mostrar_pildora();
                let buscar = if self.prefs.buscar_al_abrir {
                    self.buscar_version()
                } else {
                    Task::none()
                };
                Task::batch([
                    pildora,
                    buscar,
                    self.leer(),
                    self.consultar(true),
                    self.crear_bandeja(),
                    system::theme().map(Mensaje::TemaSistema),
                ])
            }
            #[cfg(target_os = "linux")]
            Mensaje::BandejaLista(bandeja) => {
                self.bandeja = bandeja;
                self.sincronizar_bandeja()
            }
            Mensaje::Bandeja(Orden::AlternarPanel) => self.alternar_panel(),
            Mensaje::Bandeja(Orden::AlternarPildora) => self.alternar_pildora(),
            Mensaje::Bandeja(Orden::Salir) => {
                self.recordar_tamano();
                iced::exit()
            }
            Mensaje::TemaSistema(modo) => {
                // `None` es «sin dato»: iced lo emite en Linux al crear ventanas.
                match modo {
                    theme::Mode::Light => self.sistema_claro = true,
                    theme::Mode::Dark => self.sistema_claro = false,
                    theme::Mode::None => {}
                }
                Task::none()
            }
            Mensaje::Creada(id, escala, areas) => self.colocar(id, escala, areas),
            Mensaje::Cerrada(id) => {
                if self.panel == Some(id) {
                    self.recordar_tamano();
                    self.panel = None;
                } else if self.pildora == Some(id) {
                    self.pildora = None;
                }
                self.sincronizar_bandeja()
            }
            Mensaje::Pildora(aviso) => self.pildora(aviso),
            Mensaje::Ajustar(p, escala, areas) => {
                self.escala = escala;
                self.areas = areas;
                let destino = pantalla::ajustar(p, pildora::TAMANO, &self.areas, 1.0);
                self.recordar(destino);
                self.pildora
                    .map_or(Task::none(), |id| window::move_to(id, destino))
            }
            Mensaje::AbrirPanel(escala, areas) => {
                self.escala = escala;
                self.areas = areas;
                self.abrir_panel()
            }
            Mensaje::Panel(aviso) => self.panel(aviso),
            Mensaje::Redimensionada(id, tamano) => {
                if self.panel == Some(id) {
                    self.tamano_panel = tamano;
                }
                Task::none()
            }
            Mensaje::Leido(lector, detalle) => {
                self.lector = Some(lector);
                self.interfaz.leyendo = false;
                let detalle = detalle
                    .unwrap_or_else(|| datos::vacio(Proveedor::Claude, Conexion::SinRegistros));
                if let Some(d) = self
                    .datos
                    .iter_mut()
                    .find(|d| d.proveedor == detalle.proveedor)
                {
                    *d = detalle;
                }
                self.estimar();
                Task::none()
            }
            Mensaje::Cuota(proveedor, lectura) => {
                self.cuotas.terminar(proveedor, lectura, registros::ahora());
                self.estimar();
                self.ajustar_panel()
            }
            Mensaje::Minuto => {
                self.estimar();
                Task::batch([self.consultar(false), self.ajustar_panel()])
            }
            Mensaje::Version(estado) => {
                self.version = estado;
                Task::none()
            }
            Mensaje::Descarga(paso) => self.descarga(paso),
        }
    }

    pub fn vista(&self, id: Id) -> Element<'_, Mensaje> {
        if self.panel == Some(id) {
            panel::vista(Contexto {
                cuentas: &self.cuentas,
                datos: &self.datos,
                cuotas: (!self.ejemplo).then_some(&self.cuotas),
                ahora: registros::ahora(),
                interfaz: &self.interfaz,
                prefs: &self.prefs,
                ejemplo: self.ejemplo,
                version: &self.version,
                hoy: self.hoy,
                ancho: self.tamano_panel.width,
                p: self.paleta(),
            })
            .map(Mensaje::Panel)
        } else {
            pildora::vista(&self.cuentas, self.paleta(), self.escala).map(Mensaje::Pildora)
        }
    }

    pub fn eventos(&self) -> Subscription<Mensaje> {
        Subscription::batch([
            window::close_events().map(Mensaje::Cerrada),
            window::resize_events().map(|(id, t)| Mensaje::Redimensionada(id, t)),
            system::theme_changes().map(Mensaje::TemaSistema),
            iced::time::every(Duration::from_secs(60)).map(|_| Mensaje::Minuto),
        ])
    }

    pub fn estilo(&self, _: &iced::Theme) -> theme::Style {
        theme::Style {
            background_color: Color::TRANSPARENT,
            text_color: self.paleta().texto,
        }
    }

    fn paleta(&self) -> &'static Paleta {
        self.prefs.tema.paleta(self.sistema_claro)
    }

    fn buscar_version(&mut self) -> Task<Mensaje> {
        if self.version == Estado::Buscando {
            return Task::none();
        }
        self.version = Estado::Buscando;
        Task::future(async {
            let estado = tokio::task::spawn_blocking(actualizaciones::buscar).await;
            Mensaje::Version(estado.unwrap_or(Estado::Fallo))
        })
    }

    fn instalar(&mut self) -> Task<Mensaje> {
        let (Estado::Disponible(oferta) | Estado::Fallida(oferta, _)) = &self.version else {
            return Task::none();
        };
        let oferta = oferta.clone();
        self.version = Estado::Descargando(oferta.clone(), 0);
        let (envio, recepcion) = mpsc::unbounded();
        std::thread::spawn(move || {
            instalador::preparar(&oferta, |paso| {
                let _ = envio.unbounded_send(paso);
            });
        });
        Task::run(recepcion, Mensaje::Descarga)
    }

    fn descarga(&mut self, paso: Paso) -> Task<Mensaje> {
        let Estado::Descargando(oferta, _) = &self.version else {
            return Task::none();
        };
        let oferta = oferta.clone();
        let motivo = match paso {
            Paso::Avance(porcentaje) => {
                self.version = Estado::Descargando(oferta, porcentaje);
                return Task::none();
            }
            Paso::Lista(preparada) => {
                // Antes de lanzarla: la versión nueva lee las preferencias al abrirse.
                self.recordar_tamano();
                match preparada.lanzar() {
                    Ok(()) => return iced::exit(),
                    Err(error) => eprintln!("LumeQuota: no se pudo instalar: {error}"),
                }
                Motivo::Instalacion
            }
            Paso::Fallo(motivo) => motivo,
        };
        // Sin conexión, la página tampoco serviría.
        if motivo != Motivo::Descarga {
            enlaces::abrir(Enlace::Versiones);
        }
        self.version = Estado::Fallida(oferta, motivo);
        Task::none()
    }

    /// Lee los registros nuevos fuera del hilo de la interfaz.
    fn leer(&mut self) -> Task<Mensaje> {
        if self.ejemplo {
            return Task::none();
        }
        let Some(mut lector) = self.lector.take() else {
            return Task::none();
        };
        self.interfaz.leyendo = true;
        Task::future(async {
            tokio::task::spawn_blocking(move || {
                let detalle = lector.leer(registros::ahora());
                Mensaje::Leido(lector, detalle)
            })
            .await
        })
        .then(|r| r.map_or_else(|_| Task::none(), Task::done))
    }

    /// Pregunta los límites que toquen. Con `ya`, todos.
    fn consultar(&mut self, ya: bool) -> Task<Mensaje> {
        if self.ejemplo {
            return Task::none();
        }
        let ahora = registros::ahora();
        Task::batch(Cuotas::PROVEEDORES.map(|v| {
            if self.cuotas.empezar(v, ahora, ya) {
                preguntar(v, cuotas::leer)
            } else {
                Task::none()
            }
        }))
    }

    fn conectar(&mut self, proveedor: Proveedor) -> Task<Mensaje> {
        if self.ejemplo || !self.cuotas.empezar(proveedor, registros::ahora(), true) {
            return Task::none();
        }
        self.cuotas.conectando(proveedor);
        self.estimar();
        Task::batch([self.ajustar_panel(), preguntar(proveedor, cuotas::conectar)])
    }

    // --- Píldora ---

    fn mostrar_pildora(&mut self) -> Task<Mensaje> {
        let (id, abrir) = window::open(ajustes_ventana(
            pildora::TAMANO,
            self.prefs.posicion.unwrap_or(Point::ORIGIN),
        ));
        self.pildora = Some(id);
        abrir.then(|id| consultar(id, Clase::Pildora, move |e, a| Mensaje::Creada(id, e, a)))
    }

    fn alternar_pildora(&mut self) -> Task<Mensaje> {
        let tarea = match self.pildora.take() {
            Some(id) => window::close(id),
            None => self.mostrar_pildora(),
        };
        Task::batch([tarea, self.sincronizar_bandeja()])
    }

    fn pildora(&mut self, aviso: pildora::Aviso) -> Task<Mensaje> {
        match aviso {
            pildora::Aviso::Clic => self.alternar_panel(),
            pildora::Aviso::Mover(p) => self
                .pildora
                .map_or(Task::none(), |id| window::move_to(id, p)),
            pildora::Aviso::Soltada(p) => self.pildora.map_or(Task::none(), |id| {
                consultar(id, Clase::Pildora, move |e, a| Mensaje::Ajustar(p, e, a))
            }),
        }
    }

    fn recordar(&mut self, posicion: Point) {
        self.posicion = posicion;
        self.prefs.posicion = Some(posicion);
        self.guardar();
    }

    fn guardar(&self) {
        if let Err(error) = self.prefs.guardar() {
            eprintln!("LumeQuota: no se pudieron guardar las preferencias: {error}");
        }
    }

    // --- Panel ---

    fn panel(&mut self, aviso: Aviso) -> Task<Mensaje> {
        let i = &mut self.interfaz;
        match aviso {
            Aviso::Ir(seccion) => {
                i.ir(seccion);
                return al_principio();
            }
            Aviso::Volver => {
                i.volver();
                return al_principio();
            }
            Aviso::Historial(proveedor) => {
                i.por_sesiones = true;
                i.ir(Seccion::Proyectos(Some(proveedor)));
                return al_principio();
            }
            Aviso::Estirar(lado) => {
                return self
                    .panel
                    .map_or(Task::none(), |id| window::drag_resize(id, lado));
            }
            Aviso::Tema(tema) => {
                self.prefs.tema = tema;
                self.guardar();
            }
            Aviso::Conectar(proveedor) => return self.conectar(proveedor),
            Aviso::BuscarAlAbrir(activo) => {
                self.prefs.buscar_al_abrir = activo;
                self.guardar();
            }
            Aviso::Buscar => return self.buscar_version(),
            Aviso::Instalar => return self.instalar(),
            Aviso::Abrir(enlace) => enlaces::abrir(enlace),
            Aviso::Actualizar if self.ejemplo => i.actualizar_pulsado = true,
            Aviso::Actualizar => return Task::batch([self.leer(), self.consultar(true)]),
            Aviso::Semana(semana) => i.semana = semana,
            Aviso::SinCache(sin) => i.sin_cache = sin,
            Aviso::Aciertos(aciertos) => i.aciertos = Some(aciertos),
            Aviso::PorSesiones(si) => i.por_sesiones = si,
            Aviso::CampoUso(texto) => i.campos.uso = texto,
            Aviso::CampoLimite(texto) => i.campos.limite = texto,
            Aviso::CampoInicio(texto) => i.campos.inicio = texto,
            Aviso::Calibrar => match i.campos.validar(estimacion::hoy()) {
                Ok(calibracion) => {
                    i.error = None;
                    self.prefs.cursor = Some(calibracion);
                    self.guardar();
                    self.estimar();
                }
                Err(error) => i.error = Some(error),
            },
        }
        Task::none()
    }

    /// Actualiza la fecha y las tarjetas, con la calibración vigente de Cursor.
    fn estimar(&mut self) {
        self.hoy = estimacion::hoy();
        self.cuentas = if self.ejemplo {
            modelo::ejemplo(self.hoy)
        } else {
            let local = estimacion::local(registros::ahora());
            self.datos
                .iter()
                .map(|d| Cuenta::de(d, self.cuotas.de(d.proveedor), local))
                .collect()
        };
        let resumen = self.prefs.cursor.and_then(|c| c.resumen(self.hoy));
        let cursor = self
            .cuentas
            .iter_mut()
            .find(|c| c.proveedor == Proveedor::Cursor);
        if let Some((cuenta, resumen)) = cursor.zip(resumen) {
            cuenta.estimar(&resumen, self.hoy);
        }
    }

    /// Guarda el tamaño del panel al cerrarlo, no en cada paso al estirarlo.
    fn recordar_tamano(&mut self) {
        let actual = (!self.esta_compacto()).then_some(self.tamano_panel);
        if self.panel.is_some() && self.prefs.panel != actual {
            self.prefs.panel = actual;
            self.guardar();
        }
    }

    /// La escala de la pantalla puede desviar el tamaño en fracciones de punto.
    fn esta_compacto(&self) -> bool {
        let (a, b) = (self.tamano_panel, self.compacto);
        (a.width - b.width).abs() < 1.5 && (a.height - b.height).abs() < 1.5
    }

    /// Las tarjetas pueden crecer con el panel abierto, al llegar los límites.
    fn ajustar_panel(&mut self) -> Task<Mensaje> {
        let compacto = panel::tamano(&self.cuentas);
        let Some(id) = self.panel.filter(|_| compacto != self.compacto) else {
            return Task::none();
        };
        let seguia = self.esta_compacto();
        self.compacto = compacto;
        let minimo = window::set_min_size(id, Some(compacto));
        if !seguia {
            return minimo;
        }
        self.tamano_panel = compacto;
        let (tamano, posicion) = self.lugar_panel();
        Task::batch([
            minimo,
            window::resize(id, tamano),
            window::move_to(id, posicion),
        ])
    }

    fn alternar_panel(&mut self) -> Task<Mensaje> {
        if let Some(id) = self.panel {
            self.recordar_tamano();
            self.panel = None;
            return Task::batch([window::close(id), self.sincronizar_bandeja()]);
        }
        match self.pildora {
            Some(id) => consultar(id, Clase::Pildora, Mensaje::AbrirPanel),
            None => self.abrir_panel(),
        }
    }

    fn lugar_panel(&self) -> (Size, Point) {
        let minimo = panel::tamano(&self.cuentas);
        let tamano = pantalla::acotar(
            self.prefs.panel.unwrap_or(minimo),
            minimo,
            self.posicion,
            &self.areas,
        );
        let ancla = Rectangle::new(self.posicion, pildora::TAMANO);
        (tamano, pantalla::junto_a(ancla, tamano, &self.areas))
    }

    fn abrir_panel(&mut self) -> Task<Mensaje> {
        if self.panel.is_some() {
            return Task::none();
        }
        let leyendo = self.interfaz.leyendo;
        self.interfaz = Interfaz::default();
        self.interfaz.leyendo = leyendo;
        let leer = Task::batch([self.leer(), self.consultar(false)]);
        self.interfaz.campos = Campos::desde(self.prefs.cursor);
        self.estimar();
        let (tamano, posicion) = self.lugar_panel();
        self.tamano_panel = tamano;
        self.compacto = panel::tamano(&self.cuentas);
        let (id, abrir) = window::open(window::Settings {
            resizable: true,
            min_size: Some(self.compacto),
            ..ajustes_ventana(tamano, posicion)
        });
        self.panel = Some(id);
        Task::batch([
            leer,
            abrir.then(|id| consultar(id, Clase::Panel, move |e, a| Mensaje::Creada(id, e, a))),
            self.sincronizar_bandeja(),
        ])
    }

    fn colocar(&mut self, id: Id, escala: f32, areas: Vec<Rectangle>) -> Task<Mensaje> {
        self.escala = escala;
        self.areas = areas;
        let posicion = if self.panel == Some(id) {
            self.lugar_panel().1
        } else if self.pildora == Some(id) {
            self.posicion = match self.prefs.posicion {
                Some(p) => pantalla::ajustar(p, pildora::TAMANO, &self.areas, 1.0),
                None => pantalla::inicial(pildora::TAMANO, &self.areas, 1.0),
            };
            self.posicion
        } else {
            return Task::none(); // Se cerró antes de llegar a mostrarse.
        };
        Task::batch([
            window::move_to(id, posicion),
            window::set_mode(id, window::Mode::Windowed),
        ])
    }

    // --- Bandeja ---

    fn visible(&self) -> Visible {
        Visible {
            panel: self.panel.is_some(),
            pildora: self.pildora.is_some(),
        }
    }

    fn crear_bandeja(&mut self) -> Task<Mensaje> {
        let (envio, recepcion) = mpsc::unbounded();
        let ordenes = Task::stream(recepcion).map(Mensaje::Bandeja);
        let visible = self.visible();
        #[cfg(target_os = "linux")]
        let crear = Task::future(async move {
            let bandeja = Bandeja::crear(visible, envio)
                .await
                .inspect_err(|error| eprintln!("LumeQuota: sin ícono de bandeja: {error}"));
            Mensaje::BandejaLista(bandeja.ok())
        });
        #[cfg(not(target_os = "linux"))]
        let crear = {
            self.bandeja = Bandeja::crear(visible, envio)
                .inspect_err(|error| eprintln!("LumeQuota: sin ícono de bandeja: {error}"))
                .ok();
            Task::none()
        };
        Task::batch([crear, ordenes])
    }

    fn sincronizar_bandeja(&self) -> Task<Mensaje> {
        let Some(bandeja) = &self.bandeja else {
            return Task::none();
        };
        #[cfg(target_os = "linux")]
        return Task::future(bandeja.clone().actualizar(self.visible())).discard();
        #[cfg(not(target_os = "linux"))]
        {
            bandeja.actualizar(self.visible());
            Task::none()
        }
    }
}

/// En un hilo suelto, no en los de Tokio: al salir, Tokio esperaría a que el
/// usuario terminara de iniciar sesión.
fn preguntar(proveedor: Proveedor, como: fn(Proveedor) -> Lectura) -> Task<Mensaje> {
    let (envio, recepcion) = oneshot::channel();
    std::thread::spawn(move || {
        let _ = envio.send(como(proveedor));
    });
    Task::future(async move {
        let lectura = recepcion.await;
        Mensaje::Cuota(
            proveedor,
            lectura.unwrap_or(Lectura::Fallo("No se pudo consultar")),
        )
    })
}

fn al_principio() -> Task<Mensaje> {
    operation::scroll_to(panel::CONTENIDO, AbsoluteOffset { x: 0.0, y: 0.0 })
}

/// Prepara la ventana y entrega su escala y las áreas útiles.
fn consultar(
    id: Id,
    clase: Clase,
    listo: impl Fn(f32, Vec<Rectangle>) -> Mensaje + Clone + Send + 'static,
) -> Task<Mensaje> {
    window::scale_factor(id).then(move |escala| {
        let listo = listo.clone();
        window::run(id, move |v| plataforma::preparar(v, clase, escala))
            .map(move |areas| listo(escala, areas))
    })
}

fn ajustes_ventana(tamano: Size, posicion: Point) -> window::Settings {
    #[allow(unused_mut)]
    let mut ajustes = window::Settings {
        size: tamano,
        position: Position::Specific(posicion),
        // Se muestra cuando ya está preparada y en su sitio.
        visible: false,
        resizable: false,
        decorations: false,
        transparent: true,
        level: Level::AlwaysOnTop,
        ..window::Settings::default()
    };
    #[cfg(target_os = "linux")]
    {
        ajustes.platform_specific.application_id = "lumequota".into();
    }
    #[cfg(target_os = "windows")]
    {
        use window::settings::platform::CornerPreference;
        ajustes.platform_specific.skip_taskbar = true;
        ajustes.platform_specific.drag_and_drop = false;
        ajustes.platform_specific.corner_preference = CornerPreference::DoNotRound;
    }
    ajustes
}
