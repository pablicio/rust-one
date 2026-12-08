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
    let layout = vec![
        campo("conteiner", 11),
        campo("ncm", 8),
        campo("peso_kg", 9),
        campo("destino", 2),
    ];
    for linha in ["ATLU004582109011110", "ATLU0045821"] {
        let mut ausentes = Vec::new();
        let mut inicio = 0;
        for c in &layout {
            let fim = inicio + c.tamanho;
            if linha.get(inicio..fim).is_none() {
                ausentes.push(c.nome.as_str());
            }
            inicio = fim;
        }
        if ausentes.is_empty() {
            println!("{} bytes: completa", linha.len());
        } else {
            println!(
                "{} bytes: faltam {:?}",
                linha.len(),
                ausentes
            );
        }
    }
}
