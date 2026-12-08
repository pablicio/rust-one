fn main() {
    for valor in [Some("DE"), Some(""), None] {
        if valor == Some("") {
            println!("{valor:?}: veio vazio");
        } else {
            println!("{valor:?}: no lugar");
        }
    }
}
