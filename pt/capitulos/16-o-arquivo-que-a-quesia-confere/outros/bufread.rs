use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    let arquivo = File::open("dados/lote.txt")?;
    let leitor = BufReader::new(arquivo);
    for (i, linha) in leitor.lines().enumerate() {
        let linha = linha?;
        println!("{} {} bytes", i + 1, linha.len());
    }
    Ok(())
}
