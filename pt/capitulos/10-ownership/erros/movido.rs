fn mostra(linha: String) {
    println!("a linha tem {} bytes", linha.len());
}

fn main() {
    let linha =
        String::from("ATLU004582109011110000019200DE");
    mostra(linha);
    println!("{linha}");
}
