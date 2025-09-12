#[derive(Debug)]
struct CuentaBanco {
    num_cuenta: i32,
    nombre_titular: String,
    apellido_titular: String,
    saldo_pesos: f64,
    saldo_dolares: f64,
}

impl CuentaBanco {
    fn new(num_cuenta: i32, nombre: String, apellido: String, pesos: f64, dolares: f64) -> Self {
        CuentaBanco {
            num_cuenta,
            nombre_titular: nombre,
            apellido_titular: apellido,
            saldo_pesos: pesos,
            saldo_dolares: dolares,
        }
    }


    fn crear_clientes_ficticios() -> Vec<CuentaBanco> {
    vec![
        CuentaBanco::new(1001, "Juan".to_string(), "Pérez".to_string(), 50000.0, 100.0),
        CuentaBanco::new(1002, "María".to_string(), "García".to_string(), 75000.0, 200.0),
        CuentaBanco::new(1003, "Carlos".to_string(), "López".to_string(), 30000.0, 50.0),
    ]
}

    
    fn operar(&mut self, codigo_operacion: i32, monto: f64) -> Result<(), &'static str> {
        const DESCUBIERTO_PESOS: f64 = 10000.0;
        const DESCUBIERTO_DOLARES: f64 = 8.0;
        
        match codigo_operacion {
            1 => {
                self.saldo_pesos += monto;
                Ok(())
            },
            2 => {
                self.saldo_dolares += monto;
                Ok(())
            },
            3 => {
                if self.saldo_pesos - monto >= -DESCUBIERTO_PESOS {
                    self.saldo_pesos -= monto;
                    Ok(())
                } else {
                    Err("Operación no permitida: excede descubierto en pesos")
                }
            },
            4 => {
                if self.saldo_dolares - monto >= -DESCUBIERTO_DOLARES {
                    self.saldo_dolares -= monto;
                    Ok(())
                } else {
                    Err("Operación no permitida: excede descubierto en dólares")
                }
            },
            _ => Err("Código de operación inválido")
        }
    }
}