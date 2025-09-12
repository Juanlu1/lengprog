6. Explique la diferencia entre los siguientes fragmentos de código. ¿Cuál le parece mejor? ¿Por qué?
```rust
// Programa 5
fn main() {
    let s1 = String::from("hello");
    let (s2, len) = calcular_longitud(s1);
    println!("La longitud de {} es {}.", s2, len);
}

fn calcular_longitud(s: String) -> (String, usize) {
    let length = s.len(); 
    (s, length)
}
```

```rust
// Programa 6
fn main() {
    let s1 = String::from("hello");
    let len = calcular_longitud(&s1);
    println!("La longitud de {} es {}.", s1, len);
}

fn calcular_longitud(s: &String) -> usize {
    s.len()
}
```

//programa 6 es mejor porque no transfiere la ownership de s1 a la funcion, sino que le pasa una referencia
//y asi no se pierde la ownership y se ahorra crear una nueva variable

7. Haga funcionar el siguiente código sin modificar el _main_. Explique el problema. 
```rust
// Programa 7 
// ¡No tocar esto!
fn main() {
    let s1 = String::from("Hello world");
    let s2 = take_ownership(s1);
    println!("{}", s2);
}

// ¡Modificar únicamente el código abajo!
fn take_ownership(s: String) {
    println!("{}", s);
    s
}
```
//La funcion no devolvia el valor, por lo que s2 no le quedaba nada asignado y se perdia el ownership 
// de s1

8. El siguiente programa no compila. Explique el error y resuélvalo sin tocar el _main_. 
```rust
// Programa 8
// ¡No tocar esto!
fn main() {
    let s = give_ownership();
    let _s = s.into_bytes(); 
    println!("{}", s);
}

// ¡Modificar únicamente el código abajo!
fn give_ownership() -> String {
    String::from("hello, world")
}
```

//into_bytes se queda con el ownership de s, por lo que s ya no es valido despues

9. El siguiente programa no compila. Explique el error y resuélvalo. ¿Qué conclusión puede sacar?
```rust
// Programa 9
fn main() {
    let s = String::from("Hello ");   
    let mut s1 = s;
    s1.push_str("World!");
    println!("¡Final feliz!");
}
```

// s1 no era mutable, por lo que no se le podia agregar "World!"

10. En el siguiente ejercicio, haga una pequeña investigación acerca del significado de _Box_ y modifique la línea señalada para que el programa tenga un final feliz. 
```rust
// Programa 10
fn main() {
    let x = Box::new(5);  
    let mut y = Box::new(*x);    // Modificar esta línea. ¡No tocar las otras!
    *y = 4;
    assert_eq!(*x, 5);
    println!("¡Final feliz!");
}
```

//box es un puntero inteligente que apunta a datos en el heap. Permite 