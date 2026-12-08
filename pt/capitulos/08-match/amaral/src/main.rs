enum Situacao {
    NoLugar,
    Vazio,
    Ausente,
}

fn situacao(valor: Option<&str>) -> Situacao {
    match valor {
        Some("") => Situacao::Vazio,
        Some(_) => Situacao::NoLugar,
        None => Situacao::Ausente,
    }
}

fn main() {
    for valor in [Some("DE"), Some(""), None] {
        let aviso = match situacao(valor) {
            Situacao::NoLugar => "no lugar",
            Situacao::Vazio => "veio vazio",
            Situacao::Ausente => "AUSENTE",
        };
        println!("{valor:?}: {aviso}");
    }
}
