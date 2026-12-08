fn main() {
    let palavra = "contêiner";
    println!("{} bytes", palavra.len());
    println!("{} caracteres", palavra.chars().count());
    println!("{:?}", palavra.as_bytes());
    println!("{:?}", palavra.get(0..5));
    println!("{}", &palavra[0..5]);
}
