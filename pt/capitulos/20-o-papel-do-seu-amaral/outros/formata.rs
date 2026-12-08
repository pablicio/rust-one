use std::num::ParseIntError;

fn formata_peso(v: &str) -> Result<String, ParseIntError> {
    let kg: u32 = v.parse()?;
    let mil = kg / 1000;
    let resto = kg % 1000;
    if mil > 0 {
        Ok(format!("{mil}.{resto:03} kg"))
    } else {
        Ok(format!("{resto} kg"))
    }
}

fn formata_ncm(v: &str) -> String {
    format!("{}.{}.{}", &v[0..4], &v[4..6], &v[6..8])
}

fn main() {
    println!("{:?}", formata_peso("000019200"));
    println!("{:?}", formata_peso("000000850"));
    println!("{:?}", formata_peso("00001920D"));
    println!("{}", formata_ncm("09011110"));
}
