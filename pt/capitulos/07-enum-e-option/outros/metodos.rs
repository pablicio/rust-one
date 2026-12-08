fn main() {
    let destino: Option<&str> = Some("DE");
    let faltou: Option<&str> = None;
    println!("{} {}", destino.is_some(), faltou.is_none());
    println!("{}", destino.unwrap());
    println!("{}", faltou.unwrap());
}
