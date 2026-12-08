use std::fmt;

#[derive(Debug)]
enum ErroLayout {
    Ausente { campo: String },
    Deslocada { esperado: usize, lido: usize },
}

impl fmt::Display for ErroLayout {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ErroLayout::Ausente { campo } => {
                write!(f, "campo ausente: {campo}")
            }
            ErroLayout::Deslocada { esperado, lido } => {
                write!(
                    f,
                    "{lido} bytes, layout de {esperado}"
                )
            }
        }
    }
}

fn main() {
    let erros = [
        ErroLayout::Ausente {
            campo: String::from("destino"),
        },
        ErroLayout::Deslocada {
            esperado: 30,
            lido: 31,
        },
    ];
    for e in &erros {
        println!("{e}");
        println!("{e:?}");
    }
}
