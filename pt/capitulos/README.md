# Capítulos — Rust One

Uma pasta por capítulo, com a pasta `amaral` no estado do fim daquele
capítulo, as variantes que o texto mostra (`erros/` para o que o
compilador recusa ou o que entra em pânico, `outros/` para versões
que rodam e mostram um defeito), um `roda.sh` com os comandos na ordem
do texto e a `saida.txt` que eles produziram.

Tudo roda no contêiner `rust-one-lab` (`tools/Dockerfile`: rustc e
cargo 1.99.1, rustfmt e clippy, usuário `davi`):

```bash
cd books/rust-one/tools
docker build -t rust-one-lab .
docker run --rm -v "$PWD:/livro" rust-one-lab \
    sh /livro/roda_capitulo.sh 10-ownership
```

O `roda_capitulo.sh` copia a `amaral` do capítulo para
`/home/davi/amaral`, para que os caminhos das mensagens saiam como no
livro, e marca cada comando com o código de saída. A variante de
`erros/` ou `outros/` entra no lugar do `src/main.rs` só durante o
comando, e o original volta em seguida.

Os capítulos 0, 1 e 2 não têm programa. O código está formatado pelo
rustfmt com `max_width = 60` (`tools/rustfmt.toml`); a partir do
capítulo 18 o próprio projeto traz o `rustfmt.toml`.

O que muda de uma execução para outra, e foi conferido contra a
`saida.txt` de cada capítulo: os tempos do `Finished`, o número da
thread nas mensagens de pânico e o sufixo do executável de teste em
`target/debug/deps`.
