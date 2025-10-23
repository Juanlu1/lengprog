
// Ejercicio 5: Trait Superficie e implementaciones
trait Superficie {
    fn sup(&self) -> f32;
}

impl Superficie for Rectangulo {
    fn sup(&self) -> f32 {
        self.base * self.altura
    }
}

impl Superficie for Cuadrado {
    fn sup(&self) -> f32 {
        self.lado * self.lado
    }
}

impl Superficie for Circulo {
    fn sup(&self) -> f32 {
        3.1416 * self.radio * self.radio
    }
}

impl Superficie for Elipse {
    fn sup(&self) -> f32 {
        3.1416 * self.radio_menor * self.radio_mayor
    }
}

impl Superficie for Triangulo {
    fn sup(&self) -> f32 {
        (self.base * self.altura) / 2.0
    }
}

impl Superficie for Rombo {
    fn sup(&self) -> f32 {
        (self.diagonal_menor * self.diagonal_mayor) / 2.0
    }
}

// Ejercicio 6: Struct Rectangle con esquinas
#[derive(Debug, Clone, Copy)]
struct Rectangle {
    esq1: (i32, i32), // esquina inferior izquierda
    esq2: (i32, i32), // esquina superior derecha
}

impl Rectangle {
    fn new(x1: i32, y1: i32, x2: i32, y2: i32) -> Self {
        Rectangle {
            esq1: (x1, y1),
            esq2: (x2, y2),
        }
    }
}

// Ejercicio 7: Función para calcular superficie de Rectangle
fn superficie_rectangle(rect: Rectangle) -> i32 {
    let ancho = (rect.esq2.0 - rect.esq1.0).abs();
    let alto = (rect.esq2.1 - rect.esq1.1).abs();
    ancho * alto
}

// Ejercicio 8: Método de Rectangle para calcular superficie
impl Rectangle {
    fn superficie(&self) -> i32 {
        let ancho = (self.esq2.0 - self.esq1.0).abs();
        let alto = (self.esq2.1 - self.esq1.1).abs();
        ancho * alto
    }
}