
// Ejercicio 9: Función para calcular intersección de dos rectángulos
fn interseccion_superficie(rect1: Rectangle, rect2: Rectangle) -> i32 {
    // Calcular las coordenadas de la intersección
    let x_izq = rect1.esq1.0.max(rect2.esq1.0);
    let y_inf = rect1.esq1.1.max(rect2.esq1.1);
    let x_der = rect1.esq2.0.min(rect2.esq2.0);
    let y_sup = rect1.esq2.1.min(rect2.esq2.1);
    
    // Si no hay intersección, devolver 0
    if x_izq >= x_der || y_inf >= y_sup {
        return 0;
    }
    
    // Calcular área de intersección
    (x_der - x_izq) * (y_sup - y_inf)
}

// Ejercicio 10: Método de Rectangle para intersección
impl Rectangle {
    fn interseccion_con(&self, otro: Rectangle) -> i32 {
        interseccion_superficie(*self, otro)
    }
}

// Ejercicio 11: Función genérica para encontrar máximo
fn maximo<T: PartialOrd + Copy>(lista: &[T]) -> Option<T> {
    if lista.is_empty() {
        return None;
    }
    
    let mut max = lista[0];
    for &item in lista.iter().skip(1) {
        if item > max {
            max = item;
        }
    }
    Some(max)
}

// Implementación de PartialOrd para pares ordenados
#[derive(Debug, Clone, Copy, PartialEq)]
struct ParOrdenado(i32, i32);

impl PartialOrd for ParOrdenado {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        match self.0.partial_cmp(&other.0) {
            Some(std::cmp::Ordering::Equal) => self.1.partial_cmp(&other.1),
            other => other,
        }
    }
}

// Ejercicio 12: Lista enlazada con Box - SOLUCIÓN
enum List {
    Cons(i32, Box<List>),
    Nil,
}

use List::{Cons, Nil};

// Ejercicio 13: Lista compartida con Rc - SOLUCIÓN
enum SharedList {
    Cons(i32, Rc<SharedList>),
    Nil,
}

use SharedList::{Cons as SCons, Nil as SNil};

fn main() {
    println!("=== Ejercicio 1-3: Puntos y alineación ===");
    let p1 = Punto::new(0.0, 0.0);
    let p2 = Punto::new(1.0, 1.0);
    let p3 = Punto::new(2.0, 2.0);
    let p4 = Punto::new(1.0, 2.0);
    
    println!("Puntos (0,0), (1,1), (2,2) alineados: {}", puntos_alineados(p1, p2, p3));
    println!("Puntos (0,0), (1,1), (1,2) alineados: {}", p1.esta_alineado_con(p2, p4));
    
    println!("\n=== Ejercicio 4-5: Superficies ===");
    let rect = Rectangulo { base: 5.0, altura: 3.0 };
    let cuad = Cuadrado { lado: 4.0 };
    let circ = Circulo { radio: 2.0 };
    let elip = Elipse { radio_menor: 2.0, radio_mayor: 3.0 };
    let tri = Triangulo { base: 6.0, altura: 4.0 };
    let rombo = Rombo { diagonal_menor: 4.0, diagonal_mayor: 6.0 };
    
    println!("Superficie rectángulo (5x3): {}", rect.sup());
    println!("Superficie cuadrado (lado 4): {}", cuad.sup());
    println!("Superficie círculo (radio 2): {}", circ.sup());
    println!("Superficie elipse (2x3): {}", elip.sup());
    println!("Superficie triángulo (base 6, altura 4): {}", tri.sup());
    println!("Superficie rombo (diagonales 4x6): {}", rombo.sup());
    
    println!("\n=== Ejercicio 6-10: Rectangle ===");
    let rect1 = Rectangle::new(0, 0, 4, 3);
    let rect2 = Rectangle::new(2, 1, 6, 4);
    
    println!("Superficie rect1 (función): {}", superficie_rectangle(rect1));
    println!("Superficie rect1 (método): {}", rect1.superficie());
    println!("Intersección rect1 y rect2 (función): {}", interseccion_superficie(rect1, rect2));
    println!("Intersección rect1 y rect2 (método): {}", rect1.interseccion_con(rect2));
    
    println!("\n=== Ejercicio 11: Máximo genérico ===");
    let numeros = [3, 7, 2, 9, 1];
    println!("Máximo de {:?}: {:?}", numeros, maximo(&numeros));
    
    let pares = [ParOrdenado(1, 2), ParOrdenado(3, 1), ParOrdenado(1, 5), ParOrdenado(3, 2)];
    println!("Máximo de pares: {:?}", maximo(&pares));
    
    println!("\n=== Ejercicio 12: Lista con Box (FUNCIONA) ===");
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
    println!("Lista creada exitosamente");
    
    println!("\n=== Ejercicio 13: Lista compartida con Rc (SOLUCIÓN) ===");
    let a = Rc::new(SCons(5, Rc::new(SCons(10, Rc::new(SNil)))));
    let b = SCons(3, Rc::clone(&a));
    let c = SCons(4, Rc::clone(&a));
    println!("Listas compartidas creadas exitosamente");
    
    println!("\n=== EXPLICACIONES ===");
    
    println!("\nEjercicio 12 - Problema y solución:");
    println!("PROBLEMA: El enum List original no compila porque Rust necesita conocer");
    println!("el tamaño de los tipos en tiempo de compilación. Como List se referencia");
    println!("a sí mismo recursivamente, crea un tipo de tamaño infinito.");
    println!("\nSOLUCIÓN: Usar Box<List> en lugar de List directamente.");
    println!("Box es un puntero inteligente que almacena datos en el heap y tiene");
    println!("tamaño fijo (8 bytes en sistemas de 64 bits), resolviendo el problema.");
    
    println!("\nEjercicio 13 - Problema y solución:");
    println!("PROBLEMA: El código intenta mover la variable 'a' dos veces (move semántica).");
    println!("Después de 'let b = Cons(3, Box::new(a));', la variable 'a' ya no es válida,");
    println!("por lo que 'let c = Cons(4, Box::new(a));' falla.");
    println!("\nSOLUCIÓN: Usar Rc<T> (Reference Counted) que permite múltiples propietarios");
    println!("del mismo dato. Rc::clone() incrementa el contador de referencias sin");
    println!("mover los datos, permitiendo compartir 'a' entre 'b' y 'c'.");
}