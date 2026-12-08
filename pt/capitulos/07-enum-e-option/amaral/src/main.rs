#[derive(Debug)]
enum Situacao {
    NoLugar,
    Vazio,
    Ausente,
}

fn main() {
    let presente: Option<&str> = Some("DE");
    let vazio: Option<&str> = Some("");
    let ausente: Option<&str> = None;
    println!("{:?}", presente);
    println!("{:?}", vazio);
    println!("{:?}", ausente);

    let todas = [
        Situacao::NoLugar,
        Situacao::Vazio,
        Situacao::Ausente,
    ];
    println!("{:?}", todas);
}
