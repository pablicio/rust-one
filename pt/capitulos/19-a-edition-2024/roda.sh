# Rust One, 19-a-edition-2024
c cargo build
sed -i '/^edition/d' Cargo.toml
c cat Cargo.toml
c cargo build
c cargo run
cp /livro/capitulos/19-a-edition-2024/outros/edicao.rs /tmp/edicao.rs
cd /tmp
c rustc --edition 2015 edicao.rs
c rustc --edition 2021 edicao.rs
c rustc --edition 2024 edicao.rs
c ./edicao
cd /home/davi/amaral
cp /livro/capitulos/19-a-edition-2024/amaral/Cargo.toml .
c cat Cargo.toml
c cargo build
cp /livro/capitulos/19-a-edition-2024/outros/edicao-2027.toml Cargo.toml
# falha: edition que não existe
c cargo build
cp /livro/capitulos/19-a-edition-2024/amaral/Cargo.toml .
rm -rf /tmp/migra && cp -r /livro/capitulos/19-a-edition-2024/outros/migra /tmp/migra && cd /tmp/migra
c cargo run -q
sed -i 's/edition = "2021"/edition = "2024"/' Cargo.toml
# falha: gen é palavra reservada na 2024
c cargo build -q
sed -i 's/edition = "2024"/edition = "2021"/' Cargo.toml
c cargo fix --edition --allow-no-vcs
c cat src/main.rs
sed -i 's/edition = "2021"/edition = "2024"/' Cargo.toml
c cargo run -q
cd /home/davi/amaral
