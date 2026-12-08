fn mais_longa<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    let boa = "ATLU004582109011110000019200DE";
    let marco = "ATLU0045821 09011110000019200DE";
    println!("{}", mais_longa(boa, marco));
}
