mod conferencia;
mod layout;

use conferencia::{campo_a_campo, descreve, papel};
use std::env;
use std::fs;
use std::io;
use std::process::ExitCode;

fn main() -> io::Result<ExitCode> {
    let caminho = match env::args().nth(1) {
        Some(caminho) => caminho,
        None => String::from("dados/lote.txt"),
    };
    let texto = fs::read_to_string(&caminho)?;
    let layout = layout::layout();
    let mut folhas = String::new();
    let mut aceitas = 0;
    let mut recusadas = 0;
    for (i, linha) in texto.lines().enumerate() {
        let n = i + 1;
        match layout::le_registro(linha, &layout) {
            Ok(valores) => {
                aceitas += 1;
                println!("linha {n}  aceita");
                let conf = campo_a_campo(&layout, &valores);
                print!("{conf}");
                folhas += &papel(&layout, &valores);
            }
            Err(erro) => {
                recusadas += 1;
                let motivo = descreve(&erro);
                println!("linha {n}  RECUSADA  {motivo}");
            }
        }
    }
    fs::write("papel.txt", folhas)?;
    println!("aceitas: {aceitas}, recusadas: {recusadas}");
    if recusadas > 0 {
        return Ok(ExitCode::FAILURE);
    }
    Ok(ExitCode::SUCCESS)
}
