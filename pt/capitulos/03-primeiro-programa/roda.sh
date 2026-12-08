# Rust One, 03-primeiro-programa
cd /home/davi && rm -rf amaral && mkdir amaral && cd amaral
c cargo init
c cat Cargo.toml
c cat src/main.rs
c cargo run
cp /livro/capitulos/03-primeiro-programa/amaral/src/main.rs src/
c cargo run
c ls
c ./target/debug/amaral
# falha: println sem a exclamação
variante erros/sem-exclamacao.rs c cargo run
cargo build -q
touch src/main.rs
c cargo build -v
