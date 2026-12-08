fn aviso(destino: Option<&str>) -> &'static str {
    match destino {
        None => "AUSENTE",
        Some("") => "veio vazio",
        Some(d) if d.len() != 2 => "tamanho errado",
        Some(_) => "no lugar",
    }
}

fn main() {
    let destinos =
        [Some("DE"), Some(""), None, Some("DEU")];
    for d in destinos {
        println!("{:<12} {}", format!("{d:?}"), aviso(d));
    }
    if let Some(d) = destinos[0] {
        println!("o primeiro vai para {d}");
    }
}
