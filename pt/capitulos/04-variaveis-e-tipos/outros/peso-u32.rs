fn main() {
    let pesos: [u32; 14] = [19200; 14];
    let mut total: u32 = 0;
    for p in pesos {
        total += p;
    }
    println!("peso do navio: {total} kg");
}
