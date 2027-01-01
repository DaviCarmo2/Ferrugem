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
- O misturador usa a tela de nove espaços da montadora; na referência são seis.
- Tanque da montadora: um só. Cola que sobrou impede a liga de estanho até a máquina ser quebrada e posta de novo.
- Outras serpentinas, gases e portas de líquido ainda não existem.

## 6. Depois do alumínio

- **Motor de média tensão:** cabo de cobre, fio duplo de cuproníquel, haste de alumínio e haste magnética de aço (`GT:data/recipe/misc/ComponentRecipes.java:37-40`).
- **Circuito de média tensão:** no suporte, sobre uma placa fenólica: 2 diodos, 2 fios de cobre, 3 circuitos de baixa tensão e uma chapa de aço (`K:server_scripts/tfg/machines/recipes.components.js:109-123`). O diodo já se faz; a placa ainda não existe no mod.

### O que falta para o circuito: a placa fenólica

Lido em 31/12/2026. `B` é `K:server_scripts/tfg/machines/recipes.bakelite.js`. Tudo cabe em baixa tensão.

| Passo | Entra | Sai | Máquina | Ticks | EU por tick | Onde |
| --- | --- | --- | --- | ---: | ---: | --- |
| Fenol | creosoto | 50 mB de cada 1000 | destilaria, circuito 2 | 320 por 1000 mB | 24 | `B:28-39` e `GT:common/data/GTRecipeTypes.java:536-590` |
| Metano | creosoto | 250 mB de cada 1000 | destilaria, circuito 4 | 320 por 1000 mB | 24 | o mesmo |
| Oxigênio | 1000 mB de água | 1000 mB, e 2000 de hidrogênio | eletrolisador | 1500 | 30 | `GT:data/recipe/serialized/chemistry/SeparationRecipes.java:345-349` |
| Formaldeído | 1000 mB de metano e 1000 de oxigênio | 1000 mB, e 2000 de hidrogênio | reator químico, circuito 1 | 200 | 30 | `B:20-25` |
| Resina fenólica | 500 mB de fenol e 1000 de formaldeído; o pó de soda cáustica não se gasta | 1000 mB | reator químico | 100 | 30 | `B:47-52` |
| Baquelite | 144 mB de resina e um aglomerado tratado | 144 mB | misturador | 100 | 30 | `B:54-59` |
| Placa fenólica | 2 folhas de baquelite, 2 papéis e uma placa de resina | uma | prensa de moldar | 150 | 30 | `B:70-74` |
| Placa impressa | uma placa fenólica e fios de cobre | uma | mesa de artesão, 6 por 6 | | | `K:server_scripts/tfg/primitive/recipes.artisan_table.js:597-609` |

- **A destilaria simples** faz um só dos líquidos da torre, que o circuito escolhe, com um quarto da energia e o dobro do tempo.
- **O aglomerado tratado** sai do misturador: 4 pós de madeira tratada e uma resina pegajosa dão 4 (`K:server_scripts/tfg/primitive/recipes.glue_and_chipboard.js:125-129`).
- **Máquinas novas:** destilaria, eletrolisador e prensa de moldar (`GT:data/recipe/misc/MetaTileEntityLoader.java:808, 822 e 838`). O reator químico passa a precisar de dois líquidos de entrada e dois de saída.
- **Carcaça de média tensão:** 4 chapas de baquelite, 2 de alumínio, 2 cabos de cobre e as caixas de média tensão (`B:93-103`).

O aço comum pede oxigênio nesse forno (`MachineRecipeLoader.java:1102-1107`), e os aços coloridos, o pó deles (`K:server_scripts/tfg/ores_and_materials/recipes.alloys.js:20-70`).
