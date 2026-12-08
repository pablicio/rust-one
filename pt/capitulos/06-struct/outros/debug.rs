#[derive(Debug)]
struct Campo {
    nome: String,
    tamanho: usize,
}

fn campo(nome: &str, tamanho: usize) -> Campo {
    Campo {
        nome: String::from(nome),
        tamanho,
    }
}

fn main() {
    let layout =
        vec![campo("conteiner", 11), campo("ncm", 8)];
    println!("{:?}", layout[1]);
    println!("{:#?}", layout);
    let ncm = &layout[1];
    println!("{}: {} bytes", ncm.nome, ncm.tamanho);
    println!("{} bytes", std::mem::size_of::<Campo>());
}
