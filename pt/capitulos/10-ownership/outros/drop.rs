struct Folha {
    nome: String,
}

impl Drop for Folha {
    fn drop(&mut self) {
        println!("liberada: {}", self.nome);
    }
}

fn imprime(f: Folha) {
    println!("imprimindo {}", f.nome);
}

fn main() {
    let a = Folha {
        nome: String::from("linha 1"),
    };
    let b = Folha {
        nome: String::from("linha 2"),
    };
    imprime(a);
    println!("fim do main, b = {}", b.nome);
}
