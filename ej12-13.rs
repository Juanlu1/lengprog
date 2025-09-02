#[derive(Debug)] //para poder usarlo en el print como variable
enum SolucionCuadratica {
    UnaRaiz(f64),
    DosRaices(f64, f64),
    SinSolucionReal,
}

fn raices_cuadratica(a: f64, b: f64, c: f64) -> SolucionCuadratica {
    let discriminante = b * b - 4.0 * a * c;
    
    if discriminante > 0.0 {
        let x1 = (-b + discriminante.sqrt()) / (2.0 * a);
        let x2 = (-b - discriminante.sqrt()) / (2.0 * a);
        SolucionCuadratica::DosRaices(x1, x2)
    } else if discriminante == 0.0 {
        let x = -b / (2.0 * a);
        SolucionCuadratica::UnaRaiz(x)
    } else {
        SolucionCuadratica::SinSolucionReal
    }
}

struct NumeroComplejo {
    real: f64,
    imaginario: f64,
}

impl NumeroComplejo {
    fn new(real: f64, imaginario: f64) -> Self {
        NumeroComplejo { real, imaginario }
    }
}

#[derive(Debug)]
enum SolucionCompleja {
    UnaRaiz(NumeroComplejo),
    DosRaices(NumeroComplejo, NumeroComplejo),
}

fn raices_cuadratica_compleja(a: f64, b: f64, c: f64) -> SolucionCompleja {
    let discriminante = b * b - 4.0 * a * c;
    
    if discriminante >= 0.0 {
        let sqrt_d = discriminante.sqrt();
        if discriminante == 0.0 {
            let x = NumeroComplejo::new(-b / (2.0 * a), 0.0);
            SolucionCompleja::UnaRaiz(x)
        } else {
            let x1 = NumeroComplejo::new((-b + sqrt_d) / (2.0 * a), 0.0);
            let x2 = NumeroComplejo::new((-b - sqrt_d) / (2.0 * a), 0.0); // sin impl seria NumeroComplejo { real: (-b - sqrt_d) / (2.0 * a), imaginario: 0.0 }
            SolucionCompleja::DosRaices(x1, x2)
        }
    } else {
        let sqrt_neg_d = (-discriminante).sqrt();
        let real_part = -b / (2.0 * a);
        let imag_part = sqrt_neg_d / (2.0 * a);
        
        let x1 = NumeroComplejo::new(real_part, imag_part);
        let x2 = NumeroComplejo::new(real_part, -imag_part);
        SolucionCompleja::DosRaices(x1, x2)
    }
}