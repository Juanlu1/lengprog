
11. Explique el error en el siguiente programa. Haga alguna modificación en la línea indicada para que funcione. ¿Qué conclusión puede sacar de esto?
```rust
// Programa 11
fn main() {
   let t = (String::from("Anton"), String::from("Webern"));
   let _s = t.0;
   println!("{:?}", t.1); // Modifique sólo esta línea. No use '_s'
}
```
//t.0 toma la ownership del String "Anton", por lo que t ya no es valido y no se puede acceder a t completo

12. Llene los blancos para que el programa ejecute. En otras palabras, reemplace los _underscores_ en la línea indicada. Explique qué sucede aquí. 
```rust
// Programa 12
fn main() {
   let t = (String::from("Alban"), String::from("Berg"));
   let (s1, s2) = t.clone();  // ooo (&t.0, &t.1)
   println!("{:?}, {:?}, {:?}", s1, s2, t); // Queremos la salida -> "Alban", "Berg", ("Alban", "Berg")
}
```
13. Llene los blancos para que se imprima la referencia de la variable _x_. En otras palabras, reemplace los _underscores_ en la línea indicada.  

```rust
// Programa 13
fn main() {
   let x = 5;
   let p = &x;	// Reemplace los underscores en esta línea. 
   println!("La dirección de 'x' es {:p}", p); // El aspecto de la salida es algo como: 0x16fa3ac84
}
```

14. Llene los blancos para que el siguiente programa termine con éxito. Para ello, reemplace los _underscores_ en la línea indicada. 
```rust
fn main() {
    let x = 5;
    let y = &x;
    assert_eq!(5, *y); // Modificar sólo esta línea
    println!("¡Éxito!");
}
```

15. Escriba una función que reciba dos parámetros de tipo _&String_ y devuelva el más largo de ambos. El esquema es el siguiente:
```
// Programa 9 (aún inconcluso)
fn longer<'a>(s1: &'a String, s2: &'a String) -> &'a String {
    if s1.len() > s2.len() {
        s1
    } else {
        s2
    }
}