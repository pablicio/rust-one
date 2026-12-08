# Rust One, 16-o-arquivo-que-a-quesia-confere
c cat dados/lote.txt
variante outros/so-soma.rs c cargo run
c cargo run
c cargo test
# falha: o arquivo não está lá
mv dados/lote.txt dados/lote.bak
c cargo run
mv dados/lote.bak dados/lote.txt
variante outros/crlf.rs c cargo run -q
variante outros/bufread.rs c cargo run -q
