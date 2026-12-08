struct Campo {
    nome: String,
    tamanho: usize,
}

impl Campo {
    fn novo(nome: &str, tamanho: usize) -> Campo {
        Campo {
            nome: String::from(nome),
            tamanho,
        }
    }

    fn fim(&self, inicio: usize) -> usize {
        inicio + self.tamanho
    }

    fn alarga(&mut self, mais: usize) {
        self.tamanho += mais;
    }
}

fn main() {
    let mut peso = Campo::novo("peso_kg", 9);
    println!("{} vai de 19 a {}", peso.nome, peso.fim(19));
    peso.alarga(1);
    println!("{} vai de 19 a {}", peso.nome, peso.fim(19));
}
