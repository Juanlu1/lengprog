fn factorial(n: i32) -> Result<u64, &'static str> {
    if n < 0 {
        return Err("No se puede calcular factorial de número negativo");
    }
    if n == 0 {
        return Ok(1);
    }
    
    match factorial(n - 1) {
        Ok(fact_n_minus_1) => Ok(n as u64 * fact_n_minus_1),
        Err(e) => Err(e),
    }
}

fn busqueda_binaria(arr: &[i32], target: i32) -> i32 {
    let mut left = 0;
    let mut right = arr.len() as i32 - 1;
    
    while left <= right {
        let mid = left + (right - left) / 2;
        let mid_usize = mid as usize;
        
        if arr[mid_usize] == target {
            let mut first = mid;
            while first > 0 && arr[(first - 1) as usize] == target { //devuelvo la primera
                first -= 1;
            }
            return first;
        } else if arr[mid_usize] < target {
            left = mid + 1;
        } else {
            right = mid - 1;
        }
    }
    
    -1
}