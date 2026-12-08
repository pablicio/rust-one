use std::fs;
use std::io;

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

fn layout() -> Vec<Campo> {
    vec![
        campo("conteiner", 11),
        campo("ncm", 8),
        campo("peso_kg", 9),
        campo("destino", 2),
    ]
}

fn soma_larguras(layout: &[Campo]) -> usize {
    let mut total = 0;
    for c in layout {
        total += c.tamanho;
    }
    total
}

#[derive(Debug, PartialEq)]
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

fn main() -> io::Result<()> {
    let texto = fs::read_to_string("dados/lote.txt")?;
    let layout = layout();
    let mut aceitas = 0;
    let mut recusadas = 0;
    for linha in texto.lines() {
        match le_registro(linha, &layout) {
            Ok(_) => aceitas += 1,
            Err(_) => recusadas += 1,
        }
    }
    println!("aceitas: {aceitas}, recusadas: {recusadas}");
    Ok(())
}
