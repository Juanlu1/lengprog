// Programa 1
fn main () {
      let x = 1;
      println (“El valor de x es {}”, x);
      x = 2;
      println (“El valor de x es {}”, x);
}

//Se rompe porque x no es mutable


// Programa 2
fn main () {
      let mut x = 1;
      println (“El valor de x es {}”, x);
      x = 2;
      println (“El valor de x es {}”, x);
}

//funciona bien, cambia el valor del anterior


// Programa 3
fn main () {
      let x = 1;
      println (“El valor de x es {}”, x);
      let x = 2;
      println (“El valor de x es {}”, x);
}

//nueva variable con mismo nombre