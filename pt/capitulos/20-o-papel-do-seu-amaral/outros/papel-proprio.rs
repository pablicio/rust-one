fn main() {
    let linha = "ATLU004582109011110000019200DE";
    println!("CONTEINER..... {}", &linha[0..11]);
    println!("NCM........... {}", &linha[11..19]);
    println!("PESO_KG....... {}", &linha[20..29]);
    println!("DESTINO....... {}", &linha[28..30]);
}
