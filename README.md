# Rust One

<p align="center">
  <a href="README.md"><img src="https://img.shields.io/badge/PT-Português-009739?style=for-the-badge" alt="Português"></a>
  &nbsp;
  <a href="en/README.md"><img src="https://img.shields.io/badge/EN-English-6b7280?style=for-the-badge" alt="English"></a>
</p>

<p align="center">
  <a href="https://www.pensarbem.com.br/rust-one"><img src="docs/covers/rust-one.png" alt="Capa Rust One" width="280"></a>
</p>


No Despacho Amaral, em Santos, o Python de 2021 continua no ar. A pasta `amaral` nasce em Rust, edition 2024, e recusa o campo torto da DU-E. Cada capítulo tem o programa conferido, os erros que o livro mostra e o `roda.sh`.

<p align="center">
  <a href="https://www.pensarbem.com.br/rust-one"><img src="https://img.shields.io/badge/Prévia-Pensar_Bem-009739?style=for-the-badge" alt="Prévia e compra"></a>
</p>


## Arquitetura


```mermaid
flowchart LR
  ARQ[DU-E] --> AM[amaral]
  AM --> CONF[Conferência]
  CONF --> PAPEL[Papel do Amaral]
```


## Rodar

O livro está em pensarbem.com.br. Aqui é o laboratório: o código da página, na ordem dos capítulos. Entre em `pt`, monte a imagem e abra um terminal.

```bash
cd pt
docker build -t livro .
docker run --rm -it -v "${PWD}:/projeto" livro bash
```

No PowerShell o volume fica `"${PWD}:/projeto"`. Quando tem `projeto-final/` (ou `projeto/`), é o sistema no último capítulo.


O código em português está em [`pt/`](pt/). `capitulos/` acompanha o livro; `projeto-final/`, quando existe, é o sistema no último capítulo.


## Com quem este livro conversa

- **[Python One](../python-one/)** — o `le_edi.py` que permanece; o Rust nasce ao lado
- **[C One](../c-one/)** — memória na mão, agora com o compilador recusando o uso-depois-de-mover
- **[Docker One](../docker-one/)** — a imagem rustc 1.99 deste laboratório


## Licença

O código é MIT (Thiago Nogueira / Editora Pensar Bem). O texto, as capas e as artes dos livros são da editora.

— [Editora Pensar Bem](https://www.pensarbem.com.br) · [catálogo de tecnologia](https://www.pensarbem.com.br/tecnologia)
