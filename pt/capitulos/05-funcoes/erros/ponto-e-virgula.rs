fn fim(inicio: usize, tamanho: usize) -> usize {
    inicio + tamanho;
}

fn main() {
    let fim_conteiner = fim(0, 11);
    println!("conteiner  0 a {fim_conteiner}");
}
