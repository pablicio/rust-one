# Rust One: o compilador das saídas do livro.
# rustc 1.99.1, a stable de 15 de outubro de 2026, com rustfmt
# e clippy. O usuário davi faz os caminhos das mensagens
# saírem como /home/davi/amaral.
FROM rust:1.99-slim
RUN rustup component add rustfmt clippy \
 && useradd -m davi
USER davi
WORKDIR /home/davi
