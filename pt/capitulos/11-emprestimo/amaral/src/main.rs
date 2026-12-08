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

fn soma_larguras(layout: &Vec<Campo>) -> usize {
    let mut total = 0;
    for c in layout {
        total += c.tamanho;
    }
    total
}

fn normaliza(linha: &mut String) {
    linha.make_ascii_uppercase();
}

fn main() {
    let layout = vec![
        campo("conteiner", 11),
        campo("ncm", 8),
        campo("peso_kg", 9),
        campo("destino", 2),
    ];
    let total = soma_larguras(&layout);
    println!("o layout soma {total} bytes");
    for c in &layout {
        println!("{:<10} {:>2}", c.nome, c.tamanho);
    }

    let mut linha =
        String::from("atlu004582109011110000019200de");
    normaliza(&mut linha);
    let quesia = &linha;
    println!("Quésia lê: {quesia}");
}
