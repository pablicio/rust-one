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

fn campo_a_campo(
    layout: &[Campo],
    valores: &[String],
) -> String {
    let mut texto = String::new();
    for (campo, valor) in layout.iter().zip(valores) {
        let nome = &campo.nome;
        texto.push_str(&format!("  {nome:<10} {valor}\n"));
    }
    texto
}

fn main() -> io::Result<()> {
    let texto = fs::read_to_string("dados/lote.txt")?;
    let layout = layout();
    for (i, linha) in texto.lines().enumerate() {
        let n = i + 1;
        match le_registro(linha, &layout) {
            Ok(valores) => {
                println!("linha {n}  aceita");
                let conf = campo_a_campo(&layout, &valores);
                print!("{conf}");
            }
            Err(erro) => {
                let motivo = descreve(&erro);
                println!("linha {n}  RECUSADA  {motivo}");
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOA: &str = "ATLU004582109011110000019200DE";
    const MARCO: &str = "ATLU0045821 09011110000019200DE";

    fn le(linha: &str) -> Result<Vec<String>, ErroLayout> {
        le_registro(linha, &layout())
    }

    #[test]
    fn campo_no_lugar() {
        let valores = le(BOA).unwrap();
        assert_eq!(valores[2], "000019200");
    }

    #[test]
    fn campo_ausente() {
        let erro = le(&BOA[..28]).unwrap_err();
        let campo = String::from("destino");
        assert_eq!(erro, ErroLayout::Ausente { campo });
    }

    #[test]
    fn campo_deslocado() {
        let erro = le(MARCO).unwrap_err();
        let esperado = 30;
        let lido = 31;
        assert_eq!(
            erro,
            ErroLayout::Deslocada { esperado, lido }
        );
    }
}
