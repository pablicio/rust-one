fn fim(inicio: usize, tamanho: usize) -> usize {
    inicio + tamanho
}

fn main() {
    let fim_conteiner = fim(0, 11);
    let fim_ncm = fim(fim_conteiner, 8);
    let fim_peso = fim(fim_ncm, 9);
    let fim_destino = fim(fim_peso, 2);
    println!("conteiner  0 a {fim_conteiner}");
    println!("ncm       {fim_conteiner} a {fim_ncm}");
    println!("peso_kg   {fim_ncm} a {fim_peso}");
    println!("destino   {fim_peso} a {fim_destino}");
}
