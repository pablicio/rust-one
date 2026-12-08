fn mostra(linha: String) -> String {
    println!("a linha tem {} bytes", linha.len());
    linha
}

fn main() {
    let linha =
        String::from("ATLU004582109011110000019200DE");
    let linha = mostra(linha);
    println!("{linha}");
}
