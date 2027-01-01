# Histórico

## 25/12/2026 · Preparação

- Repositório local iniciado com branch principal `main`.
- Instruções de sessão, prompt mestre, guia de abertura e registros de projeto preparados.
- Desenvolvimento e validação no Horizon reservados à sessão de implementação.

## 26/12/2026 · Fase 0 e primeira prova de conceito

- Auditoria do Horizon, inventário dos 286 projetos, licenças e referência da cadeia do cobre.
- Ambiente isolado em `.runtime/` com scripts reproduzíveis.
- Crate `tfg-sim` e mod nativo `tfg` com a fogueira.
- Teste automatizado no jogo, sem janela: 13 de 13 verificações.
- Falhas corrigidas no caminho: parte registrada duas vezes, isqueiro que não gastava durabilidade e teste que lia as mensagens na ordem errada.

## 26/12/2026 · Do minério ao lingote de cobre

- Calor em itens, vaso pequeno, molde de lingote, forja de carvão vegetal e fole, na simulação e no jogo.
- Queima comum extraída da fogueira, sem mudar o comportamento nem o formato salvo dela.
- Teste automatizado do cobre no jogo: 21 de 21 verificações. A fogueira repetiu 13 de 13 na mesma build.
- Falhas achadas pelo teste no jogo e corrigidas: vaso que não saía da forja com o molde na outra mão, clique que acionava as duas mãos e lingote desenformado sem o jogador pedir.

## 26/12/2026 · Lascamento e forno de cova

- Primeira tela do mod: grade 5×5 que transforma argila em vaso e molde crus.
- Forno de cova com palha, toras, paredes e fogo, queimando pelo relógio do mundo. Palha a partir do capim.
- Dois roteiros novos no jogo: lascamento e palha, 11 de 11; forno, 16 de 16. Cobre e fogueira repetidos na mesma build.
- O teste no jogo ganhou o modo que desenha sem janela, para clicar em telas e gravar imagens.
- Leitura e escrita no mundo saíram de `hearth.rs` para `world.rs`, sem mudar comportamento.

## 26/12/2026 · Cobre no mundo e aparelhos montados jogando

- Cobre nativo pequeno solto na superfície do mundo gerado.
- Acendedor de dois gravetos, fogueira montada com itens no chão, pilha de carvão que vira forja entre pedras, receita do fole.
- Fogueira, forno e pilha caem sem chão firme. A forja apaga sem parede ou tampada.
- Modelos próprios da pilha, da forja e do cobre solto, com texturas do jogo base, conferidos em imagem.
- Falhas achadas pelo teste no jogo e corrigidas: acendedor que não se gastava, textura inexistente na forja acesa e cobre sobre o gelo do mar. Uma quarta veio da revisão: a forja herdava da pedra a exigência de picareta, e por isso não daria o carvão a quem a quebrasse com a mão.
- Dois roteiros novos: montagem e geração do mundo.

## 26/12/2026 · Do graveto à picareta de cobre

- Moldes de cabeça e ferramentas de cobre: picareta, machado, pá e enxada, com durabilidade, velocidade e dano da referência.
- Texturas próprias das peças de argila e das cabeças, geradas dos padrões de lascamento por `tools/make-textures.mjs`.
- As receitas do jogo base que faziam ferramentas direto do lingote de cobre deixaram de valer.
- Teste do começo ao fim no terreno gerado, sem receber itens, com o mundo reaberto no final. Outro roteiro cobre as quatro ferramentas.
- Falha achada pelo teste do começo ao fim e corrigida: o vaso em brasa aceitava minério.
- O teste no jogo copia a build de forma segura quando dois roteiros começam juntos.

## 26/12/2026 · Pedra lascada e carvoaria

- Pedras e gravetos soltos no mundo gerado, com a densidade da referência.
- A tela de lascamento aceita pedra: cabeças de machado, faca, pá, enxada e martelo, e as cinco ferramentas montadas com um graveto.
- Pilha de toras que nasce com o jogador agachado, passa fogo às vizinhas, se perde sem tampa e vira carvão em 18 000 ticks.
- Toras só saem com machado. Ferramentas de madeira, de pedra do jogo base e fornalha perderam a receita.
- Teste do começo ao fim refeito sem essas peças. Dois roteiros novos: pedra e carvoaria. O da geração do mundo procura também pedras e gravetos.
- Falha achada pelo teste da carvoaria e corrigida: uma coluna de pilhas perdia o carvão da pilha do topo.
- Falha achada pela revisão e corrigida: a pilha podia nascer dentro do jogador.
- A tag `tfg:pit_kiln_flammable` virou `tfg:flammable`, usada pelo forno e pela carvoaria.

## 26/12/2026 · Bigorna

- Bigorna de pedra, aberta com o martelo em rocha ígnea, e bigorna de cobre. Tela com oito golpes, regras, alvo e solda.
- Lingote duplo, chapa, fundente e quatro cabeças de cobre forjadas, com bônus que passa para a ferramenta.
- Lingotes, chapas e cabeças guardam calor, esquentam na forja e derretem no vaso. O molde entrega a peça quente.
- Dois roteiros novos no jogo: bigorna, 26 de 26; peças quentes, 8 de 8. Os outros dez repetidos na mesma build.
- Achado pelas imagens e corrigido: avisos no chat, que a tela cobria; últimos golpes escuros demais; cor trocada na dica; e picareta pronta que dizia aceitar forja.
- O teste do começo ao fim perdeu uma pilha de toras por sorte e agora para o relógio do mundo enquanto tampa a primeira.

## 26 e 27/12/2026 · Primeira linha elétrica

- Referência da primeira energia do pack, com arquivo e linha: caldeira de alta pressão, turbina, cabos, trefila e o que falta de material até ela.
- Caldeira, turbina, fio de cobre nu e trefila na simulação e no jogo, com os números do pack: 32 V, 1 A, 4 EU perdidos por bloco de fio, 7 EU por tick e 63 ticks por lingote.
- Fio com corrente demais vira fogo, fio nu dá choque e caldeira seca explode ao receber água.
- Haste, mola pequena, ponta de chave de fenda e cabeça de alicate na bigorna. Chave de fenda e alicate voltam gastos da bancada, e a chapa vira fio.
- Custo medido: a rede de mil linhas gasta menos de 1% do tick fora do jogo; cem linhas completas gastam 8% dentro dele.
- Dois roteiros novos no jogo: energia, 32 de 32; fio, 13 de 13. Os outros doze repetidos na mesma build.
- Falhas achadas pelo teste no jogo e corrigidas: fluido usado sem ser declarado, fio fantasma no cliente ao clicar em uma máquina e máquinas que piscavam entre um ciclo e outro.
- O clique com um bloco na mão agora também abre a bigorna sem pôr o bloco.

## 27/12/2026 · Bronze de bismuto

- Referência dos três bronzes, com arquivo e linha: proporções, temperaturas, bigorna, ferramentas e onde cada minério nasce.
- Bismutinita e esfalerita pequenas soltas no mundo gerado.
- Liga no vaso: cada minério derrete no ponto do próprio metal, e o nome da mistura sai das proporções. Latão e metal desconhecido também existem, com lingote.
- Moldes que guardam qual metal têm e recusam outro. Agachar com a outra mão livre tira a última pilha de minério do vaso.
- Bigorna de bronze, lingote duplo, chapa, quatro cabeças e quatro ferramentas. Forja, solda e dicas usam as temperaturas de cada metal.
- A mensagem do vaso diz o metal e quanto há de cada minério. O aviso de frio da bigorna diz quantos graus faltam.
- Dois roteiros novos no jogo: liga, 11 de 11; bronze, 15 de 15. O da geração do mundo procura também os minérios novos.
- Achado pela imagem e corrigido: o aviso de frio pedia 0 °C, porque o menu declarava um número a menos do que a tela usa. Um teste agora compara os dois.
- Os 14 roteiros anteriores passaram na mesma build. Dois precisaram de ajuste: o do começo ao fim, porque os minérios novos mudaram onde nasce o cobre, e o do fio, que lia do cliente um dado atrasado.
- `sim/copper.rs` virou `sim/casting.rs`, e os metais foram para `sim/metal.rs`.

## 27/12/2026 · Ferro forjado

- Referência da forja de lupas, com arquivo e linha: estrutura, minérios, carvão, tempo, lupa, bigorna e ferramentas.
- Hematita, limonita e magnetita pequenas soltas no mundo gerado.
- Forja de lupas na simulação e no jogo: portão, chaminé de um a três andares, coluna derretida que fere, 15 000 ticks de queima e lupas tiradas com picareta, uma por vez.
- A bigorna de bronze bate a lupa até virar lingote. Bigorna, lingote duplo, chapa, quatro cabeças e quatro ferramentas de ferro forjado.
- Chapa dupla de bronze, que faz o portão. Lingote de ferro fundido no molde.
- As ferramentas de ferro do jogo base ficaram sem receita, como no pack.
- A tela da bigorna não tem mais limite de receitas.
- Dois roteiros novos no jogo: forja de lupas, 31 de 31; ferro, 18 de 18. Os 16 anteriores passaram na mesma build. O da geração do mundo procura os três minérios novos, e o das ferramentas confere que ferro não dá mais picareta. O do começo ao fim e o da energia precisaram de ajuste; os motivos estão nas [pendências](KNOWN_ISSUES.md).
- Achado pelo teste no jogo e corrigido: a lupa que caía no portão quicava para o miolo, e a forja a engolia como ferro; agora ela cai com um empurrão para fora.
- Achado pela imagem e corrigido: o aviso de frio da bigorna continuava na tela depois de trocar a peça.
- Uma tag que não existe nesta versão do jogo derrubava o mod ao abrir. Ver [pendências](KNOWN_ISSUES.md).

## 27/12/2026 · Aço, parte A: do caulim ao cadinho

- Referência do aço, com arquivo e linha: alto-forno, cadinho, mó, argila refratária, coque e receitas de bigorna.
- Depósitos de caulim em quatro biomas, com o lírio-de-sangue que os denuncia, e veios de grafite no fundo do mundo.
- Mó com pedra de mão que se gasta. Uma volta leva 90 ticks e tritura um grafite.
- O vaso passou a assar, além de derreter: caulim vira pó a 500 °C, em 20% das vezes.
- Argila refratária, lascada na mesma tela 5×5, e o cadinho cru que o forno de cova queima.
- Cadinho com tela própria: nove espaços, 4608 mB, calor da forja debaixo, liga e molde. Quebrado, leva o metal.
- Um roteiro novo no jogo, o do cadinho: 29 de 29. O da geração do mundo procura também caulim, lírio e grafite: 14 de 14.
- Achado pelo teste no jogo e corrigido: o lírio-de-sangue nunca nascia, porque só parava em pé sobre terra.

## 27/12/2026 · Aço, parte C: do alto-forno às ferramentas

- Alto-forno na simulação e no jogo: chaminé de um a cinco andares de tijolo isolado, carga de ferro com fundente e coque, coluna derretida, fole por uma ventaneira que se gasta, e ferro-gusa que pinga no cadinho de baixo.
- Quatro ventaneiras, chapas duplas de cobre, ferro forjado e aço, e o isolamento do pack.
- Ferro-gusa, aço de alto carbono e aço: três batidas de um para o outro na bigorna de ferro forjado.
- Bigorna, lingote duplo, chapa, quatro cabeças e quatro ferramentas de aço, com 2560 usos. A picareta colhe obsidiana.
- A forja de lupas e o alto-forno dividem o código da chaminé.
- Dois roteiros novos no jogo: alto-forno, 26 de 26; aço, 18 de 18.
- Coque e tijolo refratário existem, mas ainda sem receita. É a parte B.

## 27/12/2026 · Aço, parte B: do barril ao coque

- Serra, ripas e barril: água de cal na hora, argamassa em 8000 ticks fechado, balde nos dois sentidos, chuva, e barril fechado que se carrega cheio.
- Forma de madeira, tijolo refratário lascado, argila de coque prensada e os dois tijolos queimados no forno de cova.
- Blocos de tijolo refratário e de coque, com argamassa. A receita do isolamento já os usa.
- Chave de boca de cobre e parafuso de cobre.
- Forno de coque: cubo de 3×3×3 conferido pelo controlador, um coque a cada 900 ticks sem combustível, e creosoto que sai no balde.
- Ferramentas que se gastam na bancada: serra, faca e chave de boca.
- Corrigido antes de sair: um barril aberto com mais de uma pilha dentro perdia o que passava de 64 ao ser quebrado.
- Dois roteiros novos no jogo: barril, 18 de 18; forno de coque, 18 de 18.
- Os roteiros da energia, do fio e do alto-forno não dependem mais da sorte de dois comandos caírem no mesmo tick. O choque de três pacotes é conferido no valor exato, 3,2 de vida.
- Os 23 roteiros passaram na mesma build, inclusive o do graveto à picareta de cobre sem receber itens.

## 28/12/2026 · Do níquel ao aço negro

- Quatro minérios novos na rocha: garnierita, ouro nativo, prata nativa e cassiterita. Cada bloco dá um minério bruto, pobre, normal ou rico, e cada veio deixa o minério pequeno na superfície.
- Veios com a conta da referência. Com a mesma semente, nascem nas mesmas coordenadas do TerraFirmaGreg. Estanho e prata, só na montanha.
- Nove metais: níquel, ouro, prata, estanho, bronze, bronze negro, aço fraco, aço negro de alto carbono e aço negro. O níquel e o aço fraco só derretem com o fole.
- A solda da bigorna aceita dois metais diferentes, em qualquer ordem: aço fraco com ferro-gusa.
- Bigorna, chapa, chapa dupla, ventaneira, quatro cabeças e quatro ferramentas de bronze, de bronze negro e de aço negro.
- Um metal de ferramenta passou a ser uma linha só nas tabelas do mod.
- A picareta de cobre já tira garnierita, como no pack. A referência dizia que era preciso a de bronze, e foi corrigida.
- Dois roteiros novos no jogo: veios, 19 de 19; aço negro, 26 de 26. Os 25 roteiros passaram na mesma build.
- Achado pelo teste no jogo e corrigido: o bosque nevado ficava sem os veios de montanha.
- O caulim mudou de lugar no mapa novo com a chegada dos veios. Ver [pendências](KNOWN_ISSUES.md).

## 28/12/2026 · Aço vermelho e primeira carcaça

- Cinco metais: ouro rosa, aço vermelho fraco, aço vermelho de alto carbono, aço vermelho e liga de estanho.
- Bigorna, chapa, chapa dupla, ventaneira, quatro cabeças e quatro ferramentas de aço vermelho, com 7800 usos.
- Hastes de aço, lingote duplo e chapa de estanho e de liga de estanho, e cano pequeno.
- Tijolo comum cru, pela forma ou lascado, queimado no forno de cova. O bloco de tijolos passou a pedir argamassa, como no pack.
- A caldeira ganhou a receita do pack. É a primeira das três máquinas que se pode montar.
- Fio de estanho, que perde 2 EU por bloco, e cabo de estanho, que perde 1 e não dá choque.
- Casco com tijolos, caixa e carcaça de baixa tensão. A carcaça tem a receita, mas a borracha dos cabos ainda não tem origem no jogo.
- Corrigido: o bronze usava as proporções do TerraFirmaCraft. Valem as do pack, com 70 a 80% de cobre.
- Dois roteiros novos no jogo: aço vermelho, 23 de 23; carcaça, 20 de 20. Os 27 roteiros passaram na mesma build.

## 28/12/2026 · Publicação

- Licenças LGPL-3.0 e EUPL-1.2, `NOTICE.md` com créditos e aviso de projeto não oficial, e marca de origem em 51 arquivos `.rs`.
- E-mail pessoal trocado pelo endereço privado do GitHub em todos os commits.
- Código enviado ao repositório público TerraFirmaGreg-Rust-Edition. Nenhuma build é distribuída.
- Nenhuma regra do jogo mudou. Conferido na build `native-0342a42-1bd0defd6574`: 160 testes da simulação, 213 do mod e dois roteiros no jogo, carcaça (20 de 20) e ligas (11 de 11). Os outros 25 roteiros não foram repetidos, porque só entraram comentários e dados de identificação do mod.
- Autoria corrigida no `NOTICE.md`, no README e nos 51 arquivos marcados: o código foi escrito por uma IA, o Claude, sob a direção de Davi. A primeira versão publicada dizia "por Davi, com ajuda do Claude". Só comentários mudaram; 160 testes da simulação e 213 do mod passaram.

## 28/12/2026 · Borracha e a primeira carcaça feita no jogo

- Torneira de seiva na árvore de verdade, panela sobre a fogueira, cristal de enxofre nas cavernas fundas, látex vulcanizado e breu.
- Manivela, eixo e roda dentada, com o esforço que cada peça pede. Só giram enquanto alguém gira a manivela.
- Bacia sobre a forja acesa e a prensa que tira dela a borracha crua.
- Fornalha de ligas e compressor a vapor de alta pressão, ligados à caldeira.
- Suporte, braço mecânico e montagem em sequência: o mecanismo de precisão. Carcaças feitas ao bater uma chapa em uma tora descascada.
- Seis metais, da prata de lei ao aço azul, e as peças pequenas da bigorna: hastes, parafusos, molas, engrenagens, lima e talhadeira.
- Vidro, moldes, válvula eletrônica, aglomerado de madeira, lingote e placa de borracha.
- O pistão do jogo base passou a pedir a receita do pack.
- A bigorna mostra até dezesseis receitas por peça.
- Créditos novos no `NOTICE.md`: ArborFirmaCraft, Create e Create: Vintage Improvements.
- Seis roteiros novos no jogo: látex, prensa, máquinas a vapor, aço azul, bancada e a primeira carcaça, que vai do látex vulcanizado à carcaça de uma vez. Testes: 185 na simulação e 246 no mod.
- Falhas do mod achadas pelo teste no jogo e corrigidas: a manivela lia a si mesma como parada e nada girava; o pistão pedia uma etiqueta que o próprio mod esvazia; o braço engolia a manivela em vez de deixá-la se prender ao eixo.

## 28/12/2026 · Motor, resina e válvula a vácuo

- Hastes de ferro e de ferro magnético, motor de baixa tensão e cano enorme de aço.
- A fogueira deixa cinza, e a cinza vira resina pegajosa e placa de resina.
- A prensa puxa o ar, e com o braço mecânico faz a válvula a vácuo.
- Testes: 189 na simulação e 250 no mod. No jogo, na build `native-0342a42-90c6b89891cd`: fogueira 17, látex 22, prensa 30, bancada 4, com 55 receitas, aço azul 16 e primeira carcaça 12.

## 28/12/2026 · Nome novo: Ferrugem

- O mod deixa de se chamar TerraFirmaGreg Rust Edition, a pedido da equipe do TerraFirmaGreg.
- O id do mod passou de `tfg` para `frg`, em pastas, blocos, itens, receitas, textos e dados salvos. Nenhuma regra do jogo mudou. Mundos de teste antigos ficam com as builds antigas.
- Rodada completa dos roteiros com o id novo, em mundos novos: rodada completa em 28/12/2026: todos os 44 roteiros passam, com 771 verificações, na build `native-0342a42-b39c04abd9b8`.
- Os roteiros guardam só a cópia da build atual. As antigas, 52 cópias de 400 MB, encheram o disco no meio da rodada.

## 28/12/2026 · Mesa de artesão e placa impressa

- Mesa de artesão: dois materiais e duas ferramentas abrem uma grade de 6 por 6, e o desenho fica guardado no bloco. O material só é gasto ao pegar a peça.
- Placa de resina impressa, com fio de cobre, chave de fenda e alicate. É a base do circuito.
- Os moldes de chapa e de bola passam a sair da mesa, com martelo e maço de madeira, como no pack. A receita provisória da bancada saiu.
- Tábua tratada, bloco de madeira tratada e parafusos dos três bronzes.
- Testes: 194 na simulação e 259 no mod. No jogo, na build `native-0342a42-cb2c530621d8`: mesa de artesão 15, carvoaria 18, primeira carcaça 13, geração do mundo 15, bancada 4, ligas 11, aço azul 16, forno de cova 17 e o caminho inteiro do cobre 25.

## 28/12/2026 · Circuito, turbina e trefila pela bancada

- Lixívia na panela, polpa, papel molhado na bigorna, esteira que seca ao sol e raspagem com faca sobre a tora. Do papel sai o resistor.
- A prensa, puxando o ar sobre a bacia quente, derrete resina pegajosa em cola. A bomba mecânica a leva ao bocal, que derrama 50 mB na peça do suporte.
- Circuito eletrônico básico, montado em sequência.
- Cobaltita e mica no mundo, cobalto, silicato de alumínio e latão-cobalto no cadinho, e o rotor da turbina.
- Turbina e trefila saem da bancada, com a receita do pack.
- Vidro sem fornalha: cal, barrilha, mistura, molde de bloco, e a serra que corta a vidraça. A vidraça e o papel do jogo base são recusados.
- Teste novo que parte do que o mundo dá e segue todas as receitas: só o balde de vapor não tem caminho.
- Guia na tela de conquistas, com 40 passos do graveto à trefila, em português e inglês.
- Falhas achadas no jogo e corrigidas: a bigorna recusava a polpa de papel, porque só aceitava metal; e o bocal pedia uma vidraça que ninguém conseguia fazer.
- Testes: 205 na simulação e 274 no mod. No jogo, na build `native-0342a42-87b512557fed`: turbina 15, vidro 10, guia 4, papel 19, geração do mundo 15, ligas 11, fogueira 17 e forno de cova 17. Na `native-0342a42-19913e9a65e0`: circuito 18, cobre 21 e peças quentes 8.

## 28/12/2026 · Dobradeira e montadora

- Pistão elétrico, módulo de esteira e braço robótico na bancada, e a engrenagem pequena de aço na bigorna.
- Dobradeira: um lingote vira uma chapa, em 13 metais. Na bigorna são dois lingotes.
- Montadora, com nove espaços: motor, pistão, braço, as duas caixas de máquina e as duas válvulas. O circuito programado escolhe a receita.
- A trefila também puxa fio de estanho e de liga vermelha.
- Trefila, dobradeira e montadora são o mesmo código, com uma tabela cada.
- Mais dois passos no guia.
- A dica do circuito lista o que cada receita dá e o que ela pede.
- `jogar.cmd` abre o Horizon Launcher na instância do mod.
- Testes: 210 na simulação e 279 no mod. No jogo, na build `native-0342a42-59cc8f522bf8`: fábrica 11, energia 33, turbina 15, geração do mundo 15, ligas 11 e carvoaria 18.

## 28/12/2026 · Veios de cobre, bismuto, zinco e ferro

- Conta de quanto se tira do mundo até cada marco, feita por teste sobre as tabelas do jogo. Ver [PACE.md](reference/PACE.md).
- Seis veios de superfície novos: cobre nativo, bismutinita, esfalerita, hematita, limonita e magnetita. Cada bloco dá um minério pobre, normal ou rico, que vai ao vaso, ao cadinho, à forja de lupas e ao alto-forno.
- As pedrinhas desses seis agora são o sinal do veio, e não mais uma mancha à toa.
- Cobre, ferro e ouro do jogo base não nascem mais no mundo comum.
- Testes: veios 43 de 43, com imagem do veio e do sinal. Geração do mundo 11 de 11: nenhum ferro nem ouro do jogo base em seis regiões. Do graveto à picareta de cobre, 25 de 25, com o cobre colhido em cima dos veios.

## 28/12/2026 · A borracha sem manivela

- Extrator, reator químico e solidificador, com a receita do pack. Encostados um no outro, levam a tora da selva até a borracha crua sem ninguém por perto.
- Borracha derretida, com balde. A montadora a usa para cobrir o cabo e fazer a esteira, e gasta metade do que a bancada gasta no cabo.
- Bomba elétrica, rotor, parafuso e anel de estanho, anel de borracha e cano de bronze.
- As máquinas elétricas passam a ter tanques, com o nome e a quantidade na dica.
- Mais dois passos no guia.
- A dica do circuito da montadora passava do fim da tela, com sete receitas. Ela agora escreve cada receita em uma ou duas linhas.
- Testes: extrator, reator, solidificador, esteira, cabo e bomba, 13 de 13, com imagem.

## 28/12/2026 · Minério triturado e lavado

- A mó tritura os doze minérios, e a água lava: atirados nela, ou postos no barril aberto. Um minério normal passa de 36 para 100 mB, um rico, de 48 para 200. Números em [ORE.md](reference/ORE.md).
- O pobre e a pedrinha dão punhados de pó, e quatro punhados, um pó.
- As cinco formas entram no vaso, no cadinho, na forja de lupas e no alto-forno.
- O vaso chamava o minério bruto pelo código em vez do nome. Corrigido.
- Mais um passo no guia, logo depois da picareta de cobre.
- Testes: 216 na simulação e 288 no mod. No jogo, na build `native-0342a42-70f32d887316`, 9 de 9: as quatro formas juntas dão os 396 mB previstos.

## 28/12/2026 · Livro de receitas

- Uma tela do mod mostra, para cada item, líquido e metal, como se faz e para que serve. A tecla R a abre no mundo, e R e U, sobre um item em qualquer inventário. Há também um botão em cima do inventário.
- Ela sai das mesmas tabelas que as máquinas usam, com calor, tempo, energia, circuito, nível da bigorna, faixa de cada metal na liga e altura de cada veio.
- Clicar em um ingrediente leva à receita dele. A busca ignora acento e maiúscula.
- As 152 receitas de bancada do mod já começam no livro do jogo. Antes, cada uma só aparecia depois de feita.
- Testes: 216 na simulação e 293 no mod. No jogo, na build `native-0342a42-b39c04abd9b8`, 9 de 9 em inglês, e as mesmas telas em português, com imagem.

## 29/12/2026 · A oficina elétrica

- Triturador, torno, compressor, forno elétrico, fornalha de ligas e martelo de forja, com a receita do pack. Números em [FACTORY.md](reference/FACTORY.md#7-a-oficina).
- O item pronto sai sozinho pelo lado que se escolhe com a chave de boca, e entra na máquina ou no baú encostado. Um bocal de cobre mostra o lado.
- Um funil só põe na máquina o que ela usa, e cada item em um espaço.
- Fio duplo e quádruplo de cobre, na bancada e na trefila.
- A fornalha de ligas e o compressor a vapor passam a fazer tudo o que os elétricos fazem: bronze, latão, aços de alto carbono e blocos.
- Mais cinco passos no guia, que agora tem 50, e onze receitas de bancada.
- Com a fornalha de ligas a vapor, a trefila custa 105 blocos de ferro e 196 coques a menos. Tabela refeita em [PACE.md](reference/PACE.md).
- A dica do triturador passava do fim da tela, e a frente da fornalha de ligas parecia um rosto. As duas foram refeitas depois de vistas na imagem.
- Testes: 223 na simulação e 300 no mod. No jogo, 12 de 12 na oficina. Rodada completa: todos os 45 roteiros passam, com 783 verificações, na build `native-0342a42-5a01ae19c8d6`.

## 29/12/2026 · Repositório renomeado

- O repositório público passou a se chamar Ferrugem: <https://github.com/DaviCarmo2/Ferrugem>. O endereço antigo redireciona. Os links do projeto foram trocados no commit `b4b967f`.

## 31/12/2026 · O alto-forno elétrico e o primeiro alumínio

- Estrutura de quatro andares, com 16 serpentinas de cuproníquel e carcaça de invar. A tela diz qual bloco falta, em que andar e em que lado.
- Portas de energia, de entrada, de saída e de manutenção, e o abafador, que precisa de ar livre em cima. Duas portas de energia e quatro turbinas dão os 100 EU por tick.
- Uma safira vira três pepitas de alumínio. Números em [MEDIUM_VOLTAGE.md](reference/MEDIUM_VOLTAGE.md).
- Misturador, a décima terceira máquina, com a massa do tijolo de magnésia e a argamassa sem barril.
- Cuproníquel, invar, folha de aço azul, fio fino, haste longa, bobina, caixote de aço, pé de cabra, molde de lingote e liga de estanho derretida.
- Dois veios fundos, com a altura do mundo: terra de pisão e safira. O da safira é um cano inclinado, e os dois deixam o sinal no chão das cavernas.
- Mais seis passos no guia, que agora tem 56.
- O livro de receitas dizia a altura dos veios de superfície como se fosse a do mundo. Agora diz que ela conta da superfície.
- A receita da serpentina na documentação era a do GregTech, com bronze. O pack pede aço azul e tijolo de magnésia. Corrigida.
- Testes: 229 na simulação e 310 no mod. No jogo, 18 de 18 no alto-forno elétrico e 49 de 49 nos veios. Rodada completa: todos os 46 roteiros passam, com 807 verificações, na build `native-0342a42-6c7d6889164b`.

## 31/12/2026 · Clippy, formatação e a medida dos veios

- `rustfmt` e `clippy` 1.99.1 no Rust do projeto. O clippy apontou dez coisas, nenhuma delas um defeito, e agora não aponta nada. A formatação, em um commit só dela, mexeu em 51 arquivos sem trocar uma letra.
- O roteiro dos veios falhou em 3 de 49 verificações. O defeito era da medida, não do mod: a conta olhava um veio só, e a busca do jogo acha os vizinhos; e a copa das árvores passava por chão. Corrigido, passa inteiro, e a conta fica a poucos por cento do que há no mundo.
- O roteiro do alto-forno elétrico dizia conferir as oito ferramentas da porta de manutenção e olhava seis. Agora olha as oito, e também se o caixote quebrado devolve o que guardava.
- Na rodada completa, três roteiros falharam por defeito deles, e não do mod: o do forno de cova não esperou o relógio acelerado, o da forja de lupas não alcançou um item caído dentro dela, e o do látex sorteou uma árvore baixa, com folhas na frente. Corrigidos e repetidos, passam.
- A tabela de roteiros em `PROJECT_STATE.md` tinha perdido os acentos. Regravada.

## 31/12/2026 · A lavadora, as centrífugas e o diodo

- Lavadora de minério, centrífuga e centrífuga térmica de baixa tensão, com uma entrada e três saídas. Cada minério solta um pouco de outros dois: do cobre saem cobalto e ouro, e da esfalerita, granada amarela e gálio.
- Treze pós impuros, treze pós puros, treze minérios refinados e dezesseis pós que as máquinas separam. O pó impuro e o puro também se limpam na água.
- Realgar, em um veio novo nas colinas, com a forma de disco: é dele que sai o arsênio.
- Arseneto de gálio, vidro derretido, fio fino de cobre e o diodo, que abre o circuito de média tensão. O pó de alumínio agora vira lingote no alto-forno elétrico.
- Todos os veios deixam sinais também nas cavernas, como na referência. Antes, só os dois fundos.
- Máquina elétrica parada com material dentro agora diz por quê: outro circuito, falta líquido ou saída cheia. Antes só avisava da energia.
- Mais cinco passos no guia, que agora tem 61.
- O guia agora diz que o pó de alumínio pede fio duplo de cuproníquel. O teste que dizia que o cabo de estanho bastava contava 2 ampères onde só passa 1.
- Seis telas em português tinham o nome mais largo que a janela. Agora, quando não cabe, a tela tira "de Baixa Tensão", e o item continua com o nome inteiro. Um teste mede todos os títulos.
- O balde de vidro derretido aparecia como um quadrado rosa e preto. Só a imagem mostrou. Agora um teste segue cada item e cada bloco até a textura.
- Testes: 233 na simulação e 316 no mod. No jogo, 11 de 11 no roteiro novo das máquinas de minério e 69 de 69 nos veios. Rodada completa: todos os 47 roteiros passam, com 838 verificações, na build `native-0342a42-d1099de41405`.

## 01/01/2027 · A baquelite, a placa fenólica e o circuito de média tensão

- Destilaria, eletrolisador e prensa de moldar de baixa tensão. Com elas são dezenove máquinas elétricas.
- O reator químico e o misturador recebem dois líquidos, e o reator e o eletrolisador entregam dois. A tela mostra os dois tanques, um em cima do outro.
- Do creosoto saem o fenol e o metano; da água, o oxigênio; da lixívia, a soda cáustica. O reator faz o formaldeído e a resina fenólica, o misturador junta madeira tratada, e o solidificador, com o molde, faz a chapa de baquelite. Encostadas, as sete máquinas passam tudo sozinhas.
- Placa fenólica na prensa de moldar, impressa na mesa de artesão com oito fios de prata, e o circuito de média tensão no braço, com oito aplicações.
- Fio de prata e de ouro na trefila, haste longa e mola de cobre, pó de madeira tratada, aglomerado tratado, e sete líquidos com balde.
- O clique direito em um tanque, na tela, joga fora o que há nele. Antes, cola que sobrava na montadora só saía quebrando a máquina.
- Espaço que nunca recebe nada some da tela. A dica do circuito para em catorze linhas, sem cortar uma receita no meio.
- O livro de receitas mostra a chance em porcentagem, e diz em que biomas nascem os veios de estanho, de prata e de realgar.
- Duas notas do livro não cabiam na linha e saíam cortadas: a do veio de estanho, nova, e a das pedrinhas que avisam de um veio, que já estava assim em português. Um teste agora mede todas, nos dois idiomas.
- A referência dizia que a placa impressa leva fio de cobre. É de prata: o desenho está no KubeJS, e os materiais, só no Core. Corrigida.
- O jogo não abriu na primeira tentativa: sem a parte `world`, um líquido não existe para o código. Nem a compilação nem os testes acusaram.
- Mais seis passos no guia, que agora tem 67.
- Testes: 239 na simulação e 325 no mod. No jogo, 14 de 14 no roteiro novo. Rodada completa: todos os 48 roteiros passam, com 853 verificações, na build `native-0342a42-5dc1f5b12739`. O do cadinho precisou de uma correção no próprio roteiro, que lia a mensagem do vaso cedo demais.

## 01/01/2027 · A média tensão: motor, carcaça, transformador e as duas primeiras máquinas

- Motor, caixa e carcaça de média tensão, com cabo de cobre, haste de alumínio e haste magnética de aço. A haste sai da polarizadora, nova.
- Transformador de baixa tensão: junta quatro pacotes de 32 V em um de 128, ou parte um em quatro. A chave de fenda troca o sentido, e a seta no bloco mostra qual é.
- Eletrolisador de média tensão: o dobro da velocidade, e alumínio da mica, sem safira. O de baixa tensão agora separa a magnésia e o pó de safira.
- Turbina de média tensão, com rotor de magnálio e canos enormes de alumínio. Com menos vapor ela rende menos, sem desperdiçar.
- Tensão demais agora tem consequência: uma máquina de 32 V explode com 128, e o cabo de estanho pega fogo. Até aqui só existia uma tensão, e isso não podia acontecer.
- Os tanques do eletrolisador de baixa tensão passaram de 8.000 para 32.000 mB, como na referência.
- O choque do fio nu segue a tensão: 8 por ampere em 32 V, 12 em 128.
- O livro mostra o prazo e a energia da máquina de média tensão, e uma página para a fonte de 128 V.
- A referência dizia que a turbina de média tensão tinha a mesma forma da de baixa. O pack troca a receita. Corrigida.
- Mais sete passos no guia, que agora tem 74.
- Testes: 251 na simulação e 339 no mod. No jogo, 12 de 12 no roteiro novo. Rodada completa: todos os 49 roteiros passam, com 865 verificações, na build `native-0342a42-433a5ee1b39b`. O do látex precisou de uma correção no próprio roteiro: uma gota da torneira caía na panela antes de o balde cheio voltar a ela.
