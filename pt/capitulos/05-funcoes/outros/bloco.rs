fn fim(inicio: usize, tamanho: usize) -> usize {
    return inicio + tamanho;
}

fn largura(nome: &str) -> usize {
    if nome == "conteiner" {
        11
    } else if nome == "ncm" {
        8
    } else {
        0
    }
}

fn main() {
    let fim_ncm = {
        let inicio = fim(0, largura("conteiner"));
        fim(inicio, largura("ncm"))
    };
    println!("ncm termina em {fim_ncm}");
    println!("navio: {}", largura("navio"));
}
