// Ejercicio 1: Definir struct Punto
#[derive(Debug, Clone, Copy)]
struct Punto {
    x: f32,
    y: f32,
}

impl Punto {
    fn new(x: f32, y: f32) -> Self {
        Punto { x, y }
    }
}

// Ejercicio 2: Función para determinar si tres puntos están alineados
fn puntos_alineados(p1: Punto, p2: Punto, p3: Punto) -> bool {
    let count = (p1.x * (p2.y - p3.y) + p2.x * (p3.y - p1.y) + p3.x * (p1.y - p2.y)).abs();
    count < f32::EPSILON // Comparamos con epsilon por precisión de punto flotante
}

// Ejercicio 3: Método de Punto para verificar alineación
impl Punto {
    fn esta_alineado_con(&self, p2: Punto, p3: Punto) -> bool {
        puntos_alineados(*self, p2, p3)
    }
}

// Ejercicio 4: Definir structs geométricas
#[derive(Debug)]
struct Rectangulo {
    base: f32,
    altura: f32,
}

#[derive(Debug)]
struct Cuadrado {
    lado: f32,
}

#[derive(Debug)]
struct Circulo {
    radio: f32,
}

#[derive(Debug)]
struct Elipse {
    radio_menor: f32,
    radio_mayor: f32,
}

#[derive(Debug)]
struct Triangulo {
    base: f32,
    altura: f32,
}

#[derive(Debug)]
struct Rombo {
    diagonal_menor: f32,
    diagonal_mayor: f32,
}
