
pub fn log2(n: u64) -> u64 {
    (n as f32).log2() as u64
}


pub fn sqrt(n: u64) -> u64 {
    (n as f32).sqrt() as u64
}


pub fn num_of_prime(n: u64) -> u64 {
    let mut count = 0;
    for i in 2..=n {
        if is_prime(i) {
            count += 1;
        }
    }
    count
}

fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    for i in 2..=(n as f32).sqrt() as u64 {
        if n % i == 0 {
            return false;
        }
    }
    true
}