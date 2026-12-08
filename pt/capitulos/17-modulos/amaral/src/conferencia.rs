// O que a Quésia confere, campo a campo.
// Sai dos valores lidos, na ordem do layout.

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
