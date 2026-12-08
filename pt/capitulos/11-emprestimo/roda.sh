# Rust One, 11-emprestimo
variante outros/mostra.rs c cargo run
# falha: emprestar para alterar com uma leitura viva
variante erros/emprestado.rs c cargo run
# falha: alterar por uma referência de leitura
variante erros/so-leitura.rs c cargo run
c cargo run
variante outros/metodo.rs c cargo run -q
# falha: a referência vive mais que a String
variante erros/vida-curta.rs c cargo run -q
# falha: duas referências de entrada, uma de saída
variante erros/sem-vida.rs c cargo run -q
variante outros/com-vida.rs c cargo run -q
