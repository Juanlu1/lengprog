#[derive(Debug)]
struct Alumno {
    nombre: String,
    apellido: String,
    nota1: Option<f64>,
    nota2: Option<f64>,
    nota3: Option<f64>,
    recuperacion1: Option<f64>,
    recuperacion2: Option<f64>,
    recuperacion3: Option<f64>,
    nota_examen_final: Option<f64>,
    nota_final: Option<String>, // Puede ser número o "A" (ausente)
}

impl Alumno {
    fn new(nombre: String, apellido: String) -> Self {
        Alumno {
            nombre,
            apellido,
            nota1: None,
            nota2: None,
            nota3: None,
            recuperacion1: None,
            recuperacion2: None,
            recuperacion3: None,
            nota_examen_final: None,
            nota_final: None,
        }
    }
    
    fn debe_rendir_examen(&mut self) -> bool {
        // Verificar que tenga las tres notas
        let notas = [
            self.nota1.or(self.recuperacion1),
            self.nota2.or(self.recuperacion2),
            self.nota3.or(self.recuperacion3),
        ];
        
        let mut aprobadas = 0;
        let mut todas_mayores_8 = true;
        let mut uso_recuperacion = false;
        let mut suma = 0.0;
        
        for (i, nota) in notas.iter().enumerate() {
            match nota {
                Some(n) if *n >= 4.0 => {
                    aprobadas += 1;
                    suma += n;
                    if *n < 8.0 {
                        todas_mayores_8 = false;
                    }
                    // Verificar si usó recuperación
                    match i {
                        0 => if self.recuperacion1.is_some() { uso_recuperacion = true; },
                        1 => if self.recuperacion2.is_some() { uso_recuperacion = true; },
                        2 => if self.recuperacion3.is_some() { uso_recuperacion = true; },
                        _ => {}
                    }
                },
                Some(_) => {}, // Nota menor a 4
                None => {},    // No tiene nota
            }
        }
        
        if aprobadas == 3 && todas_mayores_8 && !uso_recuperacion {
            // Promoción directa
            let promedio = suma / 3.0;
            self.nota_final = Some(promedio.ceil().to_string());
            false
        } else if aprobadas >= 3 {
            // Debe rendir examen final
            true
        } else {
            // Debe recursar
            self.nota_final = Some("Recursar".to_string());
            false
        }
    }
    
    fn calcular_nota_final(&mut self, nota_examen: Option<f64>) {
        match nota_examen {
            Some(examen) if examen >= 4.0 => {
                let notas = [
                    self.nota1.or(self.recuperacion1).unwrap_or(0.0),
                    self.nota2.or(self.recuperacion2).unwrap_or(0.0),
                    self.nota3.or(self.recuperacion3).unwrap_or(0.0),
                ];
                let promedio_parciales = (notas[0] + notas[1] + notas[2]) / 3.0;
                let promedio_final = (promedio_parciales + examen) / 2.0;
                self.nota_final = Some(promedio_final.ceil().to_string());
            },
            Some(_) => {
                self.nota_final = Some("Desaprobado".to_string());
            },
            None => {
                self.nota_examen_final = Some(0.0); // Ausente
                self.nota_final = Some("A".to_string());
            }
        }
    }
}