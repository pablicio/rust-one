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

fn le_registro(
    linha: &str,
    layout: &[Campo],
) -> Vec<String> {
    if linha.len() > soma_larguras(layout) {
        panic!("linha deslocada");
    }
    let mut valores = Vec::new();
    let mut inicio = 0;
    for c in layout {
        let fim = inicio + c.tamanho;
        match linha.get(inicio..fim) {
            Some(v) => valores.push(String::from(v)),
            None => panic!("campo ausente: {}", c.nome),
        }
        inicio = fim;
    }
    valores
}

const BOA: &str = "ATLU004582109011110000019200DE";
const MARCO: &str = "ATLU0045821 09011110000019200DE";
const OUTRA: &str = "ATLU004583809011110000018000BE";

fn main() {
    let layout = vec![
        campo("conteiner", 11),
        campo("ncm", 8),
        campo("peso_kg", 9),
        campo("destino", 2),
    ];
    for linha in [BOA, MARCO, OUTRA] {
        let valores = le_registro(linha, &layout);
        println!("aceita   {valores:?}");
    }
}
