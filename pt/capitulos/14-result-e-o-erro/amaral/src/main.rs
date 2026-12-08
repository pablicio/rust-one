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

#[derive(Debug)]
enum ErroLayout {
    Ausente { campo: String },
    Deslocada { esperado: usize, lido: usize },
}

fn le_registro(
    linha: &str,
    layout: &[Campo],
) -> Result<Vec<String>, ErroLayout> {
    let esperado = soma_larguras(layout);
    let lido = linha.len();
    if lido > esperado {
        return Err(ErroLayout::Deslocada {
            esperado,
            lido,
        });
    }
    let mut valores = Vec::new();
    let mut inicio = 0;
    for c in layout {
        let fim = inicio + c.tamanho;
        match linha.get(inicio..fim) {
            Some(v) => valores.push(String::from(v)),
            None => {
                let campo = c.nome.clone();
                return Err(ErroLayout::Ausente { campo });
            }
        }
        inicio = fim;
    }
    Ok(valores)
}

fn descreve(erro: &ErroLayout) -> String {
    match erro {
        ErroLayout::Ausente { campo } => {
            format!("campo ausente: {campo}")
        }
        ErroLayout::Deslocada { esperado, lido } => {
            format!("{lido} bytes, layout de {esperado}")
        }
    }
}

const BOA: &str = "ATLU004582109011110000019200DE";
const AUSENTE: &str = "ATLU004582109011110000019200";
const MARCO: &str = "ATLU0045821 09011110000019200DE";
const OUTRA: &str = "ATLU004583809011110000018000BE";

fn main() {
    let layout = vec![
        campo("conteiner", 11),
        campo("ncm", 8),
        campo("peso_kg", 9),
        campo("destino", 2),
    ];
    for linha in [BOA, AUSENTE, MARCO, OUTRA] {
        match le_registro(linha, &layout) {
            Ok(valores) => println!("aceita   {valores:?}"),
            Err(e) => println!("RECUSADA {}", descreve(&e)),
        }
    }
}
