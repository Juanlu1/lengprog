fn promedio_slice(slice: &[i32]) -> f64 {
    let suma: i32 = slice.iter().sum();
    suma as f64 / slice.len() as f64
}

fn promedio_tupla(tupla: (i32, i32, i32, i32)) -> f64 {
    let suma = tupla.0 + tupla.1 + tupla.2 + tupla.3;
    suma as f64 / 4.0
}


fn desviacion_estandar(tupla: (i32, i32, i32, i32)) -> f64 {
    let promedio = promedio_tupla(tupla);
    let suma_cuadrados = ((tupla.0 as f64 - promedio).powi(2) +
                         (tupla.1 as f64 - promedio).powi(2) +
                         (tupla.2 as f64 - promedio).powi(2) +
                         (tupla.3 as f64 - promedio).powi(2)) / 4.0;
    suma_cuadrados.sqrt()
}