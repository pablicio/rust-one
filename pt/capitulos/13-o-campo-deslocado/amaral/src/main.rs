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

fn confere_largura(linha: &str, layout: &[Campo]) -> bool {
    linha.len() == soma_larguras(layout)
}

const BOA: &str = "ATLU004582109011110000019200DE";
const MARCO: &str = "ATLU0045821 09011110000019200DE";

fn main() {
    let layout = vec![
        campo("conteiner", 11),
        campo("ncm", 8),
        campo("peso_kg", 9),
        campo("destino", 2),
    ];
    for c in &layout {
        println!("{:<10} {:>2}", c.nome, c.tamanho);
    }
    let total = soma_larguras(&layout);
    println!("{:<10} {:>2}", "soma", total);
    for linha in [BOA, MARCO] {
        if confere_largura(linha, &layout) {
            println!("aceita    {linha}");
        } else {
            println!("RECUSADA  {linha}");
            let n = linha.len();
            println!("  {n} bytes, layout de {total}");
        }
    }
}
