<p align="center">
  <img src="assets/demo.gif" width="820" alt="Encruzilhada de estrada antiga com placas de madeira: os futuros finais da demo surgem um a um com suas plausibilidades acumuladas">
</p>

<p align="center">
  <img src="assets/logo.svg" width="96" alt="Encruzilhada de estrada antiga com placas para futuros alternativos">
</p>

<h1 align="center">ARA 991 — História Contrafactual</h1>

<p align="center"><em>E se tivesse sido diferente? Cenários rigorosos, contas à mostra.</em></p>

<p align="center">
  <img src="assets/print.png" width="820" alt="Encruzilhada de terra com poste de placas e a tábua dos futuros finais da demo">
</p>

O **História Contrafactual** monta uma **árvore de cenários**: um ponto
de divergência ("e se…?"), consequências encadeadas e, para cada
futuro final, a **plausibilidade acumulada** — o produto das
plausibilidades condicionais ao longo da cadeia. Ele ordena os futuros
do mais ao menos plausível, aponta o **gargalo** (o elo mais fraco do
caminho campeão) e avisa quando a conta não fecha bonito. Tudo **100%
na sua máquina**, em Rust só com a biblioteca padrão, sem crates.

> **Honestidade científica:** é uma **simulação rotulada**. O ponto de
> divergência e as plausibilidades são **fictícios/inventados** por
> quem monta a árvore — não afirmam fato histórico nenhum e não são
> previsão. A massa das folhas nem precisa somar 100%: os ramos não
> são exaustivos. O valor do brinquedo é enxergar onde a cadeia de
> "e se" fica fina.

É o agente **991** da família ARA (9xx — Inteligência & Pesquisa).

## A demonstração

`./bin/ara991 demo` usa a cidade fictícia de **Porto Claro**, que em
1890 decide eletrificar os bondes vinte anos antes do vizinho
(premissa inventada). São 11 nós e 5 futuros finais:

| Futuro final | Acumulada | Impacto |
|---|---|---|
| Escola técnica de eletricidade abre as portas (1910) | **33,6%** | +3,0 |
| Compensação paga e transição pacífica (1894) | 26,0% | +1,0 |
| Acordo reaproveita cocheiros como condutores (1896) | 21,5% | +1,0 |
| Porto Claro exporta peças para a região (1912) | 19,6% | +3,0 |
| Linhas de cavalo voltam nos bairros (1905) | 18,0% | −1,0 |

A massa das folhas é 118,7% — maior que 100% porque os ramos se
sobrepõem e ninguém fingiu que eles eram exaustivos. O gargalo do
caminho campeão é o elo `escola` (60,0%): é ali que o cenário range.

<p align="center">
  <img src="assets/grafico.svg" width="820" alt="Árvore de cenários da demo: galhos mais grossos são cadeias mais plausíveis dentro do brinquedo">
</p>

## Como o brinquedo calcula

1. Cada nó tem `id`, `titulo`, `pai`, `ano`, `plausibilidade`
   condicional (0–1, inventada por você) e `impacto` (−5 a 5).
2. A acumulada de um nó é o produto das condicionais do caminho até a
   raiz — cadeia longa e duvidosa derrete rápido, como deve ser.
3. Folhas (futuros finais) são ordenadas pela acumulada; o gargalo é o
   elo condicional mais fraco do caminho da folha campeã.
4. Validação rigorosa: exatamente uma raiz, pais existentes, sem
   ciclos, sem ids duplicados, anos nunca andando para trás.

## Como rodar

Requer Rust (cargo) — nenhuma crate externa é baixada.

```sh
./bin/ara991 demo                          # Porto Claro, 1890 (fictício)
./bin/ara991 analisar exemplo/cenario.json # a sua árvore em JSON
./bin/ara991 grafico assets/grafico.svg    # árvore da demo em SVG
./bin/ara991 serve                         # encruzilhada web em http://127.0.0.1:9910
./bin/ara991 --version
```

Formato do arquivo (veja `exemplo/cenario.json`):

```json
{"divergencia": "premissa inventada", "nos": [
  {"id": "divergencia", "titulo": "...", "pai": null, "ano": 1890,
   "plausibilidade": 1.0, "impacto": 2},
  {"id": "ramo", "titulo": "...", "pai": "divergencia", "ano": 1895,
   "plausibilidade": 0.7, "impacto": 1}]}
```

## API local

Com `serve` no ar (só `127.0.0.1:9910`, sem rede externa):

| Rota | O que devolve |
|---|---|
| `GET /` | a encruzilhada com placas dos futuros e o caderno de cenários |
| `GET /api/health` | `{"ok": true, "agente": "ara991", "nome": "História Contrafactual", "porta": 9910, "simulacao": true}` |
| `GET /api/demo` | a análise completa da demo em JSON |
| `POST /api/analisar` | corpo = árvore em JSON → nós, folhas ordenadas, massa e gargalo |

## Testes

```sh
make test    # 9 testes: âncoras da demo, validação, JSON com acentos,
             # gráfico determinístico, API (health/demo/POST/404)
make check   # testes + gráfico byte a byte + demo + exemplo
```

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1`, não há rede
externa, CDN, contas nem telemetria. Suas árvores de "e se" ficam na
sua máquina.

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
