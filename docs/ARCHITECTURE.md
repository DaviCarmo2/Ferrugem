# Arquitetura

Vale o que está implementado. A estrutura ampla do prompt mestre continua sendo proposta e só ganha módulos quando houver necessidade demonstrada.

## Visão geral

```text
crates/frg-sim/         crate sem dependências que aponta para a pasta abaixo
mods/frg/               mod nativo do Horizon (horizon-mod.toml + Cargo.toml)
  src/sim/              simulação pura: calor, combustível, queima, metais e ligas, fundição, forja, lascamento, forno, carvoaria, forja de lupas, energia
  src/blocks.rs         blocos que mais de um módulo reconhece ou coloca
  src/ignition.rs       isqueiro e acendedor, e a fogueira que nasce dos itens no chão
  src/hearth.rs         o que fogueira e forja têm em comum: combustível, formato salvo, chama
  src/fire_pit.rs       fogueira
  src/charcoal_pile.rs  pilha de carvão
  src/charcoal_forge.rs forja de carvão vegetal: paredes, chaminé, peças de metal e o vaso dentro
  src/bellows.rs        fole
  src/bloomery.rs       forja de lupas: portão, coluna derretida e lupas
  src/pottery.rs        vaso e moldes como itens, com o estado em componentes próprios
  src/metal.rs          calor e bônus de forja nas peças e ferramentas de metal
  src/anvil.rs          bigornas: tela, golpes, solda, e o martelo que as abre na rocha
  src/crafting.rs       ferramentas que voltam gastas da bancada, e o tijolo e o pistão que pedem mais que os do jogo base
  src/knapping.rs       tela de lascamento, aberta por argila ou pedra na mão
  src/pit_kiln.rs       forno de cova, que nasce ao pousar uma peça crua
  src/log_pile.rs       pilha de toras, que acesa e coberta vira carvão
  src/loose.rs          minérios pequenos, pedra e graveto soltos no chão
  src/vein.rs           veios de minério na rocha e os sinais deles na superfície e nas cavernas
  src/ways.rs           todas as receitas do mod em uma lista só, montada com as tabelas da simulação
  src/book.rs           livro de receitas: tela, busca e teclas, só no lado do jogador
  src/washing.rs        minério triturado que cai na água sai lavado, e o pó sujo, limpo
  src/harvest.rs        o que cada ferramenta colhe: toras, só com machado
  src/tap.rs            torneira que pinga látex ou resina da árvore
  src/pot.rs            panela sobre a fogueira: látex vulcanizado, breu e resina pegajosa
  src/rotation.rs       manivela, eixo e roda dentada, e quem gira agora
  src/press.rs          bacia e prensa
  src/deployer.rs       suporte, braço mecânico e as carcaças feitas com chapa e tora descascada
  src/steam_machine.rs  fornalha de ligas e compressor a vapor
  src/boiler.rs         caldeira: combustível, água de balde e vapor para os vizinhos
  src/turbine.rs        turbina a vapor
  src/electric.rs       as dezenove máquinas elétricas, a saída de itens e o que entra por funil
  src/electric_blast.rs alto-forno elétrico: controlador, portas de energia, de itens e de manutenção
  src/crate_box.rs      caixote de aço
  src/power.rs          fios e cabo, redes por dimensão e entrega da energia
  src/tanks.rs          tanques de fluido, no formato do motor
  src/panel.rs          medidores e dicas das telas das máquinas
  src/world.rs          leitura e escrita de dados e estados de bloco, apoio e parede à prova de fogo
  src/player.rs         mensagens e itens na mão
  src/lib.rs            registro do conteúdo
  data/, assets/        blocos, itens, menu, receitas, saque, geração do mundo, modelos e idiomas
tools/                  ambiente isolado, downloads verificados, texturas e teste no jogo
docs/reference/         números da versão de referência, com origem
```

## Simulação separada do motor

`src/sim` não importa nada do Horizon. O launcher exige um projeto plano, com o código dentro da pasta do mod, então a crate `frg-sim` compila **os mesmos arquivos** por `[lib] path`. Não há cópia.

Consequências:

- As regras são testadas em segundos, sem SDK nem jogo.
- Uma troca de SDK só afeta os adaptadores.
- O núcleo poderá rodar fora da thread do servidor, caso uma medição justifique.

## Adaptador

Cada aparelho tem um módulo que faz quatro coisas: traduz cliques e ticks em chamadas da simulação, converte o estado de e para NBT, espelha no estado do bloco o que o cliente precisa ver e devolve itens ao ser removido. Nenhuma regra de jogo mora ali.

O tick responde `Unchanged` quando nada mudou. Uma fogueira fria não regrava dados nem suja o chunk.

## Acender

`ignition.rs` conhece os aparelhos e chama a função `light` do que estiver em `pos`. Ela devolve `Lit`, `Burning` ou `Refused` com o texto do que falta, e quem chamou decide sobre a durabilidade. Um aparelho novo entra com uma linha ali e a função dele.

O acendedor age no último tick do gesto. O clique dele atravessa os aparelhos nos dois lados, pelo gancho de `lib.rs`, porque um bloco que usa o clique impediria o gesto de começar.

## Calor em itens

O item guarda a temperatura e o tick em que ela foi medida. A atual sai da conta, então um item esfria em qualquer lugar sem consumir tick. Mudar o conteúdo de um vaso muda a capacidade térmica, por isso a temperatura é fixada antes de cada mudança.

O metal é uma quantidade no componente do item (`frg:vessel`, `frg:mold`), não um fluido: os tanques do motor recusam fluidos com componentes.

## Metais e ligas

`sim/metal.rs` guarda os pontos de forja, solda e fusão, o nível de bigorna e o calor de cada metal. Todo minério, peça e molde diz de que metal é, e quem aquece, solda ou forja pergunta ao metal. Não há temperatura fixa nos adaptadores.

O vaso guarda uma mistura: a quantidade total e a parte de cada metal. O nome dela não é salvo, sai das proporções. Verter só diminui a quantidade, então a proporção nunca muda por arredondamento. O molde guarda um metal só e recusa qualquer outro.

Vaso e molde salvos antes do bronze não dizem qual metal têm, e são lidos como cobre.

## Peças de argila, de pedra e de metal

Três listas da simulação dizem o que existe: `MATERIALS` (o que se lasca, com a regra e os desenhos de cada material), `CERAMICS` (crua e queimada) e `CASTS` (molde, metal e o que sai dele). Os adaptadores registram o que estiver nelas, e testes conferem que toda peça lascada entra no forno e que todo molde sai dele. Um molde novo é uma linha em cada lista mais os arquivos de item.

Um metal de ferramenta novo é uma entrada em `sim/metal.rs`, uma linha em `GEARS` e os arquivos de item. Dela saem lingote, lingote duplo, chapas, ventaneira, cabeças, bigorna, moldes, batidas e soldas, porque são iguais em todos os metais. Um metal só de lingote é uma linha em `INGOTS`; um que também vira chapa, em `SHEETS`. Um fio novo é uma linha em `CONDUCTORS`, em `sim/grid.rs`, e a etiqueta `frg:joins_wires`. O que foge à regra, como as lupas e as peças do alicate, fica em listas à parte. Testes conferem que cada peça, molde e receita combina com o metal e com o nível da bigorna.

As ferramentas são só dados: os componentes copiam os da ferramenta de cobre do jogo base e trocam durabilidade, velocidade e dano.

## Veios

`sim/vein.rs` diz, para um pedaço de mapa, em que colunas e alturas há minério. O lugar e a forma de cada veio saem só da semente do mundo, do nome dele e das coordenadas, então cada pedaço desenha a sua parte sem falar com os vizinhos, e em qualquer ordem. `vein.rs` registra um tipo de `feature` no motor, troca a rocha e deixa os sinais na superfície. Um veio novo é uma entrada em `KINDS` mais três arquivos de geração. A pedrinha solta de cada metal só nasce como sinal de um veio.

`sim/ore.rs` diz o que se faz do minério que sai deles. Uma linha em `ORES`, com o nome, o metal e quanto dele é metal, dá o que cada forma derrete, o que a mó tritura e o que a água lava. As tabelas da fundição, da mó e do barril se montam com isso na compilação.

## Telas

`knapping.rs` tem três partes que dividem o mesmo estado: o item que abre o menu, a tela e os ganchos globais de clique e fechamento. O desenho existe nos dois lados, porque um menu sem bloco não sincroniza dados. O cliente mostra o dele na hora; o servidor recebe cada clique como um botão, recalcula o resultado e o coloca no único espaço do menu.

O fechamento do menu é o único ponto que entrega a peça. A argila é gasta ali; a pedra, no primeiro golpe. Cada material tem o próprio menu, com as mesmas partes e outra cor.

## Bigorna

`sim/forging.rs` tem as regras: golpes, receitas, alvo, solda e bônus. `anvil.rs` só diz de onde vêm a peça, o martelo e o calor.

O motor cuida dos espaços, do shift-clique e da queda do conteúdo, porque o bloco declara um contêiner. `Bench` junta os espaços e os dados salvos, e serve tanto ao tick quanto aos botões. A função `settle` deriva dali tudo o que a tela mostra, em dez números que o menu sincroniza. O cliente só os desenha e devolve o botão clicado. As receitas possíveis não vão na lista: vão a primeira delas e o nível da bigorna, e os dois lados fazem a mesma conta.

As medidas da tela são constantes, e um teste confere que nada se sobrepõe.

## Energia

`sim/grid.rs` acha os caminhos e reparte a corrente, `sim/power.rs` guarda a reserva de cada aparelho, e `boiler.rs`, `turbine.rs` e `electric.rs` da simulação têm as contas de cada máquina. A rede só enxerga o mundo por dois métodos: o que há em uma posição e a entrega de pacotes a uma face de uma máquina. Um pacote leva a tensão junto. Nos testes, o mundo é um mapa em memória.

A turbina chama a rede no próprio tick, com o que tem para mandar. A rede devolve quantos pacotes foram aceitos e quais fios derreteram. Nenhum fio tem tick nem dados salvos. O transformador faz o mesmo que a turbina, por todas as faces de saída, e recebe como uma máquina pelas de entrada. Ele guarda o sentido no estado do bloco, porque o desenho muda com ele.

A máquina que recebe tensão demais só explode depois que a rede solta as listas dela: a explosão mexe no mundo, e o mundo avisa a rede de volta.

O caminho fica guardado por bloco de entrada. O aviso de vizinho mudado, no fio e na turbina, marca o que refazer; a conta sai no envio seguinte, porque um envio também mexe no mundo e recebe avisos de volta. Ao fechar o mundo, tudo é esquecido, para as redes de um não valerem no outro.

As máquinas leem e gravam os dados salvos a cada tick em que algo mudou. O vapor passa pela capacidade de fluidos do motor, então um tanque de outro mod também o recebe.

Uma máquina nova precisa de uma conta em `sim`, um adaptador com `encode` e `decode`, e uma linha em `Live::node` se receber energia.

## Força de eixo

`sim/rotation.rs` segue as peças ligadas a partir de uma e soma o que elas pesam e o que as manivelas aguentam. Só a manivela em uso faz essa conta, uma vez por tick, e marca na memória o tick em que cada peça girou. A prensa e o braço trabalham quando a marca deles é deste tick ou do anterior. Uma rede parada não custa nada, e nada disso vai para o arquivo do mundo.

O sentido do giro não existe na conta. Com eixos retos e rodas pequenas ele nunca se contradiz. Uma roda grande, uma correia ou uma caixa de marchas vão precisar dele, e também de velocidades diferentes.

As fontes de força que girarem sozinhas, como a roda d'água, não devem refazer a conta a cada tick: vão precisar guardar a rede, como a elétrica faz.

## Máquinas elétricas

Uma máquina elétrica nova é uma linha em `KINDS`, em `sim/electric.rs`: o nome, a tensão, quantos espaços de entrada tem, o tamanho dos tanques e a tabela de receitas. `recipes()` tira da tabela o que ela não aguenta, e `pace` dá o prazo e a energia na tensão dela. O adaptador, a tela, a rede de energia, o livro de receitas e o teste do que se alcança leem dessa tabela. Faltam só o bloco, a textura e a receita de bancada. Há cinco menus, sem entrada, de um espaço, de um com três saídas, de dois e de nove, porque o jogo quer o tamanho escrito em arquivo.

Uma máquina tem até dois tanques de entrada e dois de saída. `takes` e `gives` dizem que líquidos cada um guarda, e um teste confere que dois líquidos da mesma receita nunca dividem um tanque. Só o primeiro líquido de saída espera lugar: o segundo é sobra, e transborda.

As tabelas da oficina ficam em `sim/workshop.rs`, as de minério em `sim/refining.rs` e as de líquidos em `sim/chemistry.rs`. As da fornalha de ligas e do compressor servem também às máquinas a vapor, que só trocam a energia pelo vapor. Uma entrada com quantidade zero é um molde: precisa estar lá e não se gasta.

O lado por onde o item pronto sai é uma propriedade do bloco, `exit`. A cada 5 ticks a máquina oferece a saída ao que houver daquele lado, pela mesma porta que o funil do jogo usa. Do outro lado, `can_place_item` só deixa entrar o que alguma receita usa, e cada item em um espaço. Que lado o clique da chave escolhe está em `sim/grid.rs`, em `pointed`.

## Montagem em sequência

A peça incompleta é um item com desgaste: o que falta aplicar é o desgaste dela, então o jogo já o salva e o mostra como barra. `sim/deployer.rs` diz o que vem a seguir: um item, que é do braço, o vácuo, que é da prensa, ou a cola, que é do bocal.

## O que se alcança

`reach.rs` só existe nos testes. Ele parte do que o mundo dá à mão e aplica, em voltas, todas as receitas: os arquivos JSON e as tabelas da simulação. Um item que nunca aparece é um buraco no caminho do jogador, e o teste o nomeia. Uma tabela nova de receitas precisa de uma linha em `ways`; se faltar, o próprio teste acusa os itens que ela faz.

O guia da tela de conquistas (`data/frg/advancement`) usa a mesma conta: nenhum passo pode vir antes do que o sustenta.

Quando o jogo base tem uma receita mais fácil que a do pack, o mod não consegue apagar o arquivo dela. `STRICT`, em `crafting.rs`, recusa o resultado na bancada se a peça certa não estiver na grade.

## Peças quentes

Há dois jeitos de tirar células de uma grade. No lascamento, o menu não tem bloco: cliente e servidor guardam cada um o seu desenho, e fechar a tela entrega a peça. Na mesa de artesão, o desenho fica no bloco, a tela só mostra o que o servidor manda, e a peça sai por um botão.

O calor de um lingote, de uma chapa ou de uma cabeça fica no componente `frg:heat`, com a mesma conta do vaso. Quando ele chega a zero no inventário, o componente sai, senão a peça fria não empilharia com as outras. Uma peça nova entra com uma linha em `PIECES`, com a capacidade térmica e o metal que ela rende.

## Carvoaria

Cada pilha acesa conta o próprio tempo pelo relógio do mundo. Quando ele acaba, só a pilha do topo age: soma o carvão da coluna, pede à simulação como ele assenta e troca os blocos de uma vez. As de baixo, ao tentar o mesmo, veem uma pilha acesa em cima e esperam.

## Forja de lupas

`sim/bloomery.rs` tem a estrutura, a carga e o tempo. A estrutura é uma pergunta por posição (`Gate::levels`), e a resposta "região não carregada" é diferente de "parede errada": uma forja na borda do mundo carregado não se desfaz.

O portão é o único com dados salvos e com tick. A cada segundo ele confere as paredes, recolhe o que caiu na chaminé e refaz a coluna. A coluna e as lupas são blocos sem dados, que mostram a quantidade pelo estado. A queima usa a hora do mundo em que acendeu, então termina certo mesmo com a região longe.

## Cliques nos dois lados

O cliente decide sozinho se tenta a outra mão. Toda parte de item responde igual no cliente e no servidor, e `lib.rs` repete no cliente que o aparelho usou o clique. Sem isso, um clique aciona os itens das duas mãos, ou põe no cliente um bloco que o servidor não pôs. Os blocos que abrem tela ficam em `blocks::has_screen`; um aparelho novo com tela precisa entrar lá.

Ao entregar um item ao jogador, o aparelho grava a retirada primeiro. Ao receber, guarda primeiro e só então esvazia a mão. O segundo caso evita perder o item, mas uma falha ao esvaziar a mão o duplicaria; nenhuma foi observada.

## Números

Temperatura de aparelho em milésimos de grau Celsius, em `i32`. De item em milionésimos, em `i64`, porque um vaso pesado aquece frações de milésimo por tick. Tempo em ticks. Sem ponto flutuante na simulação, para o resultado ser igual em qualquer máquina e para o valor salvo ser exato.

## Dados salvos

Todo block entity próprio grava `DataVersion`. Campos ausentes ou inválidos voltam ao valor de um aparelho novo, nunca causam pânico. Identificadores de blocos, itens e componentes são definitivos: mudá-los apagaria conteúdo de mundos existentes.

## Estruturas de vários blocos

O alto-forno elétrico tem um controlador, que trabalha, e portas, que só guardam. `sim/electric_blast.rs` diz o que cada um dos 35 lugares pede e devolve onde estão as portas, ou a primeira falha. A falha vira um número só, com o que falta, o andar e a casa, e a tela o transforma em frase.

O controlador confere a estrutura a cada 20 ticks e, de novo, antes de pôr ou tirar itens das portas: entre uma conferência e outra, alguém pode ter trocado uma porta por um baú. A energia é a soma das reservas das portas; a conta do trabalho é a mesma de qualquer máquina elétrica, e o que ela gasta sai das portas, da primeira para a última.

A rede elétrica só conhece a porta de energia, por `Live::node` e `deliver`. Como a turbina, ela só se liga ao fio pela frente.

A manutenção mora na porta, e não no controlador: trocar a porta traz os seis problemas de volta.
