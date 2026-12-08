fn normaliza(linha: &String) {
    linha.make_ascii_uppercase();
}

fn main() {
    let mut linha =
        String::from("atlu004582109011110000019200de");
    normaliza(&linha);
    println!("{linha}");
}
