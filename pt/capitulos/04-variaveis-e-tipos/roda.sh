# Rust One, 04-variaveis-e-tipos
c cargo run
# falha: atribuir de novo sem mut
variante erros/sem-mut.rs c cargo run
# falha: texto onde se pediu número
variante erros/tipo.rs c cargo run
variante outros/limites.rs c cargo run -q
# falha (pânico): a soma passa do u16 no perfil dev
variante outros/peso-u16.rs c cargo run -q
variante outros/peso-u16.rs c cargo run -q --release
variante outros/peso-u32.rs c cargo run -q
