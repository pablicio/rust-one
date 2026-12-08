# Rust One, 21-a-sexta-31
mkdir -p /home/davi/despacho && cp /livro/capitulos/21-a-sexta-31/despacho/le_edi.py /home/davi/despacho/
c head -n 1 ../despacho/le_edi.py
c cat dados/semana31.txt
c cargo test
c cargo build --release
c ./target/release/amaral dados/semana31.txt
c cat papel.txt
c ./target/release/amaral
c ./target/release/amaral dados/nao-existe.txt
c cargo clippy
cp src/main.rs /tmp/main.rs.orig21
cp /livro/capitulos/21-a-sexta-31/outros/codigo.rs src/main.rs
cargo build -q --release
echo '$ ./target/release/amaral dados/semana31.txt > /dev/null'
./target/release/amaral dados/semana31.txt > /dev/null; s=$?
echo '$ echo $?'; echo $s
echo '$ head -n 1 dados/semana31.txt > dados/boa.txt'
head -n 1 dados/semana31.txt > dados/boa.txt
echo '$ ./target/release/amaral dados/boa.txt > /dev/null'
./target/release/amaral dados/boa.txt > /dev/null; s=$?
echo '$ echo $?'; echo $s
rm dados/boa.txt
cp /tmp/main.rs.orig21 src/main.rs
