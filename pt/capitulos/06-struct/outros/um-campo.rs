struct Campo {
    nome: String,
    tamanho: usize,
}

fn main() {
    let ncm = Campo {
        nome: String::from("ncm"),
        tamanho: 8,
    };
    println!("{}: {} bytes", ncm.nome, ncm.tamanho);
}
