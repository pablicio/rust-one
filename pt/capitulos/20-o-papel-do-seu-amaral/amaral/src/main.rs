mod conferencia;
mod layout;

use conferencia::{campo_a_campo, descreve, papel};
use std::fs;
use std::io;

fn main() -> io::Result<()> {
    let texto = fs::read_to_string("dados/lote.txt")?;
    let layout = layout::layout();
    let mut folhas = String::new();
    for (i, linha) in texto.lines().enumerate() {
        let n = i + 1;
        match layout::le_registro(linha, &layout) {
            Ok(valores) => {
                println!("linha {n}  aceita");
                let conf = campo_a_campo(&layout, &valores);
                print!("{conf}");
                folhas += &papel(&layout, &valores);
            }
            Err(erro) => {
                let motivo = descreve(&erro);
                println!("linha {n}  RECUSADA  {motivo}");
            }
        }
    }
    fs::write("papel.txt", folhas)?;
    Ok(())
}
