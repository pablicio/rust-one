# Rust One, 18-cargo
c cat Cargo.toml
c cargo check
c cargo build
c cat Cargo.lock
c cargo tree
c cargo build --release
c ls target
c wc -c target/debug/amaral target/release/amaral
c ./target/release/amaral
c cat rustfmt.toml
c cargo fmt --check
c cargo clippy
cp Cargo.toml /tmp/Cargo.orig
cat /livro/capitulos/18-cargo/outros/perfil.toml >> Cargo.toml
c cat Cargo.toml
# falha (pânico): overflow-checks no release
variante outros/peso-u16.rs c cargo run -q --release
cp /tmp/Cargo.orig Cargo.toml
