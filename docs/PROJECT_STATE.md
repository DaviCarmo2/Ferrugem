# Estado do projeto

**28/12/2026 · A primeira máquina elétrica se faz no jogo. O circuito sai de papel, cola, válvulas e placa impressa, o rotor, de latão-cobalto, e com eles a turbina e a trefila saem da bancada com a receita do pack. Todo item do mod tem caminho a partir do que o mundo dá, e um guia na tela de conquistas mostra a ordem.**

O mod se chama **Ferrugem** desde 28/12/2026. Antes era TerraFirmaGreg Rust Edition, e a equipe do pack pediu para não usar o nome dela.

O projeto é público desde 28/12/2026, em <https://github.com/DaviCarmo2/TerraFirmaGreg-Rust-Edition>, com LGPL-3.0 e EUPL-1.2. É de fã e não oficial: ver [NOTICE.md](../NOTICE.md).

O caminho do graveto à picareta de cobre foi jogado inteiro, sem receber itens. Do bronze em diante, cada parte foi provada com itens dados por comando, e o caminho completo ainda não foi jogado. Da borracha em diante, um roteiro só vai do látex vulcanizado à carcaça: ele recebe metais, peças da bigorna, ferramentas, breu e látex, que outros roteiros provam, e faz todo o resto.

O mod nativo `frg` tem pedras, gravetos e seis minérios pequenos soltos no chão, quatro minérios em veios, lascamento de pedra e de argila, cinco ferramentas de pedra, acendedor, fogueira, forno de cova, carvoaria, forja, fole, vaso, moldes, veios de caulim e de grafite, mó, argila refratária, cadinho, serra, barril, argamassa, três tijolos, chave de boca, forno de coque, forja de lupas, alto-forno, nove bigornas, quatro ferramentas de cada metal (cobre, três bronzes, ferro forjado, aço, aço negro e aço vermelho), chave de fenda, alicate, fio de cobre, fio e cabo de estanho, casco, caixas e carcaça de máquina, caldeira, turbina, trefila, torneira de seiva, panela, enxofre, manivela, eixo, roda dentada, bacia, prensa, suporte, braço mecânico, válvula a vácuo, mesa de artesão, placa impressa, motor de baixa tensão, cano enorme de aço, fornalha de ligas e compressor a vapor. Testes automatizados jogaram cada parte no motor real, e um deles joga o caminho inteiro do cobre no terreno gerado, sem receber nenhum item. Comandos só levam o jogador até o lugar, tiram monstros e chuva e adiantam ou param o relógio.

**As ferramentas de madeira, de pedra, de cobre e de ferro do jogo base e a fornalha não têm mais receita**, e as toras só saem com machado. A vidraça e o papel do jogo base também são recusados. O bloco de tijolos e o pistão do jogo base passaram a pedir o que o pack pede. O látex sai da árvore da selva, porque as do pack ainda não existem. Terreno, árvores e rochas ainda são os do jogo base, e os minérios dele continuam no mundo, ao lado dos nossos. Nenhuma pessoa jogou ainda: tudo foi visto por teste e por imagem.

## Versões de referência

| Item | Versão |
| --- | --- |
| Horizon (jogo e SDK) | nightly `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, jogo 26.4.1 |
| Rust | 1.99.1, `x86_64-pc-windows-gnu`, portátil |
| TerraFirmaGreg Modern | 0.13.21, `151dec3267870115da2d5fd0356741b88f9e2dac` |
| TerraFirmaCraft do pack | fork 3.2.28, embutido no Core 0.9.38 (`a6ae9488`) |

## O que existe, por grau de prova

| Trabalho | Planejado | Compilado | Testado fora do jogo | Confirmado no jogo |
| --- | --- | --- | --- | --- |
| Caminho inteiro, do graveto à picareta de cobre, com o mundo reaberto no fim | sim | sim | não | **sim, sem receber itens** |
| Pedras e gravetos soltos no mundo gerado | sim | sim | não | **sim: pedras em 6 de 6 regiões, gravetos em 5** |
| Lascamento de pedra: mesma tela, cinco cabeças, custo no primeiro golpe | sim | sim | sim | **sim, com imagem** |
| Ferramentas de pedra: machado, faca, pá, enxada e martelo | sim | sim | não | **sim, com imagem**. Dano de ataque, não medido |
| Carvoaria: empilhar, cobrir, acender, queimar em 18 000 ticks, virar carvão | sim | sim | sim | **sim** |
| Toras só com machado; receitas de madeira, pedra e fornalha desligadas | sim | sim | não | **sim** |
| Vaso que sai quente do forno e só aceita minério depois de esfriar | sim | sim | sim | **sim** |
| Lascamento de argila: tela 5×5, vaso e molde crus, custo de 5 argilas | sim | sim | sim | **sim, com imagem da tela** |
| Cobre nativo pequeno na superfície do mundo gerado | sim | sim | não | **sim, em 3 de 6 regiões visitadas** |
| Acendedor: fabricar, juntar itens no chão, gastar durabilidade | sim | sim | sim, a chance | **sim** |
| Pilha de carvão e forja entre pedras, com tampa e parede conferidas | sim | sim | não | **sim, com imagem** |
| Fole fabricado na bancada | sim | sim | não | **sim** |
| Forno de cova: montar, acender, queimar em 8000 ticks, desmoronar | sim | sim | sim | **sim** |
| Palha: capim cortado com faca ou enxada | sim | sim | não | **sim** |
| Fogueira: guardar toras, acender, aquecer, salvar, devolver toras | sim | sim | sim | **sim, com imagem** |
| Forja: 5 carvões, chama inicial, aquecer o vaso, devolver tudo ao quebrar | sim | sim | sim | **sim** |
| Fundir cobre no tick da referência (4722) | sim | sim | sim | **sim, com margem de 2 ticks** |
| Verter 1 mB por tick, desenformar, calor e metal salvos no item | sim | sim | sim | **sim** |
| Bigorna de pedra aberta com o martelo; solda de dois lingotes em um duplo | sim | sim | sim, as regras | **sim, com imagem da tela** |
| Bigorna de cobre; golpes, regras, alvo pela semente do mundo, chapa e cabeça de picareta | sim | sim | sim: toda receita tem solução em todo alvo | **sim, com imagem**. Machado, pá e enxada forjados, só na simulação |
| Peça começada que guarda trabalho, plano e calor ao sair da bigorna e ao reabrir o mundo | sim | sim | sim | **sim** |
| Bônus de forja na ferramenta: velocidade e desgaste | sim | sim | sim, a conta | **sim, no nível perfeito**. Dano, não implementado |
| Peças de cobre que esquentam na forja e derretem no vaso | sim | sim | sim | **sim** |
| Dica do item com temperatura e bônus | sim | sim | sim, o texto | **sim, com imagem, em inglês** |
| Bismutinita e esfalerita na superfície do mundo gerado | sim | sim | não | **sim: bismutinita em 2 de 6 regiões, esfalerita em 3** |
| Liga no vaso: cada minério no seu ponto de fusão, proporções da referência, latão e metal desconhecido | sim | sim | sim | **sim: bronze de bismuto nos ticks previstos**. O lingote de latão, só na simulação |
| Molde que guarda um metal só e recusa outro; vaso que devolve minério | sim | sim | sim | **sim** |
| Vaso e molde salvos antes do bronze, lidos como cobre | sim | sim | sim | **sim**, com itens no formato antigo |
| Bigorna de bronze; solda na de cobre; temperaturas próprias do metal | sim | sim | sim: toda receita tem solução em todo alvo | **sim, com imagem**. Machado, pá e enxada forjados, só na simulação |
| Ferramentas de bronze: 975 usos, velocidade e bônus | sim | sim | não | **sim, com imagem**. Dano de ataque, não medido |
| Hematita, limonita e magnetita na superfície do mundo gerado | sim | sim | não | **sim: hematita em 5 de 6 regiões, limonita em 2, magnetita em 1** |
| Forja de lupas: portão entre isolantes, um a três andares, carga pela chaminé, queima de 15 000 ticks | sim | sim | sim | **sim, com imagem**. Tijolo, concreto e tijolo refratário como parede, não testados |
| Estrutura quebrada, portão quebrado e mundo reaberto com a forja acesa | sim | sim | sim | **sim** |
| Coluna derretida que mostra a carga, brilha e fere | sim | sim | sim, as camadas | **sim, com imagem** |
| Lupa a 1534 °C, uma por quebra; duas forjas na bigorna de bronze até o lingote | sim | sim | sim | **sim, com imagem** |
| Bigorna de ferro forjado; solda na de bronze; chapa e as quatro cabeças forjadas | sim | sim | sim: toda receita tem solução em todo alvo | **sim, com imagem** |
| Ferramentas de ferro forjado: 1920 usos, velocidade e bônus | sim | sim | não | **sim, com imagem**. Dano de ataque, não medido |
| Ferro forjado que derrete em ferro fundido; lingote do molde | sim | sim | sim | **só o lingote do molde**. Derreter com o fole, só na simulação |
| Depósitos de caulim em três camadas, com o lírio-de-sangue em cima; veio de grafite | sim | sim | não | **sim, com imagem**. O caulim em 2 de 4 biomas procurados |
| Mó: pedra de mão que se gasta, volta de 90 ticks, monte que sai com a mão | sim | sim | sim | **sim, com imagem** |
| Caulim que assa no vaso a 500 °C e vira pó em 20% das vezes | sim | sim | sim | **sim** |
| Argila refratária e o cadinho cru, lascado em U; cadinho queimado no forno de cova | sim | sim | sim | **sim, com imagem da tela** |
| Cadinho: nove espaços, 4608 mB, esquenta da forja, liga o que derrete e verte no molde | sim | sim | sim | **sim, com imagem da tela** |
| Cadinho quebrado que leva o metal; metal que endurece e volta a derreter | sim | sim | sim | **sim** |
| Alto-forno: chaminé de tijolo isolado, carga em pares, coluna derretida, fogo só com coque | sim | sim | sim | **sim, com imagem**. Cinco andares, só na simulação; dois, no jogo |
| Ventaneira: sem ela o fole não sopra; gasta um uso por segundo de ar | sim | sim | sim | **sim, com imagem da tela** |
| Ferro que derrete em ferro-gusa e pinga no cadinho, com o calor do forno | sim | sim | sim | **sim** |
| Estrutura quebrada, alto-forno quebrado aceso e mundo reaberto com carga | sim | sim | sim | **sim** |
| Ferro-gusa, aço de alto carbono e aço na bigorna; chapas duplas e ventaneiras | sim | sim | sim: toda receita tem solução em todo alvo | **sim, com imagem**. Ventaneiras de bronze e ferro, só na simulação |
| Bigorna e ferramentas de aço: 2560 usos, velocidade e bônus; obsidiana | sim | sim | sim, as cabeças | **sim, com imagem**. Dano de ataque, não medido |
| Serra, ripas e barril; ferramentas que se gastam na bancada | sim | sim | sim | **sim** |
| Barril: água de cal, argamassa em 8000 ticks, balde, chuva, fechado que se carrega cheio | sim | sim | sim | **sim, com imagem** |
| Forma de madeira, tijolo refratário e tijolo de coque, do cru ao bloco | sim | sim | sim | **sim** |
| Forno de coque: cubo conferido, 900 ticks por coque, creosoto, estrutura aberta | sim | sim | sim | **sim, com imagem** |
| Veios de níquel, ouro, estanho e prata: lugar, forma e quantidade da referência | sim | sim | sim | **sim, com imagem** |
| Minério pequeno na superfície, em cima do veio | sim | sim | não | **sim, com imagem**. Debaixo da água, não |
| Estanho e prata só na montanha | sim | sim | não | **sim** |
| Bloco de minério que dá um bruto pobre, normal ou rico; picareta que cada um pede | sim | sim | não | **sim** |
| Níquel, que só derrete com o fole | sim | sim | sim, no vaso | **sim, no cadinho** |
| Bronze negro e aço fraco no cadinho; os lingotes dos moldes | sim | sim | sim, os limites | **sim, com imagem**. Bronze com estanho, só na simulação, e com as proporções do pack desde 28/12 |
| Solda de aço fraco com ferro-gusa, e as batidas até o aço negro | sim | sim | sim: toda receita tem solução em todo alvo | **sim, com imagem** |
| Bigorna, chapa, ventaneira e ferramentas de aço negro: 3060 usos | sim | sim | sim, as cabeças | **sim, com imagem**. Dano de ataque, não medido |
| Bigornas, cabeças e ferramentas de bronze e de bronze negro | sim | sim | sim, as cabeças | **sim**. Chapas e ventaneiras deles, só na simulação |
| Ouro rosa, liga de estanho e aço vermelho fraco no cadinho | sim | sim | sim, os limites | **sim, com imagem** |
| Solda de aço vermelho fraco com aço negro, e as batidas até o aço vermelho | sim | sim | sim: toda receita tem solução em todo alvo | **sim, com imagem** |
| Bigorna, chapa, ventaneira e ferramentas de aço vermelho: 7800 usos | sim | sim | sim, as cabeças | **sim, com imagem**. Dano de ataque, não medido |
| Hastes de aço, chapas de estanho e de liga de estanho, cano pequeno | sim | sim | sim, na bigorna | **sim** |
| Tijolo comum, da argila ao bloco com argamassa | sim | sim | sim | **sim** |
| Casco com tijolos e caldeira pela receita do pack | sim | sim | não | **sim, com imagem**, com as peças dadas por comando |
| Fio e cabo de estanho: perda de cada um, os três fios na mesma linha, choque só no nu | sim | sim | sim | **sim, com imagem** |
| Caixa e carcaça de baixa tensão pela receita do pack | sim | sim | não | **sim, com imagem** |
| Torneira na árvore: látex e resina, uma dose repartida entre torneiras, e nada em tora posta à mão | sim | sim | sim | **sim, com imagem**. O calor do lugar, não implementado |
| Panela sobre a fogueira: látex vulcanizado, breu, balde, e carregada com o que tem | sim | sim | sim | **sim, com imagem** |
| Cristal de enxofre no chão das cavernas fundas | sim | sim | não | **sim** |
| Manivela, eixo e roda dentada: giram juntos, param sem a mão, recusam peso demais | sim | sim | sim | **sim, com imagem** |
| Bacia sobre a forja e prensa: um balde de látex vira quatro borrachas cruas | sim | sim | sim | **sim, com imagem** |
| Suporte e braço mecânico: nove aplicações até o mecanismo de precisão | sim | sim | sim | **sim, com imagem** |
| Fornalha de ligas e compressor a vapor: vapor da caldeira, saída tampada, vapor que queima | sim | sim | sim | **sim, com imagem da tela** |
| Prata de lei, liga vermelha e aço azul fraco no cadinho; solda e batidas até o aço azul | sim | sim | sim | **sim, com imagem**. Ferramentas e bigorna de aço azul, não implementadas |
| Doze peças pequenas da bigorna, e as chapas de ouro e de liga vermelha | sim | sim | sim: toda receita tem solução em todo alvo | **sim, com imagem** |
| Receitas de bancada da lima à carcaça; pistão do jogo base recusado | sim | sim | não | **sim** |
| Do látex vulcanizado à carcaça, em um roteiro só, sem receber nada do que a fatia ensina | sim | sim | não | **sim, com imagem** |
| Cinza na fogueira, metade das vezes, até oito; sai com a mão vazia ou ao quebrar | sim | sim | sim | **sim: 37 em 80 sorteios** |
| Cinza e resina de conífera viram resina pegajosa na panela | sim | sim | sim | **sim, com imagem**. Com látex, só na simulação |
| Prensa que puxa o ar, sem calor: válvula a vácuo, com o braço e a bacia | sim | sim | sim | **sim, com imagem, em 49 ticks** |
| Mesa de artesão: grade que os itens abrem, desenho guardado no bloco, espelhado, e mesa quebrada com o desenho pronto | sim | sim | sim | **sim, com imagem da tela** |
| Placa de resina impressa, e os moldes de chapa e de bola com martelo e maço | sim | sim | sim | **sim, com imagem** |
| Tábua e madeira tratadas, maço e a mesa pela receita do pack; parafusos de bronze na bigorna | sim | sim | sim, os parafusos | **sim, pela bancada** |
| Caminho inteiro do aço, do aço negro, do vermelho e do azul, sem receber itens | sim | cada parte | cada parte | **não** |
| Fole sobre a parede da forja | sim | sim | sim | **sim**. Junto da fogueira, não testado |
| Chuva no mundo | sim | sim | sim, na simulação | não |
| Moldes de cabeça e ferramentas de cobre: picareta, machado, pá e enxada | sim | sim | sim, os moldes | **sim, com imagem**. Dano de ataque, não medido |
| Texturas próprias das peças cruas, dos moldes e das cabeças | sim | sim | não | **sim, com imagem** |
| Aparência do fole; luz; textos em português | sim | sim | não | não |
| Caldeira de alta pressão: água por balde, carvão, calor, vapor aos vizinhos, explosão se seca | sim | sim | sim | **sim, com imagem da tela**. Toras como combustível e vapor solto no ar, só na simulação |
| Turbina a vapor: 32 V e 1 A pela frente, espera quando a reserva enche | sim | sim | sim | **sim, com imagem da tela** |
| Fio de cobre nu: liga-se sozinho, perde 4 EU por bloco, queima com 2 A, dá choque | sim | sim | sim | **sim, com imagem** |
| Trefila: circuito na tela, um lingote vira dois fios em 63 ticks a 7 EU, recuo sem energia | sim | sim | sim | **sim, com imagem da tela**. O tempo exato, só na simulação |
| Energia, água, calor, progresso e circuito guardados ao reabrir o mundo | sim | sim | sim | **sim: água, calor e circuito**. Energia e progresso, só no teste de gravação |
| Haste, mola, ponta, chave de fenda, cabeça e alicate; chapa e alicate fazem fio | sim | sim | sim: toda receita tem solução em todo alvo | **sim, com imagem** |
| Lixívia, polpa, papel molhado na bigorna, esteira ao sol e raspagem com faca, até o papel | sim | sim | sim | @PAPEL@ |
| Cola na prensa a vácuo com calor, bomba e bocal, e o circuito eletrônico no suporte | sim | sim | sim | **sim, com imagem** |
| Cobaltita e mica: veio, marca na superfície, cobalto e silicato de alumínio no cadinho com fole | sim | sim | sim | **sim, com imagem**; o veio no mundo, @VEIOS@ |
| Latão-cobalto, chapa, parafuso, anel e rotor | sim | sim | sim | **sim, com imagem** |
| Turbina e trefila com a receita do pack, postas à mão e ligadas | sim | sim | sim: toda peça tem caminho | @TURBINA@ |
| Cal, barrilha, mistura de vidro, molde de bloco, vidro e vidraça com a serra | sim | sim | sim | @VIDRO@ |
| Vidraça e papel do jogo base recusados na bancada | sim | sim | não | @VIDRO@ |
| Todo item do mod tem caminho a partir do que o mundo dá | sim | sim | sim: só o balde de vapor fica de fora | não se aplica |
| Guia na tela de conquistas: 40 passos, na ordem em que se alcançam | sim | sim | sim, a ordem | @GUIA@ |
| Sons da linha elétrica; textos dela em português | sim | só os textos | não | não |

Troca do id de `tfg` para `frg`, na build `native-0342a42-201f0364f8b9`, em mundos novos: 189 testes na simulação, 250 no mod e, no jogo, manivela, prensa e braço (30), fogueira (17), primeira carcaça (12) e geração do mundo (15). A rodada com os outros roteiros está em andamento.

Testes da última etapa, com motor, resina e válvula a vácuo, ainda com o id antigo, na build `native-0342a42-90c6b89891cd`: 189 na simulação, 250 no mod (os mesmos 189 mais os dos adaptadores) e, no jogo, fogueira (17), látex (22), manivela, prensa e braço (30), aço azul (16), bancada (4, com 55 receitas), primeira carcaça (12), cobre (21), peças quentes (8), liga no vaso (11), forno de cova (17), cadinho (29) e carvoaria (18).

Na build da borracha, `native-0342a42-fb468eed8c78`, passaram também máquinas a vapor (14), bigorna (27), barril (18), fio (13), ferramentas de cobre (11), ferro (18) e geração do mundo (15). Os outros roteiros não foram repetidos nela.

A rodada completa anterior, com o aço vermelho e a carcaça, foi na build `native-0342a42-29f70556ac82`: 160 na simulação, 213 no mod (os mesmos 160 mais os dos adaptadores) e, no jogo, os 27 roteiros:

| Roteiro | Verificações | Roteiro | Verificações |
| --- | --- | --- | --- |
| Caminho inteiro do cobre | 25 | Aço | 18 |
| Pedra lascada | 20 | Aço negro | 26 |
| Argila lascada | 11 | Aço vermelho | 23 |
| Carvoaria | 18 | Caldeira e carcaça | 20 |
| Fogueira | 12 | Cadinho | 29 |
| Montagem de fogueira, forja e fole | 18 | Barril | 18 |
| Forno de cova | 17 | Forno de coque | 18 |
| Cobre | 21 | Forja de lupas | 31 |
| Peças quentes | 8 | Ferro | 18 |
| Bigorna | 27 | Bronze | 15 |
| Ferramentas de cobre | 11 | Liga no vaso | 11 |
| Geração do mundo | 14 | Fio | 13 |
| Veios | 19 | Energia | 33 |
| Alto-forno | 27 |  |  |

Todas passaram nela. Antes disso, quatro coisas falharam e foram corrigidas. O jogo não abriu com um som de bloco que não existe, `minecraft:wool`. O roteiro da carcaça contou um bloco de tijolos que só o cliente via e pôs a bancada no caminho da caldeira. O do começo ao fim, com tudo certo no jogo, não recolheu a última pedra e a deu por perdida. E um teste do mod contava com a posição das receitas da bigorna, que mudou. As causas estão nos [problemas conhecidos](KNOWN_ISSUES.md). O custo da energia foi medido de novo e não mudou. O tempo de geração dos veios continua sem medida.

## Auditoria

- [Compatibilidade](COMPATIBILITY.md): nenhum bloqueio de API encontrado para a cadeia do cobre nem para a primeira máquina elétrica. A viabilidade integral continua em aberto.
- [Inventário](MOD_INVENTORY.md): 286 projetos classificados. Nenhum pode ser importado automaticamente.
- [Licenças](LICENSES.md): 50 projetos têm todos os direitos reservados. Create e Ad Astra têm código livre e arte reservada.
- Referências do [cobre](reference/COPPER_CHAIN.md), do [bronze](reference/BRONZE.md), do [ferro](reference/IRON.md), do [aço](reference/STEEL.md), da [borracha](reference/RUBBER.md), da [energia](reference/FIRST_ENERGY.md) e das [primeiras máquinas](reference/FIRST_MACHINES.md): números e padrões lidos do código-fonte, não medidos no jogo original.
- [Medições](BENCHMARKS.md): custo da rede elétrica fora e dentro do jogo.

**Próxima ação:** consulte [próximas ações](NEXT_STEPS.md).
