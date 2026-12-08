struct Campo {
    nome: String,
    tamanho: usize,
}

fn main() {
    let ncm = Campo {
        nome: String::from("ncm"),
    };
    println!("{}: {} bytes", ncm.nome, ncm.tamanho);
}
