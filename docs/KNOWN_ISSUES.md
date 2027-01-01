# Pendências técnicas

## Ambiente

| Sintoma | Causa | Contorno |
| --- | --- | --- |
| `git` recusa a pasta com "dubious ownership" | A pasta pertence a outro usuário do Windows (`CodexSandboxOffline`) | Por comando: `git -c safe.directory=C:/caminho/do/projeto status`. Nenhuma configuração global foi alterada |
| `rustc-LLVM ERROR: out of memory` ao testar o mod | Cerca de 1 GB de memória livre e SDK grande | `CARGO_BUILD_JOBS=1`, `CARGO_INCREMENTAL=0` e sem símbolos de depuração. Ver README |
| O launcher devolve o terminal antes de terminar | É um executável de janela | Usar `Invoke-Horizon` (PowerShell) ou `horizon` (Bash) dos scripts de ambiente |
| `cargo fmt` e `cargo clippy` não existem | O Rust do launcher não traz esses componentes, e uma atualização dele os perde | Baixar `rustfmt` e `clippy` da mesma versão em <https://static.rust-lang.org/dist/>, conferir a soma e copiar os executáveis para o `bin` do Rust em `.runtime/launcher/rust` |
| Recursos "prepared, no sounds" | Sons, idiomas e panorama não foram baixados | Não afeta o teste sem janela. O idioma português não foi verificado |

## Horizon

- **Uma parte por tipo e identificador.** Todo `BlockEntityPart` já é um `BlockPart`. Registrar também com `block_part` faz o jogo recusar o mod: `Fire is attached to frg:fire_pit twice`. Só apareceu ao abrir o jogo: nem a compilação nem os testes unitários acusaram.
- **Build dentro da pasta do launcher só abre pelo botão Play.** O jogo sai com código 78 e "isn't registered in run-leases". É a trava que impede apagar arquivos em uso. O teste roda uma cópia em `.runtime/ingame/builds`, caminho que o motor prevê para desenvolvimento. O registro não foi alterado.
- **Responder só no servidor aciona a outra mão.** O cliente não vê a resposta das partes de bloco nem a de um item que devolve `None` no lado dele. Sintoma observado: um clique mostrava o vaso e também desenformava o lingote. Ver [ARCHITECTURE.md](ARCHITECTURE.md#cliques-nos-dois-lados).
- **Agachado com algo na outra mão, o bloco não recebe o clique.** É regra do jogo base. Não usar agachar como gesto de aparelho.
- **Sem janela, os comandos de tela não respondem.** Com `--headless`, `horizon-ctl screen` esperou até o limite e o jogo seguiu normal. Telas, cliques em pixels e imagens precisam de `--offscreen`, que desenha em uma textura e exige placa de vídeo. No harness, é a opção `draws`.
- **`sounds` no JSON de bloco pede o nome de um bloco**, não o de um conjunto de sons. Com `minecraft:grass` o jogo recusou o mod ao abrir; a compilação não acusou. Aconteceu de novo com `minecraft:metal`: o compilador do mod aceita, e o jogo fecha ao abrir.
- **Condições de saque usam `"type"`** nesta versão, não `"condition"` como nas anteriores.
- **Um item dado por comando leva até um tick para chegar ao cliente.** Um roteiro falhou uma vez por escolher o item 47 ms depois do `give`. O `game.give` do harness espera a entrega.
- **Durabilidade exige dois componentes no JSON do item**: `minecraft:max_damage` e `minecraft:damage` com 0. Só com o primeiro, o item nunca se gasta e nada avisa.
- **Um bloco com modelo `minecraft:stone` herda a exigência de picareta.** Sem `"requires_tool": false`, quebrar com a mão não dá saque. Quebrar por comando esconde isso: os roteiros quebram com a mão.
- **Geração do mundo não chama as partes de bloco com acesso ao nível.** A regra de apoio do cobre solto mora no `placed_feature`.
- **O conteúdo de um aparelho que cai pode ser recolhido na hora.** Quem está encostado o recebe antes de o teste olhar o chão. `game.owned` soma inventário e chão.
- **Cada build ocupa uns 400 MB**, em `.runtime/launcher/versions`, e os roteiros usam uma cópia dela. Em 28/12/2026 o disco encheu com 52 cópias, e os roteiros pararam no meio. Agora só a cópia da build atual fica. As builds originais o launcher não apaga sozinho: em 31/12/2026 eram 80, e as antigas saíram com autorização de Davi. Antes de apagar outras, veja em `.runtime/launcher/instances.json` quais as instâncias usam.
- **Dois jogos ao mesmo tempo** cabem nesta máquina, com cerca de 0,5 GB cada um sem janela, mas as respostas atrasam. Roteiros devem esperar pelo resultado (`game.until`), não por um número fixo de ticks.
- **Um mod não substitui receita do jogo base por arquivo.** Sob `minecraft:` só valem tags, `atlases` e definições de item. Para desligar uma receita, esvazie a tag dos ingredientes dela. Isso vale contra nós também: a receita do pistão pedia `#minecraft:stone_crafting_materials`, que o mod esvazia, e não dava nada. As nossas usam `#frg:cobblestones`.
- **`horizon-ctl tp` é recusado em sobrevivência quando o destino esbarra em bloco sólido**, porque anda pelo cliente e o servidor devolve o jogador. A resposta diz `ok` mesmo assim. O comando `/tp` do servidor funciona sempre.
- **A tela não informa o próprio tamanho.** Com `--offscreen`, a janela tem 1280×720, valor fixo no harness.
- **O cliente só conhece os blocos carregados.** Um roteiro que reduz a distância de visão longe do acampamento passa a ler o lugar como vazio.
- **Uma mão que esvazia no meio de vários cliques passa a retirar.** Vale para o jogador e para os roteiros: no forno, o clique seguinte à última tora tira uma.
- **O cliente quebra o bloco antes do servidor.** O item pode chegar um tick depois da resposta de `break`; com a máquina ocupada, a quebra inteira atrasa. Um roteiro trocou o bloco nesse intervalo e perdeu o saque e o gasto da ferramenta. Espere o gasto ou o item com `game.until`, e não compile nada durante os testes.
- **Durante o próprio tick, um block entity não acha os seus dados no mundo.** A leitura volta vazia, sem erro. Sintoma observado: uma coluna de 32 toras rendeu 4 carvões, porque a pilha do topo contava zero. Use os dados que vêm no evento.
  - Aconteceu de novo com a manivela: ao seguir a rede no próprio tick ela lia a si mesma como parada, e nada girava. Os testes fora do jogo passavam, porque o mapa deles tem todos os dados. Ao seguir vizinhos a partir de um bloco, trate a posição dele à parte.
- **O aviso de vizinho mudado não lê nem escreve os dados do bloco.** Dá para trocar o estado. Quem precisa dos dados marca o estado e age no tick do block entity.
- **Clique agachado chega ao item antes do bloco.** O harness segura a tecla e clica com `game.sneak`, porque cada ação solta as teclas ao terminar.
- **O relógio adiantado varia muito de ritmo.** O normal é de 160 a 250 ticks por segundo; com a máquina ocupada, caiu para cerca de 45. O limite do harness acompanha o pedido.
- **Com um bloco ao alcance, a pedra não abre a tela de lascamento**: vale a regra dos itens que viram bloco, como na referência. Um roteiro falhou debaixo de folhas.
- **Receitas com tag vazia deixam um aviso cada uma no registro ao abrir o jogo.** São as que desligamos de propósito.
- **A cor das linhas de dica vai em ABGR**, com vermelho e azul trocados em relação a `fill` e `text`. O laranja saiu azul e só a imagem mostrou.
- **A tela aberta cobre o chat.** Avisos ligados a uma tela precisam aparecer nela.
- **Dois jogos que desenham atrasam os ticks um do outro.** Um vaso verteu 126 de 144 mB no tempo que bastava. Dá para emparelhar um roteiro que desenha com um que não desenha, nunca dois que desenham.
- **O teste do começo ao fim já perdeu uma pilha de toras por sorte.** Ela queimou nos cerca de 100 ticks entre acender e tampar, como manda a regra. O roteiro agora para o relógio do mundo nesse trecho.
- **`collect` às vezes termina com o item ainda no chão.** O do começo ao fim falhou assim uma vez: a pedra caiu a 0,9 bloco do jogador, e o inventário não a tinha. Para saber se algo caiu, conte com `game.owned`.
- **`collect` deixa o jogador onde o item caiu.** O item salta ao acaso, e uma vez o jogador parou sobre o bloco que o teste da pedra ia tirar, caiu e morreu; o erro aparente era um inventário vazio. Antes de abrir buraco, o roteiro leva o jogador a um lugar fixo.
- **O tick não avisa quando um espaço do contêiner muda.** A bigorna confere os seus a cada tick.
- **`horizon-ctl` não mostra os números que o menu sincroniza.** O que um teste precisa ler fica nos dados do bloco, com `data get block`.
- **O arquivo em `horizon/fluid/` só dá a aparência.** O fluido em si nasce com `declare_fluid` no registro. Sem isso o jogo fecha ao abrir, com "requested unknown fluid". Nem a compilação nem os testes unitários acusaram. Com um trecho `world` no mesmo arquivo, o Horizon declara tudo sozinho: o fluido, o que escorre, o bloco e o balde. Foi assim com a água de cal e o creosoto.
- **Tamanho de pilha não é componente no JSON do item.** `max_stack_size` fica ao lado de `template`. O `native-build` recusa e diz isso.
- **Todo menu precisa de ao menos um espaço.** O da turbina fica escondido na tela e não aceita nada.
- **Quem encosta em um bloco não traz a hora do mundo.** O evento do choque não dá acesso ao relógio, então o mod o guarda a cada tick do servidor.
- **Peças com calor diferente não empilham.** A segunda dupla de hastes ocupa outro espaço do inventário. Um roteiro que esperava uma pilha só montou a receita errada.
- **A carga de uma máquina no roteiro dura pouco.** A 30 EU por tick, os 2048 EU acabam em 68 ticks, e carregar dezesseis máquinas por comando já gasta metade disso. Sem energia o trabalho volta ao começo, e a peça nunca sai. O roteiro do alto-forno elétrico para o relógio do mundo enquanto carrega.
- **Um líquido sem a parte `world` no JSON só existe como desenho.** O código que pede a chave dele faz o jogo recusar o mod ao abrir, com `requested unknown fluid`. O vapor é assim, e só passa entre tanques. Para ter balde e ser empurrado por uma máquina, mesmo um gás precisa dela.
- **O menu manda cada número em 16 bits.** Acima de 32.767 ele chega errado, e o que passa da conta de `data_slots` no JSON do menu some calado. Um tanque de 48.000 mB vai em dois números, baldes e resto. O teste da tela confere os dois limites.
- **Com o mundo parado, a tela não muda.** Um `data merge` com `tick freeze` grava no bloco, mas a máquina só conta para a tela no tick seguinte. O roteiro precisa de um ou dois ticks antes da imagem.
- **Textura que falta não dá erro.** O item vira um quadrado rosa e preto, sem uma linha no registro do jogo. O teste `nothing_is_drawn_as_the_missing_texture` segue cada item e cada bloco até o arquivo.
- **`find-block` conta em uma caixa, não em uma bola.** São 64 blocos para cada lado do olho, e ele acha também os veios vizinhos. A conta do roteiro dos veios olhava um veio só, e a tolerância escondia o erro até dois veios de cobaltita caírem a 69 blocos um do outro.
- **Nem todo mapa de altura mostra o chão.** `ocean_floor` conta as folhas, e o roteiro dos veios tomava a copa da árvore pelo chão. `motion_blocking_no_leaves` conta a água. O chão é o mais baixo dos dois.
- **A resposta de um comando chega antes de a linha dele aparecer no chat.** O roteiro que acelera o relógio (`game.sprint`) lia o chat para saber se tinha acabado, e em um mundo recém-aberto, com o chat vazio, seguia sem esperar. O forno de cova falhou assim, depois de 32 ticks em vez de 4070. Agora só vale um aviso novo, acima das linhas que já estavam lá. Um segundo roteiro da mesma rodada tinha esperado pouco sem acusar; os registros de todos foram conferidos, e os dois, repetidos.
- **O menu corta os números que passam de `data_slots`.** O campo fica em `horizon/menu/*.json`. O que sobra chega como zero, sem erro nem aviso; só a imagem mostrou. O teste `the_menu_declares_every_number_the_screen_needs` cobre a bigorna, não as máquinas.
- **`swapHands` leva junto o que está na mão.** Dois roteiros do bronze esvaziaram ou perderam o vaso assim. Para trocar só a outra mão, use `item replace entity @s weapon.offhand`.
- **O alicate recém-montado às vezes aparece sem calor e sem bônus.** Em 16 montagens seguidas, o servidor tinha o bônus em todas, e o cliente mostrou duas sem ele, até abrir a próxima tela. A causa é a previsão do cliente, que não conhece o que o gancho `prepare_item_craft_result` mudou. O bloco de tijolos a confirmou: recolhido depressa com shift, ele aparece no inventário do cliente e some quando o servidor responde. Só afeta o que se vê. Um roteiro que confere o resultado da bancada pergunta ao servidor, com `clear @s item 0`. As outras ferramentas copiam os dados pela própria receita, e o problema não apareceu nelas.
- **Acrescentar algo à geração do mundo muda a posição do que já nascia ali.** Com os dois minérios do bronze, a região fixa do teste do começo ao fim passou de 13 cobres para 6; com os três do ferro, para nenhum. O acampamento do roteiro agora é um lugar fixo do terreno, e o cobre que falta vem de uma região vizinha.
- **Uma tag de bloco que não existe derruba o mod inteiro.** Com `#c:concretes` em uma tag nossa, o jogo recusou o pacote de dados ("unresolved block tags") e todos os blocos do mod viraram desconhecidos. A build não acusa. Os concretos entram um a um, pelo nome.
- **Pisar em um bloco não dá acesso ao mundo.** O gancho `block_step_on` não recebe o jogo, então quem fere é o portão da forja de lupas, no tick dele, a cada meio segundo.
- **O cliente não atravessa parede no `horizon-ctl tp`.** Ele responde `ok` e o servidor devolve o jogador. Os roteiros da forja de lupas usam `/tp`.
- **O martelo de pedra dura 48 golpes.** Da lupa à chapa vão 26, e as quatro cabeças levam mais do que os 22 que sobram. O roteiro do ferro parou sem martelo até receber um segundo.
- **Item largado ao lado de fogo pode queimar.** O fio que derrete deixa fogo no lugar dele. De 64 aparelhos quebrados ao lado de uma chama, 17 sumiram; sem ela, nenhum. O roteiro da energia falhou uma vez assim e agora apaga o fogo antes. É o fogo do jogo base, não um defeito do aparelho.
- **`locate biome` não conhece etiquetas de mods.** Com `#frg:has_kaolin_clay` o comando diz que ela não existe, mas a geração do mundo a usa sem problema. O roteiro procura cada bioma pelo nome.
- **Uma flor do jogo base só para em pé sobre terra.** O lírio-de-sangue nasceu zero vezes até ganhar a mesma regra das pedras soltas, que aceita qualquer chão firme.
- **Clicar em cima de um aparelho com um bloco na mão abre o aparelho.** É como no pack: para pôr o cadinho sobre a forja, ou o alto-forno sobre o cadinho, é preciso agachar.
- **Quem fica na borda da chaminé recolhe a carga.** A coluna derretida empurra os itens para cima, ao alcance de quem está em pé ali. O certo é atirar tudo e descer.
- **O jogo some da lista de processos ao reabrir o mundo.** Os roteiros o fecham e abrem de novo. Antes de compilar, espere a linha "verificacoes passaram" do roteiro, e não só a falta do processo.
- **O que está no chão pode entrar no inventário depois de um `clear`.** Um grafite do minério virou o terceiro de dois, e quatro contas do cadinho saíram do lugar. Limpe o chão antes.
- **Ao remover um bloco, o mod não alcança o registro de itens.** `pre_remove_side_effects` recebe só o nível, e um nome salvo nos dados não vira pilha ali. O que precisa cair fica em um espaço do contêiner, que o jogo solta sozinho, ou é um item conhecido desde o registro.
- **Entre dois comandos de um roteiro passa pelo menos um tick, e às vezes dez.** O roteiro da energia zerava a turbina e só depois tirava o vapor. Nesse intervalo ela começava outra rodada, e 10 pacotes ficavam presos até a trefila ter espaço. Um deles sempre escapava no teste do choque, que dava 4,4 em vez de 3,2, e a faixa larga da conferência escondia isso. Quando o computador engasgou, escaparam todos e o choque tirou 15,2. Tire a fonte antes de zerar o que ela enche, e confira o número exato quando ele é conhecido. O do alto-forno tinha a mesma corrida: ao repor a parede, o que estava solto na chaminé entrava de novo se a conferida de 20 em 20 ticks caísse antes do comando que limpa o chão.
- **`tick step` anda no ritmo normal.** 900 ticks levam 45 segundos. Para esperas longas, `game.sprint`, e `tick step` só para os últimos.
- **Nada chega do servidor em um número fixo de ticks.** Uma mensagem passou do `wait 3`, e a tela de lascamento passou do `wait 5` para fechar. Espere pelo que se quer ver com `game.until`, que devolve o que achou.
- **Uma pilha de toras acesa por fogo encostado pode se perder na hora.** O fogo conta como lado descoberto, e a chance é de uma em sete, como na referência. O roteiro da carvoaria aceita os dois desfechos.
- **`find-block` olha até 128 blocos.** Do alto, ele não alcança um veio perto do fundo do mundo. O roteiro desce antes de contar.
- **API nativa experimental.** Cada nightly pode quebrar o mod.

- **Uma ferramenta dada por comando cava sem o bônus de forja.** Só a que sai de uma cabeça bem forjada cava 1,8 vez mais depressa. O roteiro do aço negro misturou as duas e esperou 84 ticks onde o certo eram 150.
- **Uma verificação pode passar sem provar nada.** A de que nenhum veio falta na montanha ficou verde sem ter visitado nenhum lá. Ela agora exige ter visto ao menos um.
- **Um veio novo muda o lugar dos outros.** O jogo sorteia cada `feature` pela posição dela na lista da etapa, e uma nova empurra as seguintes. O caulim sumiu das quatro regiões que o roteiro visitava, sem nada ter mudado nele. Mundos já gerados não mudam; o mapa novo da mesma semente, sim. Os veios próprios escapam disso no lugar e na forma, que saem do nome, mas não na sorte de cada bloco.
- **Um bioma pode ter minérios só dele.** A caverna de gelo do jogo 26.4.1 usa `ice_cave_ore_*`, e o ferro do jogo base continuou nascendo nela depois de tirado de todos os outros. Quem o achou foi o roteiro, contando blocos no mundo.
- **Os veios grandes de cobre e de ferro do jogo base continuam.** Eles saem do ruído do terreno (`material_rule/overworld/*_ore_vein`), e não de uma `feature` que se possa tirar. O minério deles não serve para nada aqui.
- **O bosque nevado não conta como montanha.** A etiqueta `#minecraft:is_mountain` deixa de fora `minecraft:grove`, que fica na encosta. A nossa o acrescenta.
- **Sinal de veio não nasce debaixo da água.** Na referência o minério pequeno fica alagado; o nosso bloco não aceita água. Três veios de ouro no mar, perto do ponto inicial da semente 7, não têm nenhum.

- **O `native-build` recusa receita nossa em `data/minecraft/`.** Para barrar uma do jogo base que pede o item direto, sem etiqueta, o mod apaga o resultado em `PrepareItemCraftResultEvent`. O livro de receitas deve continuar a mostrá-la, o que não foi conferido.
- **Um aparelho que aceita qualquer item engole o que se quer prender nele.** A manivela entrava na mão do braço mecânico em vez de ficar na ponta do eixo. O clique nas pontas agora passa para o item.
- **Uma forja posta por comando continua a esquentar** até a temperatura do combustível. Um teste de "morna demais" virou quente no meio da espera. Dê às duas temperaturas o mesmo valor.
- **`clear @s #c:rods` leva os gravetos.** A etiqueta das hastes os inclui.
- **`horizon-ctl select` só alcança a barra.** O que está na mochila precisa antes ir para ela, com `open-inventory` e `click-slot`. Ver `hold` em `first-hull.mjs`. Com a barra cheia também não há mão vazia, e o que se dá por comando vai para a mochila: esvazie-a antes.
- **Folhas na altura da cabeça deitam o jogador**, e com o olho baixo ele deixa de ver o que via. O roteiro do látex passou várias vezes até sortear um pinheiro de folhas baixas.
- **`interact` recusa a face que o jogador não vê.** Para clicar no topo de um bloco alto, o roteiro sobe em um degrau.
- **Sem janela, os cliques nos espaços também não respondem**, e com eles a bancada: `click-slot` devolve "no renderer yet". Roteiro que monta algo precisa de `draws`.
- **A caldeira dá todo o vapor ao primeiro vizinho com lugar.** Com duas máquinas encostadas, a segunda só recebe quando a primeira enche. Um roteiro esperou que ela repartisse.

## Comportamento que parece defeito, mas segue a referência

- Os veios se alinham no mapa: vários do mesmo tipo dividem quase a mesma coordenada x. A semente de cada pedaço muda pouco de um para o seguinte, e o sorteio não a embaralha antes do primeiro número.
- O forno de cova só avisa do progresso ao clicar nele. A cerâmica fica pronta no tick 7107, mas ele queima até o 8000. Abrir uma parede antes disso apaga o fogo e gasta a palha e as toras.
- Uma tora quebrada sem machado some. Quebrar uma pilha de toras acesa também não devolve nada.
- A carvoaria leva 18 000 ticks (15 min). Se um dos seis lados for de madeira, folha ou outro bloco que queima, ela pode se perder antes. Um lado aberto também: nasce fogo nele, e o fogo não serve de tampa.
- A primeira batida na tela de lascamento gasta a pedra, mesmo que o jogador desista.
- O vaso sai do forno em brasa e só aceita minério depois de esfriar por completo, o que leva até 3360 ticks (2 min 48 s). Enquanto isso, avisa que está quente demais.
- O cobre endurece no molde assim que é vertido: a cerâmica fria puxa a mistura para cerca de 660 °C. O lingote pode sair logo que o molde enche.
- O molde quebra em 10% das vezes ao desenformar.
- Nove minérios pequenos nunca dão bronze de bismuto. São precisos dez, e sobram 16 mB no vaso.
- Durante a fusão o vaso mostra bismuto, depois metal desconhecido, e só vira bronze quando o cobre derrete. Verter antes disso dá outro lingote.
- A picareta de bronze colhe os mesmos blocos que a de cobre. Ela só é mais rápida e dura mais. A de ferro forjado também.
- A forja de lupas leva 15 000 ticks (12 min 30 s). Uma parede tirada apaga o fogo e solta o que não cabe mais; o tempo recomeça do zero.
- Ela só começa a encher quando há minério e carvão juntos. O que não cabe fica na chaminé. Cada lupa gasta 144 mB de ferro e um carvão, e o que sobra na carga se perde.
- A coluna acesa fere quem pisa nela. A lupa sai a 1534 °C.
- A bigorna de bronze bate a lupa e solda ferro forjado, mas não forja mais nada dele.
- A forja de carvão só derrete ferro com o fole: o carvão para em 1350 °C.
- Um vaso cheio de argila de caulim pesa muito: 32 argilas levam uns 12 mil ticks até os 500 °C, e 64, o dobro. Cinco carvões não bastam. Quatro de cada cinco argilas somem ao assar.
- O cadinho toma a temperatura da forja na hora e, sem fogo, perde um grau por tick.
- Um cadinho custa em média 100 argilas de caulim.
- Sem fole, o alto-forno para em 1415 °C e nada derrete. Com ele, chega a 2015 °C.
- A bigorna de ferro forjado faz aço e solda aço, mas não forja peças dele. O mesmo vale para a de aço com o aço negro e para a de aço negro com o vermelho.
- Quatro tijolos na bancada não dão nada. O pack pede cinco tijolos e quatro argamassas, e devolve quatro blocos.
- Uma liga com 90% de cobre e 10% de estanho não é bronze. O pack pede de 20 a 30% de estanho.
- O acendedor não faz fogueira sem materiais no chão, e o fogo pode não pegar: 50% só com gravetos e tora, 10 pontos a mais por acendalha, até 100%. Na chuva, a base cai para 15%.
- A bigorna de pedra não forja cobre, só solda. Para a primeira chapa é preciso a de cobre, que custa 14 lingotes.
- O alvo é exato: passar um ponto não serve, e sair da barra destrói a peça. O primeiro golpe para trás é perdoado.
- A peça esfria na bigorna. Do ponto de fusão ao limite de forja, um lingote leva cerca de um minuto.
- Uma peça esquecida na forja derrete aos 1080 °C. Sem vaso na forja, o cobre se perde.
- A forja não acende debaixo de um teto ou de copa de árvore: ela precisa ver o céu a até dois blocos.
- A forja apaga ao perder uma parede ou ao ser tampada. Se a pilha ainda não tem carvão extra, a chama inicial dura só 10 segundos.
- Com um fio de cobre entre a turbina e a trefila, uma caldeira no topo não sustenta o trabalho sem parar: chegam 6,6 dos 7 EU por tick. Encostadas, sustenta. É a perda do cobre nu no pack.
- A caldeira leva 10 minutos para chegar ao topo e um minuto para dar o primeiro vapor.
- Água em caldeira quente e seca explode. Dois geradores no mesmo fio de cobre o queimam em cerca de 3 segundos e meio. Fio nu com corrente dá choque.
- Sem energia, a trefila perde o progresso e espera de 3 a 15 segundos antes de tentar de novo.
- A trefila não começa com o circuito em zero, mesmo com o lingote certo.
- O triturador não dá nada em metade dos minérios pobres. É o sorteio do pack na baixa tensão.
- O pó de alumínio não funde com fio de cobre nas portas do alto-forno elétrico: chegam 112 dos 120 EU por tick. Com o fio duplo de cuproníquel, funde.
- A lavadora e as centrífugas param se uma das três saídas não puder receber o que sai por sorte, mesmo quando a sorte não viria.
- Uma máquina quebrada e posta de novo volta sem lado de saída: a escolha fica no bloco.
- Um item que a máquina elétrica não usa fica parado no funil. No GregTech ele entraria e travaria a máquina. As duas máquinas a vapor ainda aceitam qualquer item pelo funil.
- O fio duplo de cobre leva mais corrente que o simples, mas perde os mesmos 4 V por bloco. É o número do GregTech.
- O jogo dá um balde a todo líquido, então existe um balde de vapor no modo criativo. Nenhuma máquina o enche.
- O guia da tela de conquistas marca o passo quando o item entra no inventário, venha de onde vier. Um item recebido por comando também conta.
- Com o JEI para o Horizon instalado, R e U sobre um item abrem o JEI, que não conhece as receitas das máquinas do mod. O livro do mod continua no botão em cima do inventário e na tecla R fora dele. Não testado com o JEI.
- No inventário do modo criativo e na bigorna do jogo base, R e U não abrem o livro, porque ali elas são letras. Com a busca do livro verde do jogo aberta e o ponteiro sobre um item, R abre o nosso em vez de escrever: a API não diz que campo está em uso.
- Um mundo salvo com o id antigo, `tfg`, não abre direto: o jogo pergunta se pode seguir sem aquele mod, e seguir apaga de vez os blocos dele. Só mundos de teste têm esse id.

- Um transformador posto de novo volta a partir 128 V em 32. O sentido fica no bloco, e não no item.
- Uma máquina de baixa tensão em um cabo de 128 V explode e leva o que está em volta, a turbina também. É a regra do pack.
- A turbina de média tensão quase nunca trabalha cheia: pede o vapor de dezessete caldeiras, e só cabem cinco encostadas nela.

## Questões abertas

- Qual capacidade térmica do lingote de cobre e dos minérios brutos vale no TFG?
- Quanto custa um tick com milhares de aparelhos, sem chamadas em lote?
- Estruturas móveis do Create dependem de extensão do Horizon.
