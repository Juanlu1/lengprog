
1. ¿Dónde se almacena una variable de tipo _String_? ¿Por qué?
//en el heap, porque es dinamico. Puede cambiar en tiempo de ejecución y en el stack solo se guarda 
//datos de tamaño fijo (en tiempo de compilación). Este tiene un puntero al heap

2. Explique la diferencia entre los siguientes segmentos de código. 
```rust
// Programa 1
fn main() {
    let x = 5;
    let y = x;
    println!("El valor de x es {} y el valor de y es {}.", x, y);
}
```

```rust
// Programa 2
fn main() {
    let st1 = String::from("hello");
    let st2 = st1;
    println!("El valor de st1 es {} y el valor de st2 es {}.", st1, st2);
}
```
//Los enteros son de tamaño fijo y se almacenan en el stack, por lo que al hacer y = x, se copia el valor de x en y. Se mantiene el ownership
//Las String son de tamaño variable y se almacenan en el heap, por lo que al hacer st2 = st1, st2 toma la propiedad del valor en memoria de st1 y
//st1 deja de ser valido. Se pierde el ownership.

3. Explique por qué razón en el código anterior _st2_ toma la propiedad (_ownership_) del valor en memoria de _st1_ y no la mantienen ambos. 

//Ownership garantiza que una variable solo posea un dato a la vez (en el heap). Si ambos mantuvieran
//la ownership, al salir del scope se liberaria la memoria dos veces y causaria un error.

4. Considere la siguiente solución al problema anterior: 
```rust
fn main() {
    // Programa 3
    let st1 = String::from("hello");
    let st2 = st1.clone();
    println!("El valor de st1 es {} y el valor de st2 es {}.", st1, st2);
}
```
¿Qué inconveniente puede acarrear esta solución? ¿Qué sucedió en la memoria? ¿Por qué en el primer ejemplo del ejercicio 2 (Programa 1) no fue necesario llamar al método _clone()_?

//Clone crea una copia completa de los datos en heap, pero puede ser muy costoso en tiempo y memoria
//En el primer ej los enteros implementan Copy, que copia automaticamente y como es en stack
//no tiene el mismo costo.

5. Explique qué sucede en el siguiente fragmento de código. 
```rust
// Programa 4
fn main() {
    let s1 = toma_prop();
    let s2 = String::from("hello");
    let s3 = toma_y_devuelve_prop(s2);
    println!("El valor de s1 es {}", s1);
    println!("El valor de s2 es {}", s2);
    println!("El valor de s3 es {}", s3);
} 

fn toma_prop() -> String {
    let cadena = String::from("hello");
    cadena
}

//En la llamada de la funcion se pierde el ownership de s2. 