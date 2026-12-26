# Próximas ações

O caminho do graveto à picareta de cobre já segue a ordem do TerraFirmaGreg, sem ferramentas de madeira nem fornalha. Próximo objetivo: a bigorna, que abre os metais seguintes.

## Decisões de Davi

- [ ] Licença do projeto. Os `Cargo.toml` dizem LGPL-3.0-or-later como valor provisório. Sugestão da auditoria: LGPL-3.0-or-later, com módulos derivados do TFC em EUPL-1.2. A escolha alcança todo o `mods/tfg/src/sim`, escrito depois de ler o código do TFC. Ver [LICENSES.md](LICENSES.md#consequências-para-o-projeto).
- [ ] Autorizar ou não `rustfmt` e `clippy` no Rust portátil do projeto. O pacote do launcher não os inclui.

## Próxima fatia: bigorna

1. [ ] Ler e registrar as regras da bigorna, da solda e do bônus de forja, como feito com o cobre.
2. [ ] Bigorna de pedra, tela com os golpes e as receitas de cobre.
3. [ ] Lingote duplo e chapa, que as primeiras máquinas pedem.

Depois: primeiro gerador e primeira máquina elétrica (Fase 4).

## Fatia concluída: começo do jogo como no TerraFirmaGreg

1. [x] Lascamento de pedra: pedras e gravetos soltos no chão, a mesma tela 5×5 e as cabeças de machado, faca, pá, enxada e martelo.
2. [x] Carvoaria: toras empilhadas e cobertas que viram carvão.
3. [x] Ferramentas de madeira e de pedra do jogo base e fornalha fora do caminho, toras só com machado, e o teste do começo ao fim refeito sem elas.

## Fatia concluída: do graveto à ferramenta de cobre

1. [x] Lascamento de argila com tela própria: vaso e molde crus.
2. [x] Forno de cova: da argila crua à cerâmica.
3. [x] Cobre nativo pequeno no mundo.
4. [x] Acendedor, montagem da fogueira e da forja, receita do fole.
5. [x] Molde de cabeça de ferramenta e montagem da ferramenta de cobre.
6. [x] Teste de ponta a ponta no jogo, sem comandos que entreguem itens. Inclui levar à forja o vaso que saiu do forno.

## Dívidas do lascamento

- [ ] Sílex: mesmos desenhos da pedra, mais a espada, com 120 usos. Falta também achá-lo no chão.
- [ ] Dardo de pedra, que a referência manteve por categoria de rocha.
- [ ] Moldes das outras ferramentas (faca, martelo, serra, cinzel, foice, armas) e a argila refratária.
- [ ] Arrastar o mouse para lascar várias células. Hoje é um clique por célula.
- [ ] Som ao lascar.

## Dívidas do forno de cova

- [ ] Acender também os fornos nas quatro diagonais.
- [ ] Paredes: hoje só cubo inteiro fora da tag `tfg:flammable`, que é nossa. Vale também para a tampa da carvoaria. A referência aceita qualquer face sólida.
- [ ] Mostrar as peças, a palha e as toras de verdade. Os modelos atuais são um vaso de flor, um fardo de feno e uma tora do jogo base.
- [ ] Peça crua que esquenta aos poucos. Hoje ela só ganha calor ao ficar pronta.
- [ ] Palha com foices, quando existirem. Hoje, faca e enxada.

## Dívidas da forja e do cobre

- [ ] Tirar uma camada por vez da pilha de carvão. Hoje ela devolve todas ao quebrar.
- [ ] Encostar um bloco na pilha com um clique comum. Hoje é preciso agachar, senão ela só mostra as camadas.
- [ ] Forja que puxa o carvão largado em cima dela e queima quem pisa.
- [ ] Cinco itens e quatro recipientes na forja. Hoje, um vaso.
- [ ] Minérios pobre, normal e rico, outros metais e ligas.
- [ ] Fole só para a frente e com 20 ticks por sopro. Hoje sopra para os quatro lados, na altura dele e um bloco abaixo, sem intervalo.
- [ ] Mostrar temperatura no texto do item.
- [ ] Cobre solto só sobre as rochas certas. Hoje vale para todo o mundo da superfície, porque ainda não há rochas do TerraFirmaCraft.
- [ ] Conferir se o calor sobrevive a baú, funil e item largado no chão por muito tempo.

## Dívidas das pedras soltas e da carvoaria

- [ ] Rochas próprias. Hoje há uma pedra solta só, com a textura da pedra do jogo base, em todo o mundo da superfície.
- [ ] Juntar pedras no mesmo bloco com o clique, até três. Hoje, o clique com a pedra na mão só começa um bloco novo.
- [ ] Soltar pedra ao minerar: a referência dá de 1 a 4 pedras soltas quando não se usa o martelo. Hoje sai pedregulho.
- [ ] Gravetos que caem das folhas com faca.
- [ ] Serra para as tábuas. Hoje uma tora ainda vira quatro tábuas na mão, como no jogo base.
- [ ] Tela da pilha de toras, que a referência abre de mão vazia. Hoje a mão vazia tira uma tora.
- [ ] Mostrar quantas toras há na pilha e a madeira de cada uma. O modelo é um cubo de carvalho, sempre igual.
- [ ] Fumaça, brasas e som da carvoaria. Hoje a pilha acesa é igual à apagada: só o clique mostra o andamento.
- [ ] Escudo e suporte de poções, que ficaram sem receita junto com as ferramentas de madeira e a fornalha.

## Dívidas das ferramentas

- [ ] Calor: a cabeça e o lingote saem frios do molde. Na referência, saem quentes.
- [ ] Bônus de forja, que depende da bigorna.
- [ ] Definir o reparo. A bigorna do jogo base não aceita mais cobre; juntar duas ferramentas gastas não foi testado.
- [ ] Imagem própria das ferramentas montadas. Só o martelo e a faca de pedra têm; as outras usam a do jogo base.
- [ ] Medir no jogo o dano de ataque das ferramentas.

## Dívidas da fogueira

- [ ] Chuva: compilada e testada na simulação, falta observar no mundo.
- [ ] Avançar o tempo enquanto o chunk está descarregado, como na referência. Vale também para a forja.
- [ ] Cozimento, cinzas e pureza da fumaça. Quebrar a fogueira devolve só as toras.
- [ ] Som, fumaça e brasas ao usar o acendedor. Pinhas, folhas e musgo como acendalha.
- [ ] Acendedor que põe fogo em blocos comuns.
- [ ] Toras próprias no lugar das do jogo base.
- [ ] Conferir em tela a luz e os textos em português. Os modelos já foram vistos, em inglês.

## Medições pendentes

- [ ] Custo por tick com 1 mil e 10 mil aparelhos acesos. A forja com vaso reescreve o item salvo a cada tick, e a forja acesa confere paredes, tampa e céu a cada tick. São as primeiras candidatas a ajuste. A pilha de toras lê os dados salvos a cada tick mesmo apagada.
- [ ] Capacidade térmica do lingote de cobre no TFG: a referência tem dois valores e a leitura do código não resolve qual vence.
