fn merge_tuplas(t1: (i32, i32, i32, i32), t2: (i32, i32, i32, i32, i32, i32)) -> (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) {
    let mut arr1 = [t1.0, t1.1, t1.2, t1.3];
    let mut arr2 = [t2.0, t2.1, t2.2, t2.3, t2.4, t2.5];
    let mut resultado = [0; 10];
    
    let mut i = 0;
    let mut j = 0;
    let mut k = 0;
    
    while i < 4 && j < 6 {
        if arr1[i] <= arr2[j] {
            resultado[k] = arr1[i];
            i += 1;
        } else {
            resultado[k] = arr2[j];
            j += 1;
        }
        k += 1;
    }
    
    while i < 4 {
        resultado[k] = arr1[i];
        i += 1;
        k += 1;
    }
    
    while j < 6 {
        resultado[k] = arr2[j];
        j += 1;
        k += 1;
    }
    
    (resultado[0], resultado[1], resultado[2], resultado[3], resultado[4],
     resultado[5], resultado[6], resultado[7], resultado[8], resultado[9])
}




fn mcd(a: u32, b: u32) -> u32 {
    if a == b {
        return a;
    }
    if a > b {
        mcd(a - b, b)
    } else {
        mcd(a, b - a)
    }
}