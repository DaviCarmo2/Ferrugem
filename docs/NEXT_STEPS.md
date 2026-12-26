# Próximas ações

Objetivo atual: Fase 3, do graveto à ferramenta de cobre, com progresso salvo.

## Decisões de Davi

- [ ] Licença do projeto. Os `Cargo.toml` dizem LGPL-3.0-or-later como valor provisório. Sugestão da auditoria: LGPL-3.0-or-later, com módulos derivados do TFC em EUPL-1.2. A escolha alcança todo o `mods/tfg/src/sim`, escrito depois de ler o código do TFC. Ver [LICENSES.md](LICENSES.md#consequências-para-o-projeto).
- [ ] Autorizar ou não `rustfmt` e `clippy` no Rust portátil do projeto. O pacote do launcher não os inclui.

## Próxima fatia: do lingote à ferramenta

1. [x] Lascamento de argila com tela própria: vaso e molde crus.
2. [x] Forno de cova: da argila crua à cerâmica.
3. [x] Cobre nativo pequeno no mundo.
4. [x] Acendedor, montagem da fogueira e da forja, receita do fole.
5. [ ] Molde de cabeça de ferramenta e montagem da ferramenta de cobre.
6. [ ] Teste de ponta a ponta no jogo, sem comandos que entreguem itens. Inclui levar à forja o vaso que saiu do forno.

## Dívidas do lascamento

- [ ] Pedra e sílex, para as cabeças de ferramenta. A pedra gasta no primeiro clique, a argila só ao pegar a peça.
- [ ] Demais moldes de argila, e a argila refratária.
- [ ] Arrastar o mouse para lascar várias células. Hoje é um clique por célula.
- [ ] Som ao lascar e textura própria nas peças cruas, que usam a imagem da argila.

## Dívidas do forno de cova

- [ ] Acender também os fornos nas quatro diagonais.
- [ ] Paredes: hoje só cubo inteiro fora da tag `tfg:pit_kiln_flammable`, que é nossa. A referência aceita qualquer face sólida.
- [ ] Mostrar as peças, a palha e as toras de verdade. Os modelos atuais são um vaso de flor, um fardo de feno e uma tora do jogo base.
- [ ] Peça crua que esquenta aos poucos. Hoje ela só ganha calor ao ficar pronta.
- [ ] Palha com facas. Hoje só com enxada, porque o mod ainda não tem faca.

## Dívidas da forja e do cobre

- [ ] Carvoaria: toras empilhadas e cobertas que viram carvão. Hoje ele vem da fornalha do jogo base, que a referência não tem no começo.
- [ ] Tirar uma camada por vez da pilha de carvão. Hoje ela devolve todas ao quebrar.
- [ ] Encostar um bloco na pilha com um clique comum. Hoje é preciso agachar, senão ela só mostra as camadas.
- [ ] Forja que puxa o carvão largado em cima dela e queima quem pisa.
- [ ] Cinco itens e quatro recipientes na forja. Hoje, um vaso.
- [ ] Minérios pobre, normal e rico, outros metais e ligas.
- [ ] Fole só para a frente e com 20 ticks por sopro. Hoje sopra para os quatro lados, na altura dele e um bloco abaixo, sem intervalo.
- [ ] Mostrar temperatura no texto do item.
- [ ] Cobre solto só sobre as rochas certas. Hoje vale para todo o mundo da superfície, porque ainda não há rochas do TerraFirmaCraft.
- [ ] Conferir se o calor sobrevive a baú, funil e item largado no chão por muito tempo.

## Dívidas da fogueira

- [ ] Chuva: compilada e testada na simulação, falta observar no mundo.
- [ ] Avançar o tempo enquanto o chunk está descarregado, como na referência. Vale também para a forja.
- [ ] Cozimento, cinzas e pureza da fumaça. Quebrar a fogueira devolve só as toras.
- [ ] Som, fumaça e brasas ao usar o acendedor. Pinhas, folhas e musgo como acendalha.
- [ ] Acendedor que põe fogo em blocos comuns.
- [ ] Toras próprias no lugar das do jogo base.
- [ ] Conferir em tela a luz e os textos em português. Os modelos já foram vistos, em inglês.

## Medições pendentes

- [ ] Custo por tick com 1 mil e 10 mil aparelhos acesos. A forja com vaso reescreve o item salvo a cada tick, e a forja acesa confere paredes, tampa e céu a cada tick. São as primeiras candidatas a ajuste.
- [ ] Capacidade térmica do lingote de cobre no TFG: a referência tem dois valores e a leitura do código não resolve qual vence.
