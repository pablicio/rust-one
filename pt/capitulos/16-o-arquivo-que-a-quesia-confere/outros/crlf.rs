fn main() {
    let texto =
        "ATLU004582109011110000019200DE\r\nOUTRA\r\n";
    for linha in texto.split('\n') {
        println!("split: {:?} {}", linha, linha.len());
    }
    for linha in texto.lines() {
        println!("lines: {:?} {}", linha, linha.len());
    }
}
