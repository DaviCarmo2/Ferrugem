# Da oficina à média tensão

O que o pack pede entre as máquinas de baixa tensão e o primeiro alumínio, e o que o mod já faz disso. Lido em 29/12/2026.

`GT` é o GregTech CEu Modern 7.5.3, em `src/main/java/com/gregtechceu/gtceu`. `K` é o `kubejs` do pack, no commit `61f5a474`. `C` é o Core-Modern.

## 1. O alto-forno elétrico

É ele que abre o alumínio, e com ele a carcaça de média tensão.

- **Forma:** 3 por 3, com quatro andares. A base e o topo são de carcaça de invar, com pelo menos nove; os dois andares do meio são de serpentina, ocos no centro. O abafador fica no meio do topo, com ar livre em cima, e o controlador, no meio da frente da base (`GT:common/data/machines/GTMultiMachines.java:134-151`, `IMufflerMachine.java`).
- **Calor:** 1800 K com serpentina de cuproníquel (`GT:common/block/CoilBlock.java:59`).
- **Energia:** cada porta de baixa tensão recebe 2 A, só pela frente, e guarda 1024 EU. Duas delas somam uma de média tensão (`WorkableElectricMultiblockMachine.java:268-277`), e por isso bastam para os 100 EU por tick da safira. São quatro turbinas. O pó de alumínio gasta 120, e aí o fio conta: o duplo de cobre nu perde 4 EU por pacote e só entrega 112; o de cuproníquel perde 2 e entrega os 120 exatos.
- **Itens:** a porta de baixa tensão tem quatro espaços.
- **Manutenção:** a porta nova vem com seis problemas, e nada começa antes do conserto. O jogo procura no inventário a chave de boca, a chave de fenda, a marreta, o martelo, o alicate e o pé de cabra, e gasta um ponto de cada. A cada mil ticks de trabalho, uma chance em seis mil de quebrar de novo (`IMaintenanceMachine.java`, `MaintenanceHatchPartMachine.java:172-289`; o pack a deixa ligada em `config/gtceu.yaml:236`).

| Peça | Receita | Fonte |
| --- | --- | --- |
| Controlador | `AAA` `BCB` `DBD`: 3 fornos elétricos, 3 circuitos, carcaça de invar, 2 cabos de estanho | `K:server_scripts/tfg/machines/recipes.multiblocks.js:29-49` |
| 2 carcaças de invar | `PhP` `PFP` `PwP`: 6 chapas e uma armação; ou na montadora, circuito 6, 50 ticks, 16 EU | `GT:data/recipe/misc/MetaTileEntityLoader.java:78-81`, `MachineRecipeLoader.java:741-744` |
| Armação de invar | 8 hastes e a chave de boca dão 2; na montadora, 4 hastes dão 1, circuito 4, 64 ticks, 7 EU | `GT:data/recipe/generated/MaterialRecipeHandler.java:551-565` |
| Serpentina de cuproníquel | na montadora: 8 fios duplos de cuproníquel, 8 folhas de aço azul, 4 tijolos de magnésia e 144 mB de liga de estanho, 200 ticks, 30 EU | `K:server_scripts/tfg/machines/recipes.coils.js:94-101` |
| Porta de energia | ` V ` `CHC`: bobina, 2 cabos de estanho e a carcaça; ou na montadora, 200 ticks, 30 EU | `MetaTileEntityMachineRecipeLoader.java:197-209` |
| Bobina de baixa tensão | haste de ferro magnética e 16 fios finos de aço, circuito 1, 200 ticks, 30 EU | `AssemblerRecipeLoader.java:177-181` |
| Porta de entrada ou de saída | carcaça, caixote de aço e 576 mB de cola, circuito 1 ou 2, 300 ticks, 30 EU | `MetaTileEntityLoader.java:955` |
| Caixote de aço | `RPR` `PhP` `RPR`: 4 hastes longas e 4 chapas; ou na montadora, circuito 1, 200 ticks, 16 EU | `MachineRecipeLoader.java:988-990` |
| Porta de manutenção | `dwx` `hHc` `fsr`: a carcaça e oito ferramentas em volta | `MetaTileEntityLoader.java:396-397` |
| Abafador | `HM` `PR`: carcaça, motor, cano normal de bronze e rotor de estanho | `MetaTileEntityLoader.java:879` |
| Pé de cabra | `hDS` `DSD` `SDf`: 3 hastes e 4 corantes azuis | `GT:data/recipe/generated/ToolRecipeHandler.java` |

**A serpentina é a do pack, e não a do GregTech.** A primeira leitura deste arquivo trazia a folha de bronze, que o pack troca por aço azul e tijolo de magnésia. Para as 16: 128 lingotes de cuproníquel (64 de cobre e 64 de níquel), 32 de aço azul, 64 tijolos e 2304 mB de liga de estanho.

## 2. O tijolo de magnésia

Tudo em `K:server_scripts/tfg/machines/recipes.coils.js`.

1. **Magnésia:** 13 pós de terra de pisão no forno de coque, 800 ticks, sem creosoto (`:21-24`). O outro caminho é o amianto, que o pack só aceita com os perigos do GregTech desligados, e eles estão ligados (`config/gtceu.yaml:534`).
2. **Pó de barro refratário:** o barro refratário no forno elétrico.
3. **Massa:** no misturador, magnésia, barro refratário, um pó de grafite ou quatro montinhos e 10 resinas pegajosas dão 3, em 100 ticks, a 15 EU.
4. **Tijolo:** a massa e o molde de lingote na fornalha de ligas, 160 ticks, 30 EU. O molde fica, e se faz na mesa de artesão (`K:server_scripts/tfg/primitive/recipes.artisan_table.js:92-99`).

São 22 cozidas para as 16 serpentinas: 286 pós de terra de pisão, 22 de barro, 22 de grafite e 220 resinas.

O **misturador** é `GRG` `GEG` `CMC`: vidro, rotor de estanho, motor, circuito e carcaça (`MetaTileEntityLoader.java:834`). Ele também faz argamassa sem barril: areia e 100 mB de água de cal dão 16, em 600 ticks, a 7 EU (`K:server_scripts/tfc/recipes.js:159`).

## 3. Os metais

- **Cuproníquel:** cobre e níquel, metade de cada. Sai do cadinho (`K:server_scripts/tfc/recipes.metals.js:54-57`, de 45 a 55%) ou da fornalha de ligas (`MachineRecipeLoader.java:364`). O fio duplo leva 128 V a 2 A e perde 2 V por bloco.
- **Invar:** no cadinho, de 30 a 40% de níquel e o resto de ferro fundido (`K:server_scripts/tfc/recipes.metals.js:32-35`), ou dois ferros e um níquel na fornalha de ligas (`MachineRecipeLoader.java:372-373`).
- **Folha:** a dobradeira tira quatro de uma chapa, com o circuito 1, ou de um lingote, com o 10. Leva a massa do metal em ticks, a 24 EU (`GT:data/recipe/generated/PartsRecipeHandler.java:125-138`).
- **Liga de estanho derretida:** 144 mB por lingote no extrator, 87 ticks, 30 EU (`GT:data/recipe/misc/RecyclingRecipes.java:177-232`).
- **Alumínio:** o pó vira lingote a 1700 K, 120 EU por tick (`GT:common/data/materials/ElementMaterials.java:31-45` e `data/recipe/generated/MaterialRecipeHandler.java:180-214`). O mod ainda não tem o pó.

## 4. De onde sai o alumínio

| Origem | O que pede | Fonte |
| --- | --- | --- |
| Safira, safira verde ou rubi | o alto-forno elétrico, a 1200 K e 100 EU, 320 ticks: 3 pepitas por pedra | `MachineRecipeLoader.java:1085-1101` |
| Bauxita | misturador, lixívia, separador, eletrolisador | `K:server_scripts/gregtech/recipes.js:729-753` |

A safira é o caminho curto. O pó de alumínio, que a centrífuga separa da mica, também funde: 1700 K, 884 ticks, 120 EU. Ver [ORE.md](ORE.md#do-realgar-ao-diodo). O martelo de forja tira a pedra do minério bruto: uma do normal, duas do rico e, do pobre, uma em metade das vezes, em 100 ticks, a 16 EU (`K:server_scripts/tfg/ores_and_materials/recipes.material_ores.js:94-116, 197-206, 269-278`).

Os dois veios são **fundos**: a altura é a do mundo, e não a partir da superfície.

| Veio | Forma | Raridade | Densidade | Altura | Quanto é do mod |
| --- | --- | --- | --- | --- | --- |
| `deep_magnetite_olivine` | bolas, tamanho 37 | 160 | 0,27 | -50 a 20 | 24 de 55: terra de pisão |
| `deep_sapphire` | cano de raio 10, inclinado | 180 | 0,22 | -50 a 20 | 29 de 50: safira azul e verde |

- **O cano** pende de 7 a 20 blocos para um lado sorteado e afina de 2 a 5 na ponta de cima (`C:world/feature/vein/PipeVeinFeature.java`).
- **O sinal** aparece no chão das cavernas em volta: 200 tentativas por coluna com minério, das quais uma em 40 vale, a até 15 blocos para os lados e pelo menos cinco abaixo da superfície (`VeinFeature.java`).

## 5. O que o mod faz diferente

- As rochas do TerraFirmaCraft ainda não existem: os veios fundos trocam a pedra e a ardósia do jogo base, e não só o quartzito.
- O minério de safira verde, a granada, a bentonita, a magnesita e a olivina ficaram de fora. A parte deles no veio fica vazia.
- As portas viram só para os quatro lados, e a energia não entra por cima nem por baixo.
- A porta de saída entrega ao que houver na frente dela. A de entrada recebe por qualquer lado, e não puxa sozinha.
- O caixote guarda 54 pilhas, com a tela do baú grande do jogo; na referência são 72.
- O misturador e a prensa de moldar usam a tela de nove espaços da montadora; na referência são seis.
- Tanque da montadora: um só. Cola que sobrou impede a liga de estanho até o clique direito no tanque, na tela, jogá-la fora.
- Outras serpentinas, gases e portas de líquido ainda não existem.

## 6. Depois do alumínio

Feito em 01/01/2027. Os números completos estão na [seção 8](#8-o-motor-a-carcaça-e-a-linha-de-128-v).

- **Motor de média tensão:** cabo de cobre, fio duplo de cuproníquel, haste de alumínio e haste magnética de aço (`GT:data/recipe/misc/ComponentRecipes.java:37-40`).
- **Caixa de média tensão:** 8 chapas de alumínio e a chave de boca, ou na montadora, circuito 8, 50 ticks a 16 EU (`MetaTileEntityLoader.java:43-44` e `MachineRecipeLoader.java:671-674`).
- **Carcaça de média tensão:** 4 chapas de baquelite, 2 de alumínio, 2 cabos de cobre e a caixa (`K:server_scripts/tfg/machines/recipes.bakelite.js:93-103`); ou na montadora, a caixa, 2 cabos e 576 mB de baquelite (`:105-111`).
- **Turbina de média tensão:** não é a mesma forma da de baixa, como a primeira leitura deste arquivo dizia. O pack troca a receita: pede rotor de magnálio e cano enorme de alumínio (`K:server_scripts/gregtech/recipes.machines.js:926-940`).

O aço comum pede oxigênio nesse forno (`MachineRecipeLoader.java:1102-1107`), e os aços coloridos, o pó deles (`K:server_scripts/tfg/ores_and_materials/recipes.alloys.js:20-70`).

## 7. Do creosoto ao circuito de média tensão

Lido em 31/12/2026 e em 01/01/2027. `B` é `K:server_scripts/tfg/machines/recipes.bakelite.js`. Tudo cabe em baixa tensão.

| Passo | Entra | Sai | Máquina | Ticks | EU por tick | Onde |
| --- | --- | --- | --- | ---: | ---: | --- |
| Fenol | 500 mB de creosoto | 25 mB | destilaria, circuito 2 | 160 | 24 | `B:28-39`, `GT:common/data/GTRecipeTypes.java:536-590` e `GT:api/recipe/RecipeHelper.java:377-401` |
| Metano | 100 mB de creosoto | 25 mB | destilaria, circuito 4 | 32 | 24 | o mesmo |
| Soda cáustica | 1000 mB de lixívia | um pó | destilaria | 100 | 2 | `K:server_scripts/tfc/recipes.js:128-132` |
| Oxigênio | 1000 mB de água | 1000 mB, e 2000 de hidrogênio | eletrolisador | 1500 | 30 | `GT:data/recipe/serialized/chemistry/SeparationRecipes.java:345-349` |
| Formaldeído | 1000 mB de metano e 1000 de oxigênio | 1000 mB, e 2000 de hidrogênio | reator químico, circuito 1 | 200 | 30 | `B:20-26` |
| Resina fenólica | 500 mB de fenol e 1000 de formaldeído; o pó de soda cáustica não se gasta | 1000 mB | reator químico | 100 | 30 | `B:47-52` |
| Pó de madeira tratada | uma madeira tratada | um | triturador | 98 | 2 | `GT:data/recipe/misc/RecyclingRecipes.java:106-148 e 423-430` |
| Aglomerado tratado | 4 pós de madeira tratada e uma resina pegajosa | 4 | misturador | 100 | 15 | `K:server_scripts/tfg/primitive/recipes.glue_and_chipboard.js:125-129` |
| Baquelite | 144 mB de resina e um aglomerado tratado | 144 mB | misturador | 100 | 30 | `B:54-59` |
| Chapa de baquelite | 144 mB, com o molde de chapa | uma | solidificador | 40 | 7 | `GT:data/recipe/generated/PartsRecipeHandler.java:308-319` |
| Folha de baquelite | uma chapa | 4 | dobradeira, circuito 1 | 7 | 24 | `PartsRecipeHandler.java:125-131` |
| Placa fenólica | 2 folhas de baquelite, 2 papéis e uma placa de resina | uma | prensa de moldar | 150 | 30 | `B:70-74` |
| Placa impressa | uma placa fenólica e **8 fios de prata** | uma | mesa de artesão, 6 por 6 | | | `K:server_scripts/tfg/primitive/recipes.artisan_table.js:597-609` e `C:common/recipe/ArtisanType.java:199-210` |
| Circuito de média tensão | sobre a placa impressa: 2 diodos, 2 fios de cobre, 3 circuitos de baixa tensão e uma chapa de aço | um | suporte e braço | | | `K:server_scripts/tfg/machines/recipes.components.js:109-123` |

- **A destilaria simples** faz um só dos líquidos da torre, que o circuito escolhe, com um quarto da energia e o dobro do tempo. A receita da torre é por balde, e a dela se divide pelo maior número, até 50, que ainda deixa 25 mB dos dois lados: por dois no fenol e por dez no metano. O lubrificante, no circuito 1, e o gás carbônico, no 3, não servem a nada no mod, e ficaram de fora.
- **A conta:** um balde de resina pede dez de creosoto para o fenol e quatro para o metano, e dá 27 folhas, que são treze placas. Perto de um balde de creosoto por placa, e de 18 mil EU, que uma turbina faz em meio minuto. O fenol e a prensa são mais da metade disso.
- **A placa impressa é de prata.** A primeira leitura deste arquivo dizia fio de cobre: o desenho está no KubeJS, mas os materiais, só no Core.
- **O fio** sai da trefila, no circuito 1: um lingote de prata dá dois em 107 ticks, e um de ouro, em 196, a 7 EU.

| Máquina | Bancada | Fonte |
| --- | --- | --- |
| Destilaria | `GBG` `CMC` `WPW`: 2 vidros, uma mola de cobre, 2 circuitos, a carcaça, 2 cabos e uma bomba | `GT:data/recipe/misc/MetaTileEntityLoader.java:822` e `GTCraftingComponents.java:625-627` |
| Eletrolisador | `IGI` `IMI` `CWC`: 4 fios de ouro, um vidro, a carcaça, 2 circuitos e um cabo | `:808` e `GTCraftingComponents.java:114-116` |
| Prensa de moldar | `WPW` `CMC` `WPW`: 4 cabos, 2 pistões, 2 circuitos e a carcaça | `:838` |

A **mola de cobre** é uma haste longa, batida na bigorna ou curvada na dobradeira, com o circuito 1, em 200 ticks a 16 EU. A haste longa são duas hastes, soldadas na bigorna de pedra ou juntas no martelo de forja, em 63 ticks a 16 EU (`PartsRecipeHandler.java:408-438 e 566-571`; `K:server_scripts/tfg/ores_and_materials/recipes.material_tag_prefixes.js:316 e 529-542`).

### Como o mod faz

- **Dois tanques de cada lado.** O reator e o misturador recebem dois líquidos, e o reator e o eletrolisador entregam dois. Cada líquido tem um tanque certo, e os dois que uma receita pede nunca ficam no mesmo: assim metano demais não toma o lugar do oxigênio. Na referência o reator tem três de entrada, e qualquer líquido vai a qualquer um.
- **O hidrogênio transborda.** Na referência, com o tanque dele cheio a máquina para, e quem joga põe uma tampa de descarte. O mod não tem tampas, nada usa o hidrogênio ainda, e o que não cabe nos 8.000 mB se perde.
- **O clique direito no tanque, na tela, joga fora o que há nele.** Não existe na referência. Antes era preciso quebrar a máquina e pôr de novo.
- **A máquina encostada recebe sozinha.** Uma destilaria e o eletrolisador em volta de um reator, ele ao lado do outro, com a outra destilaria, e depois o misturador e o solidificador: do creosoto e da água saem chapas sem ninguém mexer.
- **O gás vai em balde, como um líquido,** e corre no chão como um. Na referência ele vai em células.

## 8. O motor, a carcaça e a linha de 128 V

Lido em 01/01/2027.

| Peça | Receita | Fonte |
| --- | --- | --- |
| Cabo de cobre | só na montadora: um fio de cobre e 144 mB de borracha, 100 ticks, 7 EU | `GT:data/recipe/generated/WireRecipeHandler.java` |
| Haste magnética de aço | só na polarizadora: uma haste de aço, 28 ticks, 16 EU | `GT:data/recipe/generated/PolarizingRecipeHandler.java` |
| Motor de média tensão | `CWR` `WMW` `RWC`: 2 cabos de cobre, 4 fios duplos de cuproníquel, 2 hastes de alumínio e a magnética de aço; ou na montadora, 100 ticks, 30 EU | `GT:data/recipe/misc/ComponentRecipes.java:37-40 e 76-83` |
| Magnálio | na fornalha de ligas: um pó de magnésio e dois alumínios, em pó ou lingote, dão 3, em 150 ticks, a 16 EU | `GT:data/recipe/misc/MachineRecipeLoader.java:376` |
| Rotor de magnálio | `ChC` `SRf` `CdC`: 4 chapas, um parafuso, um anel e três ferramentas. Os pinos saem dois por haste, com a serra; o parafuso, de dois pinos, com a lima | `GT:data/recipe/generated/PartsRecipeHandler.java:442-447` |
| Chapa dupla de alumínio | só na prensa de moldar: 2 chapas e um fundente, 52 ticks, 30 EU | `K:server_scripts/tfg/ores_and_materials/recipes.material_tag_prefixes.js:221-248` |
| Cano enorme de alumínio | 6 chapas duplas, chave de boca e martelo | `GT:data/recipe/generated/PipeRecipeHandler.java:36` |

| Máquina | Bancada | Fonte |
| --- | --- | --- |
| Polarizadora de baixa tensão | `ZSZ` `WMW` `ZSZ`: 4 fios de estanho, 2 hastes de ferro, 2 cabos e a carcaça | `GT:data/recipe/misc/MetaTileEntityLoader.java:828` |
| Transformador de baixa tensão | ` CC` `TH ` ` CC`: 4 cabos de estanho, um de cobre e a carcaça; ou na montadora, 20 ticks, 30 EU | `:890` |
| Eletrolisador de média tensão | `IGI` `IMI` `CWC`: 4 fios de prata, um vidro, a carcaça, 2 circuitos de média tensão e um cabo de cobre | `:808` |
| Turbina de média tensão | `BAB` `CDC` `EFE`: um circuito, 2 canos enormes de alumínio, 2 rotores de magnálio, a carcaça, 2 motores e um cabo de cobre | `K:server_scripts/gregtech/recipes.machines.js:926-940` |

- **Uma tensão acima** faz a receita em metade do tempo, com o quádruplo da energia por tick (`GT:api/recipe/OverclockingLogic.java`). Até 32 EU por tick, a receita é de baixa tensão; de 33 a 128, de média.
- **Reserva:** 64 pacotes, que são 8.192 EU. A máquina recebe 1 A, e 2 enquanto trabalha com menos da metade.
- **Tanques do eletrolisador:** 32.000 mB no de baixa tensão e 48.000 no de média (`GT:common/data/machines/GTMachineUtils.java:115-116` e `GTMachines.java:195`).
- **O transformador** tem a média tensão na frente, a 1 A, e a baixa nas outras cinco faces, a 4 A. Vem partindo 128 V em quatro pacotes de 32; a chave de fenda o faz juntar. Guarda 1.024 EU (`GT:common/machine/electric/TransformerMachine.java:74-100`).
- **A turbina de média tensão** roda até quatro cargas de 640 mB juntas, cada uma de 32 EU por tick durante dez ticks. São 256 mB de vapor por tick, ou dezessete caldeiras de alta pressão. Em volta dela cabem cinco, e o mod não tem cano de vapor. Por isso a linha começa no transformador: quatro turbinas de baixa, com as caldeiras delas, e um cabo de cobre.
- **Tensão demais na máquina:** ela some e explode com força 3 na média tensão, e a explosão quebra blocos.
- **Tensão demais no fio:** o cabo de estanho com 128 V esquenta 36 K por tick, só deixa passar 32 V por pacote e pega fogo em 76 ticks (`GT:common/pipelike/cable/EnergyNetHandler.java:73-88`).

| No eletrolisador | Sai | Ticks | EU por tick |
| --- | --- | ---: | ---: |
| 2 magnésias | um pó de magnésio e 1.000 mB de oxigênio | 40 | 30 |
| 5 pós de safira | 2 de alumínio e 3.000 mB de oxigênio | 100 | 30 |
| 19 pós de mica, só em média tensão | 3 de alumínio, 3 de silício, um de potássio e 10.000 mB de oxigênio | 380 | 60 |
| 25 pós de terra de pisão, só em média tensão | 2 de magnésio, 4 de silício, 14.000 mB de oxigênio e 4.000 de hidrogênio | 350 | 60 |

As duas de baixo vêm da conta que o GregTech faz com a fórmula de cada pó (`GT:data/recipe/generated/DecompositionRecipeHandler.java:102-104`), como as de cima. O pó de safira sai do triturador, um por pedra, em 20 ticks a 2 EU. O eletrolisador de média tensão é a primeira máquina dessa tensão no mod porque tira alumínio da mica, que já vem dos veios, sem depender da safira dos veios fundos.

### Como o mod faz

- A mica solta também 2.000 mB de flúor, e a terra de pisão, 1.000 mB de água. Os dois ficaram de fora: nada no mod usa o flúor, e o eletrolisador só tem dois tanques de saída.
- O transformador só vira para os quatro lados. Na referência, a frente também pode olhar para cima ou para baixo.
- Um transformador com um fio de um lado ao outro não alimenta a si mesmo.
- A borracha do cabo não derrete antes do fio: na referência, um cabo que esquenta perde primeiro a capa.
- A porta de energia de média tensão pede um chip de potência ultrabaixa, e ficou para depois.
