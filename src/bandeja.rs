//! Ícono de bandeja: `tray-icon` en Windows y macOS, `ksni` (D-Bus) en Linux.

use iced::futures::channel::mpsc::UnboundedSender;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orden {
    AlternarPanel,
    AlternarPildora,
    Salir,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Visible {
    pub panel: bool,
    pub pildora: bool,
}

impl Visible {
    fn etiqueta(self, orden: Orden) -> &'static str {
        match orden {
            Orden::AlternarPanel if self.panel => "Ocultar panel",
            Orden::AlternarPanel => "Mostrar panel",
            Orden::AlternarPildora if self.pildora => "Ocultar píldora",
            Orden::AlternarPildora => "Mostrar píldora",
            Orden::Salir => "Salir",
        }
    }
}

pub use sistema::Bandeja;

#[cfg(not(target_os = "linux"))]
mod sistema {
    use super::*;
    use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
    use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

    pub struct Bandeja {
        panel: MenuItem,
        pildora: MenuItem,
        // Al soltarlo, el ícono desaparece.
        _icono: TrayIcon,
    }

    impl Bandeja {
        /// Debe llamarse en el hilo principal con el bucle de eventos en marcha.
        pub fn crear(
            visible: Visible,
            canal: UnboundedSender<Orden>,
        ) -> Result<Self, Box<dyn std::error::Error>> {
            let nuevo = |orden| MenuItem::new(visible.etiqueta(orden), true, None);
            let panel = nuevo(Orden::AlternarPanel);
            let pildora = nuevo(Orden::AlternarPildora);
            let salir = nuevo(Orden::Salir);
            let menu =
                Menu::with_items(&[&panel, &pildora, &PredefinedMenuItem::separator(), &salir])?;

            let ids = [
                (panel.id().clone(), Orden::AlternarPanel),
                (pildora.id().clone(), Orden::AlternarPildora),
                (salir.id().clone(), Orden::Salir),
            ];
            MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |evento: MenuEvent| {
                if let Some((_, orden)) = ids.iter().find(|(id, _)| *id == evento.id) {
                    // Si el receptor ya no existe, la app se está cerrando.
                    let _ = canal.unbounded_send(*orden);
                }
            })));

            let icono = TrayIconBuilder::new()
                .with_tooltip("LumeQuota")
                .with_icon(Icon::from_rgba(crate::iconos::bandeja(32), 32, 32)?)
                .with_menu(Box::new(menu))
                .build()?;
            Ok(Self {
                panel,
                pildora,
                _icono: icono,
            })
        }

        pub fn actualizar(&self, visible: Visible) {
            self.panel.set_text(visible.etiqueta(Orden::AlternarPanel));
            self.pildora
                .set_text(visible.etiqueta(Orden::AlternarPildora));
        }
    }
}

#[cfg(target_os = "linux")]
mod sistema {
    use super::*;
    use ksni::menu::StandardItem;
    use ksni::{Handle, Icon, MenuItem, Tray, TrayMethods};

    #[derive(Clone)]
    pub struct Bandeja(Handle<Icono>);

    struct Icono {
        visible: Visible,
        canal: UnboundedSender<Orden>,
        imagen: Icon,
    }

    impl Bandeja {
        pub async fn crear(
            visible: Visible,
            canal: UnboundedSender<Orden>,
        ) -> Result<Self, ksni::Error> {
            let mut datos = crate::iconos::bandeja(32);
            for pixel in datos.as_chunks_mut::<4>().0 {
                pixel.rotate_right(1); // RGBA a ARGB
            }
            let imagen = Icon {
                width: 32,
                height: 32,
                data: datos,
            };
            Icono {
                visible,
                canal,
                imagen,
            }
            // Si el escritorio aún no tiene bandeja, aparecerá cuando la haya.
            .assume_sni_available(true)
            .spawn()
            .await
            .map(Self)
        }

        pub async fn actualizar(self, visible: Visible) {
            // `None` solo significa que el servicio ya terminó.
            let _ = self.0.update(|icono| icono.visible = visible).await;
        }
    }

    impl Icono {
        fn opcion(&self, orden: Orden) -> MenuItem<Self> {
            StandardItem {
                label: self.visible.etiqueta(orden).into(),
                activate: Box::new(move |icono: &mut Self, _token| icono.enviar(orden)),
                ..StandardItem::default()
            }
            .into()
        }

        fn enviar(&self, orden: Orden) {
            // Si el receptor ya no existe, la app se está cerrando.
            let _ = self.canal.unbounded_send(orden);
        }
    }

    impl Tray for Icono {
        fn id(&self) -> String {
            "lumequota".into()
        }

        fn title(&self) -> String {
            "LumeQuota".into()
        }

        fn icon_pixmap(&self) -> Vec<Icon> {
            vec![self.imagen.clone()]
        }

        fn activate(&mut self, _x: i32, _y: i32, _token: Option<String>) {
            self.enviar(Orden::AlternarPanel);
        }

        fn menu(&self) -> Vec<MenuItem<Self>> {
            vec![
                self.opcion(Orden::AlternarPanel),
                self.opcion(Orden::AlternarPildora),
                MenuItem::Separator,
                self.opcion(Orden::Salir),
            ]
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_menu_describe_la_accion_y_no_el_estado() {
        let v = Visible {
            panel: true,
            pildora: false,
        };
        assert_eq!(v.etiqueta(Orden::AlternarPanel), "Ocultar panel");
        assert_eq!(v.etiqueta(Orden::AlternarPildora), "Mostrar píldora");
    }
}
