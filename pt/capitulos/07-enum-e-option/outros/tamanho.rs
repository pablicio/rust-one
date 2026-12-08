use std::mem::size_of;

enum Situacao {
    NoLugar,
    Vazio,
    Ausente,
}

fn main() {
    println!("&str          {}", size_of::<&str>());
    println!("Option<&str>  {}", size_of::<Option<&str>>());
    println!("usize         {}", size_of::<usize>());
    println!(
        "Option<usize> {}",
        size_of::<Option<usize>>()
    );
    println!("Situacao      {}", size_of::<Situacao>());
    let _ = [
        Situacao::NoLugar,
        Situacao::Vazio,
        Situacao::Ausente,
    ];
}
