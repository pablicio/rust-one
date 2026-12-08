//! O layout da linha da DU-E: cada campo, na ordem,
//! com a largura em bytes.

/// Um campo da linha: o nome e a largura em bytes.
pub struct Campo {
    pub nome: String,
    pub tamanho: usize,
}

fn campo(nome: &str, tamanho: usize) -> Campo {
    Campo {
        nome: String::from(nome),
        tamanho,
    }
}

/// Os quatro campos da DU-E, na ordem da linha.
pub fn layout() -> Vec<Campo> {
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
pub enum ErroLayout {
    Ausente { campo: String },
    Deslocada { esperado: usize, lido: usize },
}

/// Corta a linha nos campos do layout.
///
/// Recusa a linha maior que a soma das larguras e a
/// linha que acaba antes de um campo.
pub fn le_registro(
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
