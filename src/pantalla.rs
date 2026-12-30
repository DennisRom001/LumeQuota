//! Dónde colocar la píldora y el panel respecto a las áreas útiles.

use iced::{Point, Rectangle, Size};

/// Separación que se deja con el borde de la pantalla.
pub const MARGEN: f32 = 8.0;
/// Distancia al borde desde la que la píldora se pega.
pub const IMAN: f32 = 28.0;
/// Hueco entre la píldora y el panel.
const HUECO: f32 = 8.0;

/// Área que contiene el centro del rectángulo o, si no hay, la más cercana.
fn area_para(ventana: Rectangle, areas: &[Rectangle]) -> Option<Rectangle> {
    let c = ventana.center();
    let distancia = |a: &Rectangle| {
        let cerca = Point::new(
            c.x.clamp(a.x, a.x + a.width),
            c.y.clamp(a.y, a.y + a.height),
        );
        c.distance(cerca)
    };
    areas
        .iter()
        .copied()
        .min_by(|a, b| distancia(a).total_cmp(&distancia(b)))
}

fn limitar(valor: f32, min: f32, max: f32) -> f32 {
    // Si la ventana no cabe, manda el borde superior o izquierdo.
    valor.min(max).max(min)
}

fn limites(origen: f32, largo: f32, ventana: f32, margen: f32) -> (f32, f32) {
    (origen + margen, origen + largo - ventana - margen)
}

/// Mantiene la ventana dentro del área y la pega a los bordes cercanos.
pub fn ajustar(posicion: Point, tamano: Size, areas: &[Rectangle], escala: f32) -> Point {
    let Some(area) = area_para(Rectangle::new(posicion, tamano), areas) else {
        return posicion;
    };
    let eje = |valor: f32, origen: f32, largo: f32, ventana: f32| {
        let (min, max) = limites(origen, largo, ventana, MARGEN * escala);
        let iman = (IMAN - MARGEN) * escala;
        if valor <= min + iman {
            min
        } else if valor >= max - iman {
            max.max(min)
        } else {
            valor
        }
    };
    Point::new(
        eje(posicion.x, area.x, area.width, tamano.width),
        eje(posicion.y, area.y, area.height, tamano.height),
    )
}

/// Esquina superior derecha de la primera pantalla.
pub fn inicial(tamano: Size, areas: &[Rectangle], escala: f32) -> Point {
    areas.first().map_or(Point::new(40.0, 40.0), |a| {
        Point::new(
            a.x + a.width - tamano.width - MARGEN * escala,
            a.y + MARGEN * escala,
        )
    })
}

/// Panel debajo de la píldora si cabe; si no, encima. Alineado al borde más
/// cercano para que no tape la píldora ni se salga.
pub fn junto_a(pildora: Rectangle, panel: Size, areas: &[Rectangle]) -> Point {
    let Some(area) = area_para(pildora, areas) else {
        return Point::new(pildora.x, pildora.y + pildora.height + HUECO);
    };
    let (min_x, max_x) = limites(area.x, area.width, panel.width, MARGEN);
    let (min_y, max_y) = limites(area.y, area.height, panel.height, MARGEN);

    let a_la_derecha = pildora.center().x > area.center().x;
    let x = if a_la_derecha {
        pildora.x + pildora.width - panel.width
    } else {
        pildora.x
    };
    let debajo = pildora.y + pildora.height + HUECO;
    let encima = pildora.y - HUECO - panel.height;
    let y = if debajo <= max_y || encima < min_y {
        debajo
    } else {
        encima
    };
    Point::new(limitar(x, min_x, max_x), limitar(y, min_y, max_y))
}

/// Tamaño entre el mínimo y lo que cabe en la pantalla de la píldora.
pub fn acotar(deseado: Size, minimo: Size, cerca: Point, areas: &[Rectangle]) -> Size {
    let maximo = area_para(Rectangle::new(cerca, Size::ZERO), areas).map_or(deseado, |a| {
        Size::new(a.width - MARGEN * 2.0, a.height - MARGEN * 2.0)
    });
    Size::new(
        limitar(deseado.width, minimo.width, maximo.width),
        limitar(deseado.height, minimo.height, maximo.height),
    )
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const PILDORA: Size = Size::new(160.0, 40.0);
    const PANEL: Size = Size::new(340.0, 400.0);

    fn rect(x: f32, y: f32, w: f32, h: f32) -> Rectangle {
        Rectangle::new(Point::new(x, y), Size::new(w, h))
    }

    fn una() -> Vec<Rectangle> {
        vec![rect(0.0, 0.0, 1920.0, 1040.0)]
    }

    #[test]
    fn cerca_del_borde_se_pega_dejando_margen() {
        let p = ajustar(Point::new(20.0, 500.0), PILDORA, &una(), 1.0);
        assert_eq!(p, Point::new(8.0, 500.0));
        let p = ajustar(Point::new(1740.0, 990.0), PILDORA, &una(), 1.0);
        assert_eq!(p, Point::new(1752.0, 992.0));
    }

    #[test]
    fn lejos_del_borde_no_se_mueve() {
        let p = Point::new(600.0, 400.0);
        assert_eq!(ajustar(p, PILDORA, &una(), 1.0), p);
    }

    #[test]
    fn fuera_de_la_pantalla_vuelve_a_entrar() {
        let p = ajustar(Point::new(5000.0, -300.0), PILDORA, &una(), 1.0);
        assert_eq!(p, Point::new(1752.0, 8.0));
    }

    #[test]
    fn respeta_el_monitor_donde_esta_aunque_tenga_origen_negativo() {
        let areas = [
            rect(0.0, 0.0, 1920.0, 1040.0),
            rect(-1280.0, 100.0, 1280.0, 1000.0),
        ];
        let p = ajustar(Point::new(-1290.0, 600.0), PILDORA, &areas, 1.0);
        assert_eq!(p, Point::new(-1272.0, 600.0));
        // Pegada al borde que comparten ambos monitores, se queda en el suyo.
        let p = ajustar(Point::new(-175.0, 600.0), PILDORA, &areas, 1.0);
        assert_eq!(p, Point::new(-168.0, 600.0));
    }

    #[test]
    fn el_iman_escala_con_los_ppp() {
        let grande = Size::new(320.0, 80.0);
        let areas = [rect(0.0, 0.0, 3840.0, 2080.0)];
        let p = ajustar(Point::new(50.0, 900.0), grande, &areas, 2.0);
        assert_eq!(p, Point::new(16.0, 900.0));
    }

    #[test]
    fn sin_pantallas_conocidas_no_inventa_posicion() {
        let p = Point::new(3.0, 4.0);
        assert_eq!(ajustar(p, PILDORA, &[], 1.0), p);
    }

    #[test]
    fn el_panel_se_abre_debajo_y_alineado() {
        let p = junto_a(rect(1752.0, 8.0, 160.0, 40.0), PANEL, &una());
        assert_eq!(p, Point::new(1572.0, 56.0));
        let p = junto_a(rect(8.0, 8.0, 160.0, 40.0), PANEL, &una());
        assert_eq!(p, Point::new(8.0, 56.0));
    }

    #[test]
    fn abajo_del_todo_el_panel_se_abre_encima() {
        let p = junto_a(rect(8.0, 992.0, 160.0, 40.0), PANEL, &una());
        assert_eq!(p, Point::new(8.0, 584.0));
    }

    #[test]
    fn en_una_pantalla_minima_el_panel_conserva_su_cabecera() {
        let p = junto_a(
            rect(8.0, 100.0, 160.0, 40.0),
            PANEL,
            &[rect(0.0, 0.0, 300.0, 300.0)],
        );
        assert_eq!(p, Point::new(8.0, 8.0));
    }

    #[test]
    fn el_tamano_guardado_se_adapta_a_la_pantalla() {
        let en = Point::new(8.0, 8.0);
        let caso = |w, h| acotar(Size::new(w, h), PANEL, en, &una());
        assert_eq!(caso(700.0, 500.0), Size::new(700.0, 500.0));
        assert_eq!(caso(9000.0, 10.0), Size::new(1904.0, 400.0));
    }

    #[test]
    fn la_posicion_inicial_es_arriba_a_la_derecha() {
        assert_eq!(inicial(PILDORA, &una(), 1.0), Point::new(1752.0, 8.0));
    }
}
