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
    let layout = vec![
        campo("conteiner", 11),
        campo("ncm", 8),
        campo("peso_kg", 9),
        campo("destino", 2),
    ];
    let mut inicio = 0;
    for c in layout {
        let f = fim(inicio, c.tamanho);
        println!("{:<10} {:>2} a {:>2}", c.nome, inicio, f);
        inicio = f;
    }
}
