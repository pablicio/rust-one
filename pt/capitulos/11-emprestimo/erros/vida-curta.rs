fn main() {
    let ncm;
    {
        let linha =
            String::from("ATLU004582109011110000019200DE");
        ncm = &linha[11..19];
    }
    println!("ncm: {ncm}");
}
