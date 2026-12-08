fn main() {
    let linha = "ATLU004582109011110000019200DE";
    let nomes = ["conteiner", "ncm", "peso_kg", "destino"];
    let larguras = [11, 8, 10, 2];
    let mut inicio = 0;
    for i in 0..4 {
        let fim = inicio + larguras[i];
        let lido = linha.get(inicio..fim);
        println!("{:<10} {:?}", nomes[i], lido);
        inicio = fim;
    }
}
