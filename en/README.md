# Rust One

<p align="center">
  <a href="../README.md"><img src="https://img.shields.io/badge/PT-Português-6b7280?style=for-the-badge" alt="Português"></a>
  &nbsp;
  <a href="README.md"><img src="https://img.shields.io/badge/EN-English-1D4ED8?style=for-the-badge" alt="English"></a>
</p>

<p align="center">
  <a href="https://www.pensarbem.com.br/rust-one"><img src="../docs/covers/rust-one.png" alt="Capa Rust One" width="280"></a>
</p>


At Despacho Amaral in Santos the 2021 Python stays in production. The `amaral` crate is Rust, edition 2024, and it rejects a crooked DU-E field. Each chapter has the checked program, the errors the book shows, and `roda.sh`.

<p align="center">
  <a href="https://www.pensarbem.com.br/rust-one"><img src="https://img.shields.io/badge/Preview-Pensar_Bem-009739?style=for-the-badge" alt="Preview"></a>
</p>


## Architecture


```mermaid
flowchart LR
  ARQ[DU-E] --> AM[amaral]
  AM --> CONF[Conferência]
  CONF --> PAPEL[Papel do Amaral]
```


## Run this

The book is at pensarbem.com.br. This folder is the lab: code from each page, in chapter order. Open `../pt`, build the image, start a shell.

```bash
cd ../pt
docker build -t book .
docker run --rm -it -v "${PWD}:/projeto" book bash
```

In PowerShell the volume is `"${PWD}:/projeto"`. If `projeto-final/` (or `projeto/`) is there, that is the system at the last chapter.


Portuguese sources are in [`pt/`](../pt/). `capitulos/` follows the book. `projeto-final/`, if it's there, is the system at the last chapter.


## How this book connects

- **[Python One](../python-one/)** — the `le_edi.py` that stays; Rust is born beside it
- **[C One](../c-one/)** — memory by hand, now with the compiler refusing use-after-move
- **[Docker One](../docker-one/)** — the rustc 1.99 image for this lab


## License

Companion code is MIT (Thiago Nogueira / Editora Pensar Bem). Book text, covers and art belong to the publisher.

— [Editora Pensar Bem](https://www.pensarbem.com.br) · [technology catalog](https://www.pensarbem.com.br/tecnologia)
