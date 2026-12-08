# Rust One, 17-modulos
variante outros/larguras-proprias.rs c cargo run
c cargo run
c cargo test
# falha: layout() sem pub
cp src/layout.rs /tmp/layout.rs.orig
cp /livro/capitulos/17-modulos/erros/layout-privado.rs src/layout.rs
c cargo run
cp /tmp/layout.rs.orig src/layout.rs
cp src/layout.rs /tmp/layout.orig
cp /livro/capitulos/17-modulos/outros/layout-doc.rs src/layout.rs
c cargo doc
c ls target/doc/amaral
cp /tmp/layout.orig src/layout.rs
