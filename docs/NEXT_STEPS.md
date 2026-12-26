# Próximas ações

Objetivo atual: Fase 3, do graveto à ferramenta de cobre, com progresso salvo.

## Decisões de Davi

- [ ] Licença do projeto. Os `Cargo.toml` dizem LGPL-3.0-or-later como valor provisório. Sugestão da auditoria: LGPL-3.0-or-later, com módulos derivados do TFC em EUPL-1.2. A escolha alcança todo o `mods/tfg/src/sim`, escrito depois de ler o código do TFC. Ver [LICENSES.md](LICENSES.md#consequências-para-o-projeto).
- [ ] Autorizar ou não `rustfmt` e `clippy` no Rust portátil do projeto. O pacote do launcher não os inclui.

## Próxima fatia: conseguir o cobre e a forja jogando

1. [x] Lascamento de argila com tela própria: vaso e molde crus.
2. [x] Forno de cova: da argila crua à cerâmica.
3. [ ] Cobre nativo pequeno no mundo.
4. [ ] Receitas ou montagem da fogueira, da forja e do fole.
5. [ ] Molde de cabeça de ferramenta e montagem da ferramenta de cobre.
6. [ ] Teste de ponta a ponta no jogo, sem comandos que entreguem itens.

## Dívidas do lascamento

- [ ] Pedra e sílex, para as cabeças de ferramenta. A pedra gasta no primeiro clique, a argila só ao pegar a peça.
- [ ] Demais moldes de argila, e a argila refratária.
- [ ] Arrastar o mouse para lascar várias células. Hoje é um clique por célula.
- [ ] Som ao lascar e textura própria nas peças cruas, que usam a imagem da argila.

## Dívidas do forno de cova

- [ ] Acender também os fornos nas quatro diagonais.
- [ ] Paredes: hoje só cubo inteiro fora da tag `tfg:pit_kiln_flammable`, que é nossa. A referência aceita qualquer face sólida.
- [ ] Desmontar quando o chão some com o forno apagado.
- [ ] Mostrar as peças, a palha e as toras de verdade. Os modelos atuais são um vaso de flor, um fardo de feno e uma tora do jogo base.
- [ ] Peça crua que esquenta aos poucos. Hoje ela só ganha calor ao ficar pronta.
- [ ] Palha com facas. Hoje só com enxada, porque o mod ainda não tem faca.

## Dívidas da forja e do cobre

- [ ] Forja como estrutura: pilha de carvão com sete camadas e paredes isolantes. Hoje é um bloco comum.
- [ ] Cinco itens e quatro recipientes na forja. Hoje, um vaso.
- [ ] Minérios pobre, normal e rico, outros metais e ligas.
- [ ] Fole só para a frente e com 20 ticks por sopro. Hoje sopra para os quatro lados, sem intervalo.
- [ ] Mostrar temperatura no texto do item.
- [ ] Conferir se o calor sobrevive a baú, funil e item largado no chão por muito tempo.

## Dívidas da fogueira

- [ ] Chuva: compilada e testada na simulação, falta observar no mundo.
- [ ] Avançar o tempo enquanto o chunk está descarregado, como na referência. Vale também para a forja.
- [ ] Cozimento, cinzas e pureza da fumaça.
- [ ] Toras próprias no lugar das do jogo base.
- [ ] Conferir em tela os modelos, a luz e os textos em português. `play(..., { draws: true })` já permite gravar imagens.

## Medições pendentes

- [ ] Custo por tick com 1 mil e 10 mil aparelhos acesos. A forja com vaso reescreve o item salvo a cada tick: é a primeira candidata a ajuste.
- [ ] Capacidade térmica do lingote de cobre no TFG: a referência tem dois valores e a leitura do código não resolve qual vence.
