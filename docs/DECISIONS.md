# Decisões

## 25/12/2026 · Preparar o projeto no Claude Code

Davi pediu uma pasta local com instruções permanentes e o prompt mestre para abrir no Claude Code. O código futuro usará Rust e terá o Horizon como plataforma alvo. A compatibilidade depende de verificação.

A auditoria precede a arquitetura definitiva para evitar criar módulos baseados em APIs inexistentes. Nenhuma versão, licença de distribuição ou alteração no motor foi aprovada por esta preparação.

## 25/12/2026 · Fixar o build do Horizon

Referência: nightly `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (jogo 26.4.1, Rust 1.99.1). A API nativa é experimental e quebra entre builds. Trocar de SDK é uma etapa própria, com testes antes e depois, nunca efeito colateral de outra tarefa.

## 25/12/2026 · Ambiente isolado por variáveis

`tools/env.ps1` e `tools/env.sh` apontam launcher, jogo, Cargo e Rust para `.runtime/`, que o Git ignora. A instalação do Horizon, do Minecraft, do Prism e do CurseForge de Davi não recebe nenhuma escrita. O consentimento de código nativo (`--trust-native-code`) foi dado só nesse ambiente isolado e vale para o nosso próprio mod.

## 25/12/2026 · Escrever em Rust nativo, sem usar o importador como caminho

O importador não converte Java nem KubeJS, e dados de 1.20 só têm as pastas renomeadas. Ele serve de inventário. Evidência em [COMPATIBILITY.md](COMPATIBILITY.md#importador).

## 25/12/2026 · Simulação pura separada do adaptador

As regras ficam em `mods/tfg/src/sim`, sem dependência do motor, e a crate `tfg-sim` compila os mesmos arquivos para testar. Alternativa descartada: uma crate compartilhada, porque o launcher exige projeto plano. Detalhes em [ARCHITECTURE.md](ARCHITECTURE.md).

## 25/12/2026 · Inteiros em milésimos de grau

Evita divergência de ponto flutuante entre máquinas e no valor salvo. `i32` cobre até 2,1 milhões de graus.

## 26/12/2026 · Começar pela fogueira

É o menor aparelho da cadeia do cobre que exige tudo o que era incerto: bloco próprio, clique com item, tick, calor, dados salvos e devolução de itens. Limites desta primeira versão: combustível representado por toras do jogo base, modelo vanilla de fogueira (nenhuma textura copiada) e status por mensagem, sem tela.

## 26/12/2026 · Fogueira e forja sobre a mesma queima

As duas diferem em espaços, combustíveis, chama inicial e no que acontece ao apagar. O resto é igual na referência, então há uma estrutura só (`sim::hearth`) com essas diferenças declaradas. O formato salvo da fogueira não mudou.

## 26/12/2026 · Vaso e molde sem tela nesta etapa

A outra mão faz o papel do espaço que a referência mostra na tela: minério na outra mão entra no vaso, molde na outra mão recebe o metal enquanto o botão estiver apertado. Permite provar a cadeia inteira antes de investir em telas, que chegam com o lascamento.

Retirar o vaso da forja é com a mão vazia. Agachar foi testado e descartado: com algo na outra mão, o jogo base ignora o bloco.

## 26/12/2026 · Só cobre nativo pequeno

Os minérios pobre, normal e rico têm capacidade térmica em conflito entre o TerraFirmaCraft e os scripts do TerraFirmaGreg. O pequeno tem valor único, então é o único incluído até o conflito ser resolvido por medição.

## 26/12/2026 · Lingote do jogo base

O resultado é `minecraft:copper_ingot`, para não criar um segundo cobre que depois precisaria ser unificado.

## 26/12/2026 · Lascar a argila do jogo base

`minecraft:clay_ball` abre a tela, como na referência, em que ela pertence à tag de lascamento. Com menos de cinco na mão, nada acontece. A argila só é gasta quando a peça é entregue, então desistir não custa nada.

## 26/12/2026 · Cada lado guarda o próprio desenho

Um menu sem bloco não tem dados sincronizados no Horizon. Cliente e servidor aplicam os mesmos cliques, como na referência, e só o servidor decide o resultado e entrega a peça. Um cliente adulterado só estraga o próprio desenho.

## 26/12/2026 · A peça nasce ao fechar a tela

Pegar o resultado fecha o menu, e o fechamento é o único lugar que gasta argila e entrega a peça. Assim não há dois caminhos que possam entregar duas vezes.

## 26/12/2026 · Forno de cova como um bloco só

As peças pousadas, a palha e as toras são estágios do mesmo bloco. A referência usa dois blocos, porque peças pousadas também servem de decoração. Isso não é necessário para a queima.

## 26/12/2026 · Palha por saque, com enxada

O capim cortado com enxada entrega uma palha a mais. Na referência, vale qualquer ferramenta afiada, e a enxada faz parte desse grupo.

## 26/12/2026 · Fogueira e forja nascem no mundo, não no inventário

Como na referência, as duas deixam de ter item. A fogueira sai do acendedor sobre gravetos e uma tora; a forja, de uma pilha de carvão acesa entre pedras. O isqueiro reacende, mas não monta fogueira do zero.

## 26/12/2026 · Uma ignição só

Isqueiro e acendedor chamam a mesma função, que pergunta ao aparelho se ele pode queimar. O acendedor gasta durabilidade sempre; o isqueiro, só quando acende.

## 26/12/2026 · A forja confere as paredes a cada tick

A referência faz isso quando um vizinho muda. O céu, porém, pode ser tapado de longe sem avisar a forja. A conferência só ocorre com ela acesa. O custo entra nas medições pendentes.

## 26/12/2026 · Cobre solto em todo o mundo da superfície

Raridade e espalhamento vêm da referência: um grupo a cada 70 chunks, em um raio de 14 blocos. Nela, só aparece sobre rochas extrusivas, que o jogo base não tem. O limite de 24 tentativas por grupo é estimativa nossa. O gelo fica de fora, porque o cobre surgiria no meio de um mar congelado.

## 26/12/2026 · Trocas provisórias por materiais do jogo base

O fole usa tábuas no lugar da madeira serrada, e a forja aceita pedra, pedregulho e tijolos de pedra no lugar das rochas do TerraFirmaCraft. Os pedaços de cobre usam a textura do bloco de cobre bruto. Nenhuma textura foi copiada do pack.

## 26/12/2026 · Quatro ferramentas de cobre

Picareta, machado, pá e enxada, porque o jogo base já tem o comportamento das quatro. Faca, martelo, serra, cinzel, foice e as armas dependem de regras próprias e ficam para quando algo precisar delas. Durabilidade, velocidade e dano vêm da referência. O nível de mineração 2 dela equivale ao do ferro.

## 26/12/2026 · Cabeça e haste em qualquer lugar da grade

A receita aceita a cabeça e qualquer item da tag `#c:rods`, sem forma, como na referência. O bônus de forja da cabeça não existe ainda, porque depende da bigorna.

## 26/12/2026 · Lingotes de cobre não viram ferramenta na bancada

As receitas de ferramenta de cobre do jogo base pulariam o molde. Um mod não pode substituir uma receita do jogo base por arquivo, mas pode mudar tags: `minecraft:copper_tool_materials` ficou vazia. Isso também desliga a espada, a lança e o reparo com cobre do jogo base. Madeira, pedra e ferro continuam valendo até existirem lascamento de pedra e bigorna.

## 26/12/2026 · Texturas próprias, desenhadas a partir dos padrões

`tools/make-textures.mjs` lê os desenhos de lascamento e gera as imagens das peças cruas, dos moldes e das cabeças. Nada é copiado do pack nem do jogo base, e um molde novo ganha imagem junto com a receita.

## 26/12/2026 · Samambaia não dá palha

Conferido nas tabelas de saque da referência: os capins dão palha com ferramenta afiada; as samambaias, não. A regra atual fica como está.

## 26/12/2026 · Teste do começo ao fim joga no terreno gerado

`journey.mjs` começa sem nada e não recebe item nem bloco. Quebra, recolhe, fabrica, lasca, queima e funde pelos mesmos cliques de um jogador. Comandos servem só para encurtar: levar o jogador até o lugar, tirar monstros e chuva e adiantar ou parar o relógio. A região é fixa na semente 7, porque o cobre é raro e o teste não mede sorte.

## 26/12/2026 · Vaso quente não abre

O vaso sai do forno a até 1400 °C. Como na referência, ele só aceita minério a 0 °C. Antes, aceitava quente e guardava o calor, o que encurtava a fusão na forja. Só o teste do começo ao fim mostrou isso, porque os outros recebiam o vaso já frio.

## 26/12/2026 · Argila e pedra na mesma tela

Cada material diz quanto precisa na mão, quanto gasta, quando gasta e o que espera das células fora do desenho. A argila paga ao receber a peça; a pedra, no primeiro golpe, mesmo que nada saia. São as regras da referência, em dados. Cada material tem o próprio menu, porque o cliente só sabe pelo menu qual cor desenhar.

## 26/12/2026 · Uma pedra solta só

A referência tem uma por tipo de rocha, mas o TerraFirmaGreg junta todas na mesma cabeça de pedra. Enquanto não houver rochas próprias, um tipo basta e não muda o caminho. A densidade no terreno é a da referência: 8 tentativas por chunk. Pedras e gravetos nascem depois da vegetação e antes da neve, na mesma ordem dela.

## 26/12/2026 · Toras só saem com machado

É a regra da referência e o motivo de o machado vir primeiro. Vale para toda a tag `minecraft:logs`. Sem machado a tora quebra, mais devagar, e não deixa nada.

## 26/12/2026 · Ferramentas de madeira, de pedra e fornalha sem receita

Mesmo caminho dos lingotes de cobre: as tags `wooden_tool_materials`, `stone_tool_materials` e `stone_crafting_materials` ficaram vazias. O efeito vai além do que queríamos: escudo e suporte de poções também perdem a receita, assim como as espadas e lanças de madeira e de pedra. Nenhum deles participa do caminho atual. O jogo registra um aviso por receita sem ingrediente ao abrir.

## 26/12/2026 · Pilha de toras e pilha queimando são um bloco só

A referência troca de bloco ao acender. Aqui o bloco é `tfg:log_pile`, com o estágio no estado: empilhada, com fogo encostado e acesa. As toras e a hora do fogo ficam nos dados salvos. Assim a pilha vizinha pode receber a hora em que vai acender, sem agendar tick.

O estágio do meio existe porque o aviso de vizinho mudado não dá acesso aos dados do bloco. Ele só marca; o tick seguinte acende.

## 26/12/2026 · Conferência da tampa por sorteio

A referência confere a cada tick aleatório do jogo, 3 sorteios entre 4096 blocos por tick. A pilha acesa já roda a cada tick, então sorteia ela mesma com a mesma chance.

## 26/12/2026 · Agachado, a tora empilha

Contraria a regra de não usar agachar como gesto de aparelho, mas é o gesto da referência, e quem responde é o item, não o bloco. Só acontece onde cabe uma pilha; fora disso, a tora vira bloco comum.

## 26/12/2026 · Bigorna de pedra solda, bigorna de cobre forja

É a regra dos níveis na referência: soldar pede um nível a menos que forjar. O caminho até a primeira chapa fica longo de propósito: 14 lingotes viram sete duplos na bigorna de pedra, e eles viram a de cobre. Por isso o teste da bigorna recebe os itens, e o do começo ao fim segue terminando na picareta moldada.

## 26/12/2026 · Mesmo alvo da referência para a mesma semente

O alvo de cada receita sai da semente do mundo e do nome da receita, pelo sorteio do jogo base. Reproduzimos o sorteio, com MD5 próprio, em vez de criar um: assim uma solução conhecida no TerraFirmaGreg vale aqui. Os alvos foram conferidos com uma conta à parte, feita fora do mod. As receitas mantêm os nomes `tfc:anvil/...` porque eles entram no sorteio.

## 26/12/2026 · Todos os golpes possíveis conferidos

Um teste percorre tudo o que dá para fazer com uma peça sem perdê-la e confere que cada receita tem solução nos 74 alvos possíveis, sempre com chance de bônus perfeito. Nenhum mundo fica sem saída.

## 26/12/2026 · A tela da bigorna só mostra o que o servidor manda

Sem plano escolhido, a grade de golpes vira a lista do que dá para fazer com a peça. Não há segunda tela nem estado no cliente. A referência abre uma tela à parte para escolher o plano.

## 26/12/2026 · Avisos dentro da tela

As recusas da bigorna, como peça fria ou falta de martelo, aparecem na própria tela por 3 segundos. No chat, a janela as cobria: vimos isso na imagem do primeiro teste. O aviso fica nos dados do bloco, de onde o teste o lê.

## 26/12/2026 · Trabalho na peça, plano de peça intocada na bigorna

A peça golpeada leva consigo trabalho, golpes e plano. A intocada não leva nada: o plano fica no bloco, para o lingote continuar empilhando ao sair. O efeito é o da referência, que apaga o plano de uma peça sem golpes ao retirá-la.

## 26/12/2026 · Lingote de cobre com capacidade 1,429

A referência tem dois valores e não achamos qual vence. Vale o do TerraFirmaGreg, porque o do TerraFirmaCraft é o que o pack procura substituir. Afeta só o tempo de aquecer e esfriar.

## 26/12/2026 · Montagem copia tudo da cabeça

As ferramentas de cobre usam a receita `minecraft:crafting_transmute`, que copia os componentes da entrada. Bônus e calor passam para a ferramenta, como na referência, sem código próprio.

## 26/12/2026 · Fundente com o que o mundo tem

Uma pedra calcária e o martelo dão 2 fundentes, como na referência. Enquanto não houver calcário, giz e mármore, valem calcita, espeleotema e escama de tartaruga. Os dois últimos já estão na lista da referência.

## 26/12/2026 · Funis não mexem na bigorna

O contêiner não expõe faces. A regra do que cabe em cada espaço vale na tela, e o motor pergunta a quem insere por fora sem dar acesso ao mundo. Automação da bigorna fica para quando houver um caso.

## 26/12/2026 · Primeira energia: caldeira, turbina, fio de cobre e trefila

É o que o pack usa primeiro, com os números dele. Entre a chapa de cobre e a trefila faltam nove metais, borracha, resina, tubos e a montagem do Create: uma era inteira, não uma receita. Evidência na [referência da energia](reference/FIRST_ENERGY.md#7-o-que-falta-entre-a-chapa-de-cobre-e-a-trefila).

## 26/12/2026 · Máquinas sem receita, fio com receita

Caldeira, turbina e trefila só vêm por comando ou modo criativo até existirem os metais delas. Uma receita provisória esconderia a distância que falta. O fio é o contrário: o pack deixa fazê-lo à mão com chapa e alicate de cobre, e a nossa bigorna já faz as peças do alicate. Por isso ele entra pelo caminho verdadeiro.

## 26/12/2026 · Fio de cobre nu em vez de cabo de estanho

O pack usa estanho com borracha. O cobre nu também conduz baixa tensão nele, perde quatro vezes mais e dá choque. É o único condutor do pack que o projeto consegue fabricar hoje, então a perda aparece desde a primeira máquina.

## 26/12/2026 · Rede de energia própria, sem a capacidade do motor

O Horizon tem uma capacidade de energia, mas ela só conhece quantidade. No GregTech cada pacote tem tensão, e disso dependem a perda, o calor do fio e a explosão. A rede fica em `sim/grid.rs`, e o vapor usa a capacidade de fluidos do motor, que basta para ele.

## 26/12/2026 · Rotas guardadas, refeitas só na rede que mudou

Cada gerador guarda o caminho até cada máquina. Um fio mexido derruba só as rotas que passam por ele. Rotas cortadas por região descarregada se refazem a cada 100 ticks. Rotas e calor dos fios vivem na memória e somem ao fechar o mundo; a energia fica salva nos aparelhos. Custo em [BENCHMARKS.md](BENCHMARKS.md).

## 26/12/2026 · Vapor passa por contato

A caldeira empurra vapor para o que encosta nela, como na referência. Encostada na turbina, dispensa cano, e o cano de vapor fica para depois.

## 26/12/2026 · Circuito programado na tela da trefila

O pack trocou o item pelo número escolhido na tela. Aqui é um botão: clique esquerdo sobe, direito desce. A dica diz o que aquele número faz.

## 26/12/2026 · Alicate herda da cabeça pelo gancho da bancada

As receitas do jogo base que copiam dados da entrada não têm forma, e a do alicate tem. O gancho que vê o resultado da bancada copia calor e bônus da cabeça. As outras ferramentas de cobre seguem com a receita pronta.

## 27/12/2026 · Bronze de bismuto primeiro

Os três metais dele têm veio de superfície em terreno comum. O bronze pede estanho e o bronze negro pede prata, que ficam quase só em montanhas. Qualquer um dos três serve para a bigorna de nível 2, então a escolha não fecha caminho. Evidência na [referência](reference/BRONZE.md#5-qual-o-jogador-alcança-primeiro).

## 27/12/2026 · Latão e metal desconhecido entram junto

Quem erra a proporção precisa receber alguma coisa. Sem bismuto, a mistura certa de cobre e zinco é latão; fora de toda faixa, é metal desconhecido. Os dois saem do molde como lingote e podem voltar ao vaso, como na referência.

## 27/12/2026 · A mistura guarda as partes, não o nome

O vaso salva quanto há de cada metal e calcula o nome na hora. Verter não toca nas partes: só a quantidade cai. Assim o arredondamento nunca tira uma liga da faixa nem cria metal.

## 27/12/2026 · Agachar devolve o minério do vaso

A referência tem uma tela de quatro espaços. Sem ela, um minério errado estragaria a liga sem volta. O gesto só vale com a outra mão livre e o vaso frio. A tela fica para depois.

## 27/12/2026 · Forja de lupas com o portão no comando

O portão guarda a carga, o relógio e o estado de aceso. A coluna derretida e as lupas são blocos que ele põe e tira. A referência faz o mesmo. A cada segundo ele confere a estrutura, então uma parede tirada apaga a queima e devolve a carga no portão.

## 27/12/2026 · Carga nova espera as lupas saírem

Na referência, uma carga nova apaga as lupas que ficaram no miolo, sem devolver nada. Aqui ela fica esperando na chaminé. É a única regra da forja mudada de propósito.

## 27/12/2026 · A lupa é a exceção ao nível do metal

Toda receita de bigorna pede o nível do metal dela, menos as duas da lupa: ela já é de ferro, mas a bigorna de bronze basta. Sem isso, a bigorna de ferro pediria outra bigorna de ferro. O teste que confere os níveis conhece essa exceção.

## 27/12/2026 · Ferro forjado derrete em ferro fundido

Não existe ferro forjado líquido nesta era do pack. A peça que derrete rende ferro fundido, que só enche o molde de lingote e dá o lingote de ferro do jogo base. Ele não vira ferramenta.

## 27/12/2026 · Ferramentas de ferro do jogo base sem receita

O pack também as desliga. Com elas, um lingote de ferro fundido pularia a forja de lupas e a bigorna.

## 27/12/2026 · A tela da bigorna recebe a primeira receita e o nível

Antes ia um bit por receita, com limite de 15. Agora vão o número da primeira receita da peça e o nível da bigorna, e os dois lados refazem a lista a partir da mesma tabela. Não há mais limite para o total de receitas. O limite que resta é de oito escolhas por peça, o tamanho da grade, e um teste o confere.

## 27/12/2026 · O aço vai em três partes, e o cadinho entra

O alto-forno do pack é feito com um cadinho no meio, cercado de tijolo refratário e aceso com coque. Pular qualquer um deles pediria uma receita provisória. A ordem é cadinho, alto-forno e, por último, tijolo e coque. Evidência na [referência](reference/STEEL.md#1-o-caminho-em-uma-linha).

## 27/12/2026 · O vaso assa, além de derreter

O caulim vira pó a 500 °C, em 20% das vezes. A tabela do vaso passou de "minério e metal" para "item e no que ele vira": derrete, assa ou fica igual. Vaso e cadinho leem a mesma tabela.

## 27/12/2026 · O cadinho quebrado leva o metal, e os itens caem

A referência guarda tudo dentro do item. Aqui só o metal vai com ele, no componente que o jogo base usa para blocos com dados; os itens dos espaços caem no chão, como em qualquer baú. Nada se perde nos dois casos.

## 27/12/2026 · Caulim em discos do jogo base

O veio do TerraFirmaCraft é um disco de raio 18. O do jogo base vai até 8. Em vez de escrever um gerador próprio, cada depósito é um punhado de discos menores, com as mesmas três camadas e a mesma raridade. Um gerador próprio fica para quando as rochas do pack entrarem.

## 27/12/2026 · Alto-forno só com tijolo isolado

O pack aceita duas paredes: tijolo refratário com chapas de metal por fora, 12 por andar, ou o tijolo isolado do TFC Better Blast Furnace, sem chapas. A primeira pede um bloco novo, a chapa posta no mundo. Fica a segunda, que é receita do pack e custa três chapas de ferro forjado por tijolo.

## 27/12/2026 · Uma chaminé para as duas forjas

A forja de lupas e o alto-forno puxam a carga da chaminé, mostram a coluna derretida e ferem quem pisa nela do mesmo jeito. Esse trecho foi para um módulo próprio, `chimney.rs`, e cada forja diz só o que aceita e quanto.

## 27/12/2026 · O barril guarda a pilha inteira

Ao fechar, o item sai do espaço da tela e vai para os dados do bloco. Guardar só o nome e a quantidade perderia o desgaste de uma ferramenta e o calor de um lingote. O bloco guarda a pilha como o jogo a grava, com todos os componentes.

Aberto, o que sobrou de uma receita espera em 16 espaços escondidos atrás do que a tela mostra. Na primeira versão ele esperava nos dados do bloco, e 16 de 80 argamassas sumiram ao quebrar o barril: na hora de remover um bloco, o mod não consegue transformar um nome salvo em item. O que está em um espaço, o próprio jogo solta.

## 27/12/2026 · Uma receita aceita item ou etiqueta

As receitas da bancada já aceitavam etiquetas, mas as dos aparelhos comparavam um item só. A areia do barril e as toras do forno de coque pedem etiqueta. O módulo `kinds.rs` resolve os dois casos, e só esses dois aparelhos o usam.

## 28/12/2026 · Um tipo de veio próprio

Os veios de superfície do pack não se fazem com os tipos de geração do jogo base: a forma vem de bolas somadas e a altura conta a partir do chão de cada coluna. O mod registra um tipo de `feature` que refaz a conta, com o mesmo sorteio e na mesma ordem. Com a mesma semente, os veios nascem nas mesmas coordenadas do TerraFirmaGreg. O que muda é o terreno em volta e a sorte de cada bloco dentro da forma.

## 28/12/2026 · Níquel e ouro em todo o mundo, estanho e prata na montanha

Na referência, cada veio escolhe as rochas dele, e a de estanho e a de prata só valem em montanha. O mundo ainda não tem essas rochas. Níquel e ouro nascem em qualquer lugar, como o cobre e os outros minérios pequenos, e o limite de montanha vale para os dois restantes, por uma etiqueta de biomas própria.

O veio de prata da referência tem seis partes de chumbo para quatro de prata. Sem chumbo no projeto, essas seis ficam rocha, para a prata não sair mais fácil do que lá.

## 28/12/2026 · Minério bruto com a capacidade do pack

Em 26/12 os minérios pobre, normal e rico ficaram de fora, porque o TerraFirmaCraft e o pack dão capacidades térmicas diferentes a eles. O lingote de cobre tinha o mesmo conflito, e nele já vale a do pack. O minério bruto segue a mesma regra: 1,429. Fica nas questões abertas até alguém medir no jogo original.

## 28/12/2026 · Um metal de ferramenta em uma linha

Com três metais novos, as tabelas de moldes, peças, batidas e soldas passariam de 200 linhas quase iguais. Lingote duplo, chapas, ventaneira, cabeças e bigorna têm a mesma receita em todo metal, e só mudam o nome e o nível. Agora a tabela `GEARS` tem uma linha por metal, e o resto sai dela.

Por isso o bronze e o bronze negro ganharam bigorna e ferramentas junto com o aço negro, embora ele só peça o lingote de bronze negro. Eles eram uma dívida do bronze, e o estanho e a prata eram o que faltava.

## 28/12/2026 · As proporções do bronze são as do pack

O projeto usava as do TerraFirmaCraft, com 88 a 92% de cobre. O pack apaga essa receita e põe outra, com 70 a 80%. Vale a do pack, como nas outras escolhas em que os dois divergem. Um vaso salvo com a mistura antiga passa a mostrar metal desconhecido até alguém pôr mais estanho nele.

## 28/12/2026 · Caldeira com receita, carcaça sem a borracha

A caldeira é a primeira das três máquinas cujas peças o jogador consegue fazer, e ganhou a receita do pack. A carcaça também a tem, mas pede dois cabos, e a borracha deles vem de uma prensa do Create e de uma fornalha de ligas. A placa de borracha entrou como item, sem origem, e só aparece por comando. Uma receita provisória para ela esconderia o que falta.

## 28/12/2026 · Cada fio é uma linha de uma tabela

Com o estanho são três condutores. Tensão, corrente, perda e se é nu ficam em `CONDUCTORS`, e o bloco, a dica, o choque e a rede leem dali. O cabo não dá choque porque a linha dele diz que não é nu.

## 28/12/2026 · Tijolo sem argamassa é recusado na bancada

O jogo base faz o bloco com quatro tijolos, e um mod não pode trocar a receita dele nem esvaziar uma etiqueta, porque ela pede o item direto. O gancho que vê o resultado da bancada o apaga quando não há argamassa na grade. A receita do pack, com cinco tijolos e quatro argamassas, está no nosso espaço de nomes. O livro de receitas deve continuar a mostrar a antiga, o que não foi conferido.

## 28/12/2026 · Publicado em LGPL-3.0, com EUPL-1.2 no que vem do TerraFirmaCraft

Davi autorizou publicar com o nome TerraFirmaGreg-Rust-Edition e pediu o menor risco jurídico possível. O projeto usa a licença dos originais em vez de uma própria: LGPL-3.0, só a versão 3, porque o pack e o GregTech não oferecem versões posteriores, e EUPL-1.2 nos 38 arquivos que refazem regras do TerraFirmaCraft. Cada arquivo derivado diz de onde veio, e o `NOTICE.md` junta créditos, avisos e um caminho para os autores pedirem correção.

Os commits passaram a usar o endereço privado do GitHub no lugar do e-mail pessoal. Para isso o histórico local foi reescrito uma vez, antes do primeiro envio, sem mudar o conteúdo de nenhum commit.

## 28/12/2026 · A borracha pelo caminho do pack, inteiro

A borracha mais curta seria uma receita provisória. O caminho do pack passa por uma prensa movida a eixo, e ela pede quase tudo o que vem antes da eletricidade: aço azul, válvula eletrônica, braço mecânico e duas máquinas a vapor. Davi pediu a borracha primeiro e o mod completo passo a passo, então entrou o caminho inteiro. Cada peça dele volta a servir mais adiante.

Ficou de fora só o que tem outro caminho no pack ou depende de um mod ainda ausente. A lista está em [NEXT_STEPS.md](NEXT_STEPS.md).

## 28/12/2026 · Só a manivela, e só enquanto gira

De todo o Create, a prensa e o braço pedem uma fonte de força, um eixo e uma roda. A manivela basta para os dois: 64 de esforço, contra 16 da prensa e 8 do braço. Roda d'água, correias e velocidades diferentes ficam para quando algo pedir.

No original, o braço só recebe o item pela face da mão, que fica embaixo. Aqui qualquer face serve, menos as duas pontas do eixo, onde o clique prende a manivela ou outro eixo.

Sem força, a prensa para onde está e segue quando a força volta. É uma simplificação.

## 28/12/2026 · Enxofre pelo cristal de caverna

O pack tem três fontes. O cristal no chão das cavernas fundas não pede veio novo nem picareta melhor, e o látex precisa de pouco. Os dois veios ficam para depois.

## 28/12/2026 · A árvore do látex é a da selva

As árvores próprias do pack pedem geração de mundo, blocos de madeira e mudas, uma fatia inteira. A tora da selva faz o papel da sumaúma, e o pinheiro, o da conífera. O tronco precisa ser de uma árvore de verdade: tem que subir até folhas que ninguém pôs à mão.

## 28/12/2026 · Moldes, aglomerado e pistão

- **Moldes de chapa e de bola:** o pack os faz na mesa de artesão, que ainda não existe aqui. Vale a receita original do GregTech, na bancada, com o mesmo gasto de aço.
- **Aglomerado:** o pack usa a tigela de mistura do Firmalife. Aqui é na bancada, com a mesma proporção.
- **Pistão:** a receita fácil do jogo base é recusada, como a do bloco de tijolos. Só vale a do pack, com engrenagens e chapa de liga vermelha.

## 28/12/2026 · Nome curto nas máquinas a vapor

"High Pressure Steam Alloy Smelter" não cabe no título da tela. O item se chama "Steam Alloy Smelter", e a dica dele diz que é de alta pressão. A caldeira perdeu o "a vapor" em português pelo mesmo motivo.

## 28/12/2026 · O mod se chama Ferrugem

A equipe do TerraFirmaGreg respondeu ao aviso e pediu para não usar o nome dela. Davi escolheu Ferrugem, com a sigla FRG. O nome antigo sai do título, do manifesto e da descrição. Créditos, licenças, fontes e o aviso de projeto não oficial ficam, porque dizem de onde vêm as regras. As decisões anteriores não foram reescritas.

## 28/12/2026 · O id do mod é `frg`

Davi pediu a troca de `tfg` para `frg`, se manter o antigo pudesse dar problema. Pode, por dois motivos. `tfg` é o id do próprio pack (`TFGCore.java:23`, no Core-Modern), e recursos ou dados dele usariam o mesmo espaço de nomes que os nossos. E o id fica gravado em cada bloco e item salvo: trocar depois quebraria os mundos de quem já joga.

- **O que mudou:** pastas, pacotes, blocos, itens, receitas, etiquetas, textos, geração do mundo, dados salvos, roteiros e a instância de teste, que agora é a `frg-dev`.
- **O que não mudou:** nenhuma regra do jogo. Nada foi redesenhado nem refeito.
- **Onde `tfg` ficou:** nas referências, no inventário, nos caminhos do código do pack e nos nomes de receita dele que a simulação cita. As evidências antigas de [COMPATIBILITY.md](COMPATIBILITY.md) e o histórico também ficaram como estavam.
- **Mundos antigos:** os de teste não passam para o id novo. Não há conversão, porque ninguém jogou ainda. Eles continuam no disco, com as builds antigas.

## 28/12/2026 · A primeira cola é a da prensa

O extrator de cola do pack é elétrico, e o circuito que o faria pede cola. O a vapor não tem saída de líquido. O caminho do pack, e o do mod, é a prensa puxando o ar sobre a resina pegajosa na bacia quente.

- **Bomba sem canos:** ela encosta na bacia e no bocal. Os canos do Create são uma fatia própria, e nada até a primeira máquina precisa deles.
- **Bocal só com cola:** é a única receita dele aqui. Aceitar qualquer líquido só daria um jeito de entupi-lo.

## 28/12/2026 · Papel com a alga do jogo base

A esteira do pack se faz com algas do TerraFirmaCraft, que ainda não existem aqui. Vale a do jogo base, nas mesmas três. Pelo mesmo motivo ela também dá a barrilha do vidro, sem secar antes.

## 28/12/2026 · Vidro sem fornalha, e nada de atalho

O bocal pede uma vidraça, e sem fornalha o vidro não tinha origem no jogo. O achado veio de um teste novo, `reach.rs`, que parte só do que o mundo dá e segue todas as receitas até o fim. O vidro passou a sair como no pack: mistura de areia, barrilha e cal, na fornalha de ligas com o molde de bloco, e a serra corta a vidraça.

Com isso, duas receitas do jogo base viraram atalho e são recusadas, como já eram a do bloco de tijolos e a do pistão: seis vidros em vidraças e cana em papel.

## 28/12/2026 · Cobre e ferro saem de veio

A conta de quanto custa cada marco, em [PACE.md](reference/PACE.md), mostrou que a linha elétrica pediria seis mil pedrinhas do chão. Cobre, bismuto, zinco, hematita, limonita e magnetita passam a ter os veios de superfície do pack, com o nome, a raridade, a densidade e a altura dele. Eles já eram do tipo que o mod sabe desenhar, e nenhum pede as rochas do TerraFirmaCraft para existir.

As manchas de pedrinhas que o mod espalhava saíram. No pack, a pedrinha avisa que há um veio embaixo; as nossas não avisavam nada, e quem cavasse ali não acharia minério. Isto substitui a decisão de 26/12 sobre a raridade e o espalhamento delas.

O cobre, o ferro e o ouro do jogo base deixam de nascer no mundo comum. Nada aqui os derrete, e ao lado dos nossos eles só enganariam. Ficam os veios grandes de cobre e de ferro do jogo base: são parte do ruído do terreno, e tirá-los pede trocar o arquivo inteiro que o descreve.

## 28/12/2026 · Minério triturado na mó e lavado na água

A primeira versão da conta de custo dizia que o ritmo era o do pack. Não era: nele, a mó tritura o minério e a água o lava, e um normal passa de 36 para 100 mB. O mod ganhou as cinco formas do pack, com os números dele, em [ORE.md](reference/ORE.md).

- **A água do mundo lava sem aparelho**, como no pack. O barril também, e gasta 10 mB por minério.
- **O pó puro ficou de fora.** Ele sai do triturador elétrico, que pede diamante e ainda não existe aqui. O de baixa tensão não tira mais metal que a mó, então não há pressa.
- **A mó vale desde a pedra**, e até as pedrinhas do chão rendem mais nela: quatro dão um lingote, em vez de nove.

## 28/12/2026 · Livro de receitas próprio

O guia diz a ordem, mas nenhuma tela dizia quantas chapas vão em uma peça ou de quanto a quanto vai cada metal em uma liga. Sem isso ninguém joga o mod sem abrir o código.

Há duas versões do JEI para o Horizon. Nenhuma serve de base: cada uma só carrega na build exata do jogo para a qual foi feita, e as duas leem receitas de arquivo, enquanto as nossas máquinas têm tabelas em Rust. A tela própria lê essas tabelas, então não tem como discordar do jogo. Se uma das duas estiver instalada, R e U sobre um item ficam com ela, e o nosso livro continua no botão e na tecla fora do inventário.

A lista de receitas, que só existia no teste de alcance, virou `ways.rs`. A tela e o teste usam a mesma, e o teste acusa um item que a tela não saberia explicar.

## 29/12/2026 · O nome Ferrugem vai ao GitHub

Davi autorizou o envio dos commits com o nome novo. Foram doze, até `26f0567`. O endereço do repositório ainda tem o nome antigo, e mudá-lo é uma decisão à parte, como a de responder à equipe do TerraFirmaGreg.

## 29/12/2026 · Seis máquinas de uma vez, com uma tabela só

Triturador, torno, compressor, forno elétrico, fornalha de ligas e martelo de forja diferem só no que fazem: nenhum tem tanque nem circuito. Entraram juntos, como seis linhas em `KINDS` e seis tabelas em `sim/workshop.rs`. Números e fontes em [FACTORY.md](reference/FACTORY.md#7-a-oficina).

- **A máquina a vapor e a elétrica usam a mesma tabela.** No GregTech também é assim. A fornalha de ligas a vapor passou a fazer bronze, latão e os aços de alto carbono, que já fazia no pack e não fazia aqui.
- **O molde é uma entrada com quantidade zero.** Precisa estar na máquina e não se gasta. Um campo a mais em toda receita só para isso não se pagava.
- **O martelo de forja entrou antes da vez.** Não estava na lista, mas sem ele a fornalha de ligas faz um aço que volta para a bigorna. Com os dois, o aço sobe sozinho.
- **Nenhum pó de metal.** O pack usa ferro, aço e bronze em pó na fornalha de ligas e no misturador. Os lingotes fazem as mesmas ligas, e os pós só vão ter uso com o misturador.

## 29/12/2026 · O item pronto sai pelo lado que a chave escolhe

A regra é a do GregTech, com a mesma leitura de meio, borda e canto da face. Duas coisas são nossas:

- **O lado fica no estado do bloco**, e não nos dados salvos da máquina. Assim o bocal aparece no lugar certo sem mandar nada ao cliente, e a máquina quebrada volta sem saída escolhida.
- **A máquina recusa o que não usa.** No GregTech, um item errado que chega pelo funil ocupa a entrada e trava a fila até alguém ir tirar. Aqui o funil o segura. E cada item fica em um espaço só, para um metal não ocupar o lugar do outro na fornalha de ligas.

A esteira continua sendo só uma peça. No GregTech ela também vira uma tampa que puxa itens; com a saída da própria máquina, não há pressa.

## 29/12/2026 · O repositório passa a se chamar Ferrugem

A pedido de Davi, o repositório público deixou de se chamar TerraFirmaGreg-Rust-Edition. O endereço antigo redireciona para o novo, e por isso nenhum outro repositório pode usar o nome antigo. A pasta local não mudou. Davi disse que a resposta à equipe do TerraFirmaGreg já foi enviada.

A descrição do repositório continua a citar o TerraFirmaGreg Modern como origem das regras, não como nome do mod.

## 29/12/2026 · O alto-forno elétrico inteiro, com a serpentina do pack

O alumínio abre a média tensão, e só sai do alto-forno elétrico. Números e fontes em [MEDIUM_VOLTAGE.md](reference/MEDIUM_VOLTAGE.md).

- **A receita da serpentina é a do pack.** A primeira leitura trouxe a do GregTech, com folha de bronze. O pack a troca por aço azul e tijolo de magnésia, e com isso o misturador, a terra de pisão e o molde de lingote entraram nesta fatia.
- **Duas portas de energia de baixa tensão bastam.** É a regra do GregTech, e dispensa o transformador.
- **A tela diz qual bloco falta e onde.** No GregTech há uma prévia em três dimensões da estrutura. Aqui ela não existe, e sem uma pista ninguém acerta 35 lugares.
- **A manutenção entrou.** O pack a deixa ligada. Ela pede o pé de cabra, que só serve para isso por enquanto.
- **Os veios fundos trocam a pedra comum.** No pack, a safira só nasce no quartzito e na ardósia, que ainda não existem aqui.
- **O sinal nas cavernas** veio junto, porque um veio de y −50 a 20 quase nunca aparece na superfície. Os doze veios antigos também o têm na referência, e ficaram sem ele por enquanto.

## 31/12/2026 · rustfmt e clippy só no Rust do projeto

Baixados do site oficial do Rust, na versão 1.99.1, a mesma do compilador, com a soma SHA-256 conferida. Os quatro executáveis foram copiados para o Rust em `.runtime/launcher/rust`. Nada foi instalado no Windows.

O código segue `use_small_heuristics = "Max"`, que é o estilo em que já estava escrito: com ele a formatação muda 280 trechos, e com o padrão, 2181. Ela vai em um commit só dela.

## 31/12/2026 · A lavadora, as centrífugas e o diodo

- **O arsênio vem do realgar.** A cobaltita, que já existia, também o tem, mas só o solta a 60 EU por tick, que é média tensão, e a média tensão pede o diodo, que pede arsênio. O pack quebra esse círculo com o veio de realgar, e o mod fez o mesmo.
- **Três saídas, e não seis.** É o que as receitas de agora usam. A tela cabe na altura das outras máquinas.
- **Tudo ou nada nas saídas.** A máquina só começa se couber o que ela pode vir a dar, mesmo o que sai por sorte. É a regra do GregTech, e evita perder um pó raro.
- **Circuito 1 separa e circuito 2 só limpa,** como no pack. A máquina sai da bancada sem circuito, e quem não escolhe não lava: a tela avisa, e o livro de receitas diz qual é qual.
- **O veio de realgar traz só o realgar.** A calcopirita e a zeolita, que são seis em cada sete blocos dele, ficam como rocha até existirem.
- **O título da máquina é escrito pelo mod,** porque o do jogo não quebra nem corta. Mudar os nomes para uma sigla caberia, mas diria menos a quem nunca jogou o GregTech.
- **Os sinais de caverna entraram em todos os veios de uma vez,** porque é a mesma conta. O mapa novo muda; mundos já gerados, não.

## 01/01/2027 · A baquelite e o circuito de média tensão

Números e fontes em [MEDIUM_VOLTAGE.md](reference/MEDIUM_VOLTAGE.md#7-do-creosoto-ao-circuito-de-média-tensão).

- **Cada líquido tem um tanque certo.** No GregTech qualquer um vai a qualquer tanque, e a máquina recusa o repetido. Aqui o motor do jogo é que enche, e ele poria metano nos dois tanques do reator, sem deixar lugar para o oxigênio. Com a lista de cada tanque escrita, isso não acontece.
- **O hidrogênio que não cabe se perde.** A alternativa era copiar a regra da referência, e aí o eletrolisador pararia a cada quatro baldes até alguém o esvaziar. Lá existe a tampa de descarte; aqui, não, e nenhuma turbina do pack queima hidrogênio.
- **Jogar fora com o clique direito no tanque.** Não existe na referência. Troca de receita em um reator deixa sobras, e a única saída era quebrar a máquina.
- **O circuito entrou junto com a placa.** Era só mais uma montagem no braço, e sem ele a placa fenólica não servia para nada. O motor e a carcaça ficaram para a próxima etapa, com a primeira máquina que os usa.
- **O lubrificante e o gás carbônico do creosoto ficaram de fora,** porque nada no mod os gasta.

## 01/01/2027 · A média tensão

Números e fontes em [MEDIUM_VOLTAGE.md](reference/MEDIUM_VOLTAGE.md#8-o-motor-a-carcaça-e-a-linha-de-128-v).

- **O transformador entrou junto.** A turbina de média tensão pede o vapor de dezessete caldeiras, e em volta dela cabem cinco. Sem cano de vapor, ela sozinha nunca chegaria à potência cheia. Com o transformador, quatro turbinas de baixa já movem a primeira máquina.
- **A primeira máquina é o eletrolisador.** Uma trefila ou uma dobradeira de média tensão só faria o mesmo mais depressa. O eletrolisador abre duas receitas que a baixa tensão não faz, e uma delas dá alumínio de um minério que já existe nos veios.
- **Uma tabela de receitas para as duas tensões.** Cada máquina filtra as que aguenta e acerta o prazo pela tensão. Uma máquina nova de média tensão é uma linha, e não outra tabela.
- **Explodir e queimar, como na referência.** O pack deixa as duas regras ligadas. O livro e o guia avisam antes, e a dica do bloco diz quantos volts ele aguenta.
- **O flúor da mica e a água da terra de pisão ficaram de fora.** Nada no mod usa o flúor, e a água pediria um terceiro tanque de saída para um balde que já sai de graça do rio.
- **A caldeira grande de bronze ficou para a próxima etapa.** Com ela a turbina de média tensão passa a valer a pena.
