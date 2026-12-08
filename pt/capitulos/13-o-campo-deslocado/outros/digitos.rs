struct Campo {
    nome: String,
    tamanho: usize,
}

fn campo(nome: &str, tamanho: usize) -> Campo {
    Campo {
        nome: String::from(nome),
        tamanho,
    }
}

fn so_digitos(v: &str) -> bool {
    !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit())
}

// um espaço depois do contêiner e um zero a menos no peso:
// a linha volta a ter 30 bytes
const TORTA: &str = "ATLU0045821 0901111000001920DE";

fn main() {
    let layout = vec![
        campo("conteiner", 11),
        campo("ncm", 8),
        campo("peso_kg", 9),
        campo("destino", 2),
    ];
    println!("{} bytes", TORTA.len());
    let mut inicio = 0;
    for c in &layout {
        let fim = inicio + c.tamanho;
        let v = &TORTA[inicio..fim];
        let numerico =
            c.nome == "ncm" || c.nome == "peso_kg";
        if numerico && !so_digitos(v) {
            println!("{:<10} {:?} RECUSADO", c.nome, v);
        } else {
            println!("{:<10} {:?}", c.nome, v);
        }
        inicio = fim;
    }
}
