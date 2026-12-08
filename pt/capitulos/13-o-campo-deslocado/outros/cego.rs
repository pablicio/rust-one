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

const MARCO: &str = "ATLU0045821 09011110000019200DE";

fn main() {
    let layout = vec![
        campo("conteiner", 11),
        campo("ncm", 8),
        campo("peso_kg", 9),
        campo("destino", 2),
    ];
    let mut inicio = 0;
    for c in &layout {
        let fim = inicio + c.tamanho;
        let lido = MARCO.get(inicio..fim);
        println!("{:<10} {:?}", c.nome, lido);
        inicio = fim;
    }
}
