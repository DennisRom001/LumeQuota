//! Distingue clic de arrastre. Trabaja siempre en coordenadas de pantalla.

use iced::{Point, Vector};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fin {
    Clic,
    /// Posición de la ventana al soltar.
    Soltada(Point),
}

#[derive(Debug, Clone, Copy)]
struct Pulsacion {
    inicio: Point,
    agarre: Vector,
    ventana: Point,
    arrastrando: bool,
}

#[derive(Debug, Default)]
pub struct Gesto(Option<Pulsacion>);

/// Desplazamiento, en puntos, a partir del cual deja de ser un clic.
pub const UMBRAL: f32 = 4.0;

impl Gesto {
    pub fn pulsar(&mut self, cursor: Point, ventana: Point) {
        self.0 = Some(Pulsacion {
            inicio: cursor,
            agarre: cursor - ventana,
            ventana,
            arrastrando: false,
        });
    }

    /// Nueva posición de la ventana si se está arrastrando.
    pub fn mover(&mut self, cursor: Point, umbral: f32) -> Option<Point> {
        let p = self.0.as_mut()?;
        p.arrastrando |= cursor.distance(p.inicio) >= umbral;
        if !p.arrastrando {
            return None;
        }
        let destino = cursor - p.agarre;
        (destino != p.ventana).then(|| {
            p.ventana = destino;
            destino
        })
    }

    /// Termina donde esté el cursor: winit descarta en Windows los movimientos
    /// que no cambian la posición relativa a la ventana, y como la ventana sigue
    /// al cursor, el último paso puede no haber llegado. Un clic sigue siéndolo
    /// aunque el cursor se haya alejado después de soltar.
    pub fn soltar(&mut self, cursor: Point) -> Option<Fin> {
        self.0.take().map(|p| {
            if p.arrastrando {
                Fin::Soltada(cursor - p.agarre)
            } else {
                Fin::Clic
            }
        })
    }

    pub fn activo(&self) -> bool {
        self.0.is_some()
    }

    pub fn cancelar(&mut self) {
        self.0 = None;
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const VENTANA: Point = Point::new(100.0, 50.0);

    fn pulsado() -> Gesto {
        let mut g = Gesto::default();
        g.pulsar(Point::new(110.0, 60.0), VENTANA);
        g
    }

    #[test]
    fn pulsar_y_soltar_es_un_clic() {
        assert_eq!(pulsado().soltar(Point::new(110.0, 60.0)), Some(Fin::Clic));
    }

    #[test]
    fn un_temblor_sigue_siendo_un_clic() {
        let mut g = pulsado();
        assert_eq!(g.mover(Point::new(112.0, 62.0), UMBRAL), None);
        assert_eq!(g.soltar(Point::new(112.0, 62.0)), Some(Fin::Clic));
    }

    #[test]
    fn pasado_el_umbral_arrastra_y_conserva_el_agarre() {
        let mut g = pulsado();
        let destino = Point::new(130.0, 50.0);
        assert_eq!(g.mover(Point::new(140.0, 60.0), UMBRAL), Some(destino));
        assert_eq!(
            g.soltar(Point::new(140.0, 60.0)),
            Some(Fin::Soltada(destino))
        );
    }

    #[test]
    fn volver_al_origen_no_lo_convierte_en_clic() {
        let mut g = pulsado();
        g.mover(Point::new(140.0, 60.0), UMBRAL);
        assert_eq!(g.mover(Point::new(110.0, 60.0), UMBRAL), Some(VENTANA));
        assert_eq!(
            g.soltar(Point::new(110.0, 60.0)),
            Some(Fin::Soltada(VENTANA))
        );
    }

    #[test]
    fn al_soltar_recupera_un_ultimo_movimiento_perdido() {
        let mut g = pulsado();
        g.mover(Point::new(140.0, 60.0), UMBRAL);
        let fin = g.soltar(Point::new(160.0, 75.0));
        assert_eq!(fin, Some(Fin::Soltada(Point::new(150.0, 65.0))));
    }

    #[test]
    fn alejarse_tras_soltar_no_convierte_el_clic_en_arrastre() {
        assert_eq!(pulsado().soltar(Point::new(300.0, 60.0)), Some(Fin::Clic));
    }

    #[test]
    fn no_repite_una_posicion_ya_pedida() {
        let mut g = pulsado();
        assert!(g.mover(Point::new(140.0, 60.0), UMBRAL).is_some());
        assert_eq!(g.mover(Point::new(140.0, 60.0), UMBRAL), None);
    }

    #[test]
    fn mover_o_soltar_sin_pulsar_no_hace_nada() {
        let mut g = Gesto::default();
        assert_eq!(g.mover(Point::new(500.0, 0.0), UMBRAL), None);
        assert_eq!(g.soltar(Point::ORIGIN), None);
    }

    #[test]
    fn cancelar_descarta_la_pulsacion() {
        let mut g = pulsado();
        g.cancelar();
        assert_eq!(g.soltar(Point::ORIGIN), None);
    }
}
