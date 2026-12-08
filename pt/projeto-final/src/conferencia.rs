// O que a Quésia confere e o que o Seu Amaral imprime.
// Os dois saem dos mesmos valores, na ordem do layout.

use crate::layout::{Campo, ErroLayout};

pub fn campo_a_campo(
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

pub fn papel(
    layout: &[Campo],
    valores: &[String],
) -> String {
    let mut folha = String::from("DU-E  Despacho Amaral\n");
    for (campo, valor) in layout.iter().zip(valores) {
        let nome = campo.nome.to_uppercase();
        folha.push_str(&format!("{nome:.<14} {valor}\n"));
    }
    folha
}

pub fn descreve(erro: &ErroLayout) -> String {
    match erro {
        ErroLayout::Ausente { campo } => {
            format!("campo ausente: {campo}")
        }
        ErroLayout::Deslocada { esperado, lido } => {
            format!("{lido} bytes, layout de {esperado}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{layout, le_registro};

    #[test]
    fn papel_e_arquivo_dizem_o_mesmo() {
        let layout = layout();
        let linha = "ATLU004582109011110000019200DE";
        let valores = le_registro(linha, &layout).unwrap();
        let folha = papel(&layout, &valores);
        let conf = campo_a_campo(&layout, &valores);
        let no_papel = folha.lines().skip(1);
        let na_conf = conf.lines();
        let pares = no_papel.zip(na_conf).zip(&valores);
        for ((p, c), v) in pares {
            assert!(p.ends_with(v.as_str()));
            assert!(c.ends_with(v.as_str()));
        }
    }
}
