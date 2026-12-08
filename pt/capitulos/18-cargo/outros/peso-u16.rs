fn main() {
    let pesos: [u16; 14] = [19200; 14];
    let mut total: u16 = 0;
    for p in pesos {
        total += p;
    }
    println!("peso do navio: {total} kg");
}
