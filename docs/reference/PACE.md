# Quanto custa chegar lá

Quanto o jogador tira do mundo até cada marco. A conta é um teste, em `mods/frg/src/reach.rs`, que anda pelas mesmas tabelas que o jogo usa: bancada, bigorna, cadinho, panela, prensa e máquinas. Ela escolhe o caminho que gasta menos, com um de cada aparelho e ferramenta, e sem usar um aparelho que só venha depois do marco. Refeita em 29/12/2026, com as ligas novas da fornalha a vapor.

```bash
source tools/env.sh
(cd mods/frg && CARGO_TARGET_DIR=../../target/mod cargo test --lib the_cost -- --show-output)
```

## Do mundo

Blocos de minério normal, triturado na mó e lavado na água, como explica [ORE.md](ORE.md).

| Até ter | Cobre | Ferro | Estanho | Zinco | Bismuto | Níquel | Ouro | Prata | Cobalto | Carvão mineral |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Bigorna e picareta de ferro forjado | 64 | 46 | 5 | 13 | 7 | | | | | |
| Bigorna de aço | 77 | 147 | 5 | 13 | 7 | | | | | 42 |
| Bigorna de aço vermelho | 81 | 246 | 9 | 11 | 9 | 4 | 2 | 1 | | 146 |
| Caldeira, turbina, cabo e trefila | 324 | 619 | 73 | 18 | 9 | 6 | 8 | 1 | 3 | 560 |
| E mais a dobradeira e a montadora | 736 | 820 | 220 | 18 | 9 | 7 | 9 | 1 | 3 | 838 |

Sem triturar nem lavar, a conta quase triplica: perto de 900 blocos de cobre e 1.800 de ferro até a trefila.

Até a trefila vão também 674 toras, 427 bolas de argila, 733 de caulim, 603 areias, 936 fundentes, 200 enxofres, 57 baldes de látex e 11 de piche.

**O que a conta deixa de fora:** o combustível das forjas e da caldeira, o desgaste das ferramentas e das ventaneiras, o molde que quebra, o golpe errado na bigorna e as paredes de mais de um andar.

## O que ela mostrou

- **Cobre, ferro, zinco e bismuto não tinham veio.** Só existiam como pedrinhas no chão, de 16 mB, e a mó não as triturava. A linha elétrica pediria 4.072 pedrinhas de ferro e 2.062 de cobre. O teste agora recusa qualquer trecho que gaste mais de 50 de uma delas.
- **Um veio de hematita dá de 170 a 290 blocos** nas três sementes conferidas. São de três a quatro veios até a trefila.
- **O coque é o gargalo do tempo.** Um forno faz um coque a cada 45 segundos: 560 levam sete horas. Com quatro fornos, menos de duas.
- **O látex pede várias torneiras.** Cada uma dá um balde a cada 4 minutos e 10 segundos. Depois da dobradeira, o extrator o tira das toras, e a borracha se faz sem panela nem manivela: ver [FACTORY.md](FACTORY.md#6-a-borracha-sem-manivela).
- **A bigorna do pack cobra dois lingotes por chapa**, e a dobradeira, um. É ela que alivia o resto.
- **A fornalha de ligas a vapor vale logo depois do aço negro.** A solda gasta dois lingotes por um de aço negro de alto carbono, e ela dá dois. Até a trefila, são 105 blocos de ferro e 196 coques a menos, e um terço do níquel. A conta já inclui a caldeira e a fornalha.
- **Triturar e lavar faltava, e mudava tudo.** O pack deixa fazer os dois antes do cobre. Sem isso, o mod cobrava quase o triplo dele.

Os números de cada receita e de cada minério são os do pack. As saídas a mais do triturador elétrico só vêm na alta tensão, bem depois daqui.
