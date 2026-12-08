# Rust One, 15-testes
c cargo test
c cargo run
# falha: sem a checagem de largura
variante erros/sem-checagem.rs c cargo test
# falha: o None vira texto vazio
variante erros/unwrap-or.rs c cargo test
variante outros/tabela.rs c cargo test -q
