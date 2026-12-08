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

fn fim(inicio: usize, tamanho: usize) -> usize {
    inicio + tamanho
}

fn main() {
    let linha = "ATLU004582109011110000019200";
    println!("a linha tem {} bytes", linha.len());
    let layout = vec![
        campo("conteiner", 11),
        campo("ncm", 8),
        campo("peso_kg", 9),
        campo("destino", 2),
    ];
    let mut inicio = 0;
    for c in layout {
        let f = fim(inicio, c.tamanho);
        match linha.get(inicio..f) {
            Some(v) => println!("{:<10} {v}", c.nome),
            None => println!("{:<10} AUSENTE", c.nome),
        }
        inicio = f;
    }
}
