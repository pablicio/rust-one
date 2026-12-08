fn main() {
    let peso = Some("000000000");
    if let Some(p) = peso
        && p == "000000000"
    {
        println!("peso zerado");
    }
}
