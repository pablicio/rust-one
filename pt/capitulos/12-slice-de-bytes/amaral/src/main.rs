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

fn soma_larguras(layout: &[Campo]) -> usize {
    let mut total = 0;
    for c in layout {
        total += c.tamanho;
    }
    total
}

fn main() {
    let layout = vec![
        campo("conteiner", 11),
        campo("ncm", 8),
        campo("peso_kg", 9),
        campo("destino", 2),
    ];
    let meio = &layout[1..3];
    for c in meio {
        println!("{:<10} {:>2}", c.nome, c.tamanho);
    }
    println!("somam {}", soma_larguras(meio));

    let linha = "ATLU004582109011110000019200DE";
    let ncm = &linha[11..19];
    println!("ncm:   {ncm}, {} bytes", ncm.len());
    let resto = &linha[11..];
    println!("resto: {resto}, {} bytes", resto.len());
    println!("{:?}", ncm.as_bytes());
    println!("{:?}", linha.get(28..31));
}
