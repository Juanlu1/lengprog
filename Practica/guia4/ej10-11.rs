n inverso_multiplicativo(n: u32, z: u32) -> Result<u32, &'static str> {
    if mcd(n, z) != 1 {
        return Err("No existe inverso multiplicativo");
    }
    
    for q in 1..z {
        if (n * q) % z == 1 {
            return Ok(q);
        }
    }
    
    Err("No se encontró inverso multiplicativo")
}


fn suma_digitos(mut numero: u32) -> u32 {
    let mut suma = 0;
    while numero > 0 {
        suma += numero % 10;
        numero /= 10;
    }
    suma
}

