# ARA 722 — Refatoração Assistida

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo: bancada de marceneiro com peça numerada na morsa">

**Peça áspera entra, passos numerados e verificados saem.** Um medidor
de código em Rust (só stdlib, nenhuma crate) que aponta onde o código
está áspero e monta um **plano de refatoração em passos ordenados por
prioridade**, cada um com risco e a verificação que prova que nada
quebrou. Roda 100% na sua máquina: nada sai, sem nuvem.

## O que faz

Mede, a partir do texto-fonte (Rust, Go, Python, JS e afins):

- **funções** (nome, linha, tamanho, complexidade por decisões);
- **complexidade total**, **profundidade máxima** de aninhamento;
- **linhas duplicadas**, **linhas longas** (>100) e **números mágicos**
  (ignorando dígitos de tipos como `i32` e de strings).

Com as medidas, monta o plano: extrair trechos de função longa,
desaninhar decisões, aplanar aninhamento, juntar duplicação, nomear
números mágicos, quebrar linhas — ordenado por prioridade, numerado
como peças lixadas na bancada.

E aplica só o que é **seguro e mecânico** (`aplicar`): apara espaços no
fim da linha, troca tab inicial por 4 espaços, colapsa linhas vazias
repetidas e garante a quebra final — contando quantas linhas mudaram.

A interface web é a própria **bancada de marceneiro**: morsa segurando a
peça, tábuas, e cada passo do plano como uma peça de madeira numerada.

## Demo (valores conferidos)

`./bin/ara722 demo` mede `exemplo/codigo.rs`:

```
38 linhas (37 de código) · 2 funções · complexidade total 15
  função processar_pedido (linha 2): 33 linhas, complexidade 14
  função somar (linha 36): 3 linhas, complexidade 1
profundidade máxima 5 · duplicadas 3 · linhas longas 1 · números mágicos 25
plano de refatoração (6 passos):
  1. Nomear os números mágicos — 25 números soltos viram constantes com nome
  2. Desaninhar decisões de `processar_pedido` — complexidade 14
  3. Extrair trechos de `processar_pedido` — função com 33 linhas de código
  4. Aplanar o aninhamento — profundidade máxima de 5 chaves
  5. Juntar linhas repetidas numa função — 3 linhas duplicadas
  6. Quebrar linhas longas — 1 linha(s) acima de 100 caracteres
```

![print da interface](assets/print.png)

![gráfico das medidas](assets/grafico.svg)

## Como rodar

```sh
./bin/ara722 demo                    # demo determinística offline
./bin/ara722 analisar meu_codigo.rs  # medidas + plano numerado
./bin/ara722 aplicar meu_codigo.rs   # transformações seguras (stdout)
./bin/ara722 grafico assets/grafico.svg
./bin/ara722 serve                   # http://127.0.0.1:7220/
./bin/ara722 --version
```

## Interface web e API JSON

`serve` sobe só em `127.0.0.1:7220`:

- `GET /` — a bancada
- `GET /api/health` — `{"ok":true,"agente":"ara722",...}`
- `GET /api/demo` — medidas + plano da demo em JSON
- `POST /api/analisar` — `{"codigo": "..."}` → medidas + plano

## Testes

```sh
make test    # cargo test: núcleo, aplicar seguro, JSON, gráfico
make check   # testes + gráfico byte a byte + demo
```

## Privacidade

Local e privado por desenho: sem rede externa, sem CDN, sem telemetria.
O código medido nunca sai da máquina.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
