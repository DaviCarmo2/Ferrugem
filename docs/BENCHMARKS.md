# Medições de desempenho

Antes de comparar implementações, definir uma carga equivalente e registrar hardware, versões, perfil de compilação, recursos ativos, configurações do mundo, aquecimento e repetições. Guardar medições brutas sem dados privados.

**Máquina:** Intel Core i5-8500T a 2,10 GHz, 8 GB de memória, Windows 11 Pro, Rust 1.99.1. Um tick do jogo dura 50 ms.

## 26/12/2026 · Rede de fios, fora do jogo

- **Comando:** `cargo run --release -p tfg-sim --example grid_cost`.
- **Carga:** turbinas com vapor de sobra e trefilas que trabalham sem parar. São 1.000 ticks ou mais de aquecimento e 2.000 medidos.
- **O que entra:** seguir os fios, entregar a energia e a conta das turbinas e das trefilas. Ler e gravar os aparelhos no mundo do jogo fica de fora.
- **Colunas:** primeiro é o tick que descobre todas as rotas. Mudou é o tick depois de um fio mudar.

| Carga | Primeiro | Mediana | p99 | Mudou |
| --- | ---: | ---: | ---: | ---: |
| 100 linhas de 5 fios | 0,78 ms | 0,02 ms | 0,04 ms | 0,02 ms |
| 1.000 linhas de 5 fios | 6,8 ms | 0,32 ms | 0,50 ms | 0,20 ms |
| 10.000 linhas de 5 fios | 76 ms | 7,6 ms | 10,2 ms | 1,9 ms |
| 1 rede de 10 turbinas e 60 cabos | 0,45 ms | 0,004 ms | 0,01 ms | 0,37 ms |
| 1 rede de 30 turbinas e 180 cabos | 3,7 ms | 0,05 ms | 0,08 ms | 3,8 ms |
| 1 rede de 100 turbinas e 600 cabos | 50 ms | 0,20 ms | 0,26 ms | 50 ms |

**Leitura:** com as rotas guardadas, mil geradores custam menos de 1% do tick. Muitas redes pequenas se refazem sem peso. Uma rede só, com 100 geradores, gasta um tick inteiro cada vez que um fio dela muda, porque cada gerador refaz as próprias rotas. Uma execução só; a ordem de grandeza interessa, não a terceira casa.

## 27/12/2026 · Cem linhas de energia, dentro do jogo

- **Comando:** `node tools/ingame/energy-cost.mjs` na build `native-0342a42-0a90899aba7e`, com a máquina livre.
- **Carga:** 100 linhas de uma turbina, um fio e uma trefila, no mesmo mundo plano, sem monstros. São 600 ticks por medida, com o relógio adiantado.
- **O número:** milissegundos por tick, pelo relatório do próprio jogo. Inclui ler e gravar os aparelhos.

| Medida | Mundo vazio | Linhas paradas | Linhas trabalhando | Por linha trabalhando |
| --- | ---: | ---: | ---: | ---: |
| Primeira | 2,19 ms | 2,87 ms | 6,14 ms | 40 µs |
| Segunda | 2,50 ms | 2,79 ms | 6,21 ms | 37 µs |
| 28/12/2026, com três tipos de fio, build `native-0342a42-29f70556ac82` | 2,06 ms | 2,60 ms | 5,80 ms | 37 µs |

**Leitura:** 100 linhas trabalhando somam cerca de 4 ms, 8% do tick. Nessa conta, o tick se enche perto de 1.200 linhas; é uma projeção, não uma medida. Fora do jogo, a rede e as contas de uma linha custam menos de 1 µs. O resto parece vir de ler e regravar os dados de cada aparelho a cada tick, o que ainda não foi medido em separado.
