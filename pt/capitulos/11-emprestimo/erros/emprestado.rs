fn normaliza(linha: &mut String) {
    linha.make_ascii_uppercase();
}

fn main() {
    let mut linha =
        String::from("atlu004582109011110000019200de");
    let quesia = &linha;
    normaliza(&mut linha);
    println!("Quésia lê: {quesia}");
}
