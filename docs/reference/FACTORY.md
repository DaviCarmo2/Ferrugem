# As máquinas elétricas depois da trefila

Dobradeira, montadora, extrator, reator químico e solidificador. Lido do código em 28/12/2026, sem jogar o pack.

- **GT:** GregTech CEu Modern 7.5.3, em `java/com/gregtechceu/gtceu/`.
- **K:** TerraFirmaGreg Modern 0.13.21, em `kubejs/server_scripts/`.

## 1. Peças

| Peça | Bancada | Fonte |
| --- | --- | --- |
| Pistão elétrico | `PPP` `CRR` `CMG`: 3 chapas de aço, 2 cabos de estanho, 2 hastes de aço, 1 motor, 1 engrenagem pequena de aço | `GT:data/recipe/misc/ComponentRecipes.java:542-545` |
| Módulo de esteira | `RRR` `MCM` `RRR`: 6 placas de borracha, 2 motores, 1 cabo | `:167-170` |
| Braço robótico | `CCC` `MRM` `PXR`: 3 cabos, 2 motores, 2 hastes, 1 pistão, 1 circuito | `:668-670` |
| Dobradeira | `PBP` `CMC` `EWE`: 2 pistões, 1 chapa de aço, 2 circuitos, a carcaça, 2 motores, 1 cabo | `GT:data/recipe/misc/MetaTileEntityLoader.java:786-787` |
| Montadora | `ACA` `VMV` `WCW`: 2 braços, 2 esteiras, 2 circuitos, a carcaça, 2 cabos | `:784-785` |

A engrenagem sai da bigorna, como a de ferro forjado: um lingote de aço, nível 4 (`K:tfg/ores_and_materials/recipes.material_tag_prefixes.js:583-596`).

Somando tudo, a dobradeira leva 4 motores e 2 circuitos; a montadora, 10 motores e 4 circuitos.

## 2. Dobradeira

Um lingote vira uma chapa, com o circuito 1, a 24 EU por tick. O prazo, em ticks, é a massa do metal (`GT:data/recipe/generated/MaterialRecipeHandler.java:390-395`). Na bigorna, a mesma chapa gasta dois lingotes.

| Metal | Ticks | Metal | Ticks |
| --- | ---: | --- | ---: |
| Cobre | 63 | Aço | 56 |
| Estanho | 118 | Aço negro | 64 |
| Ouro | 196 | Aço vermelho | 75 |
| Bronze | 76 | Liga de estanho | 87 |
| Bronze de bismuto | 92 | Liga vermelha | 80 |
| Bronze negro | 98 | Latão-cobalto | 58 |
| Ferro forjado | 56 | | |

A massa de um elemento é prótons mais nêutrons (`GT:common/data/GTElements.java`). A de uma liga é a média das partes, sem a fração (`GT:api/data/chemical/material/Material.java:471-484`).

## 3. Montadora

Nove espaços de entrada. Os itens podem ficar em qualquer um, e repartidos.

| Dá | Entradas | Circuito | Ticks | EU por tick | Fonte |
| --- | --- | ---: | ---: | ---: | --- |
| 1 motor | 2 cabos, 2 hastes de ferro, 1 haste magnética, 4 fios de cobre | qualquer | 100 | 30 | `ComponentRecipes.java:54-60` |
| 1 pistão | 2 hastes de aço, 2 cabos, 3 chapas, 1 engrenagem, 1 motor | qualquer | 100 | 30 | `:563-570` |
| 1 braço | 3 cabos, 2 hastes, 2 motores, 1 pistão, 1 circuito | qualquer | 100 | 30 | `:684-691` |
| 1 caixa de baixa tensão | 8 chapas de aço | 8 | 50 | 16 | `MachineRecipeLoader.java:667-670` |
| 1 caixa de tensão ultrabaixa | 8 chapas de ferro forjado | 8 | 25 | 16 | `:663-666` |
| 2 válvulas a vácuo | 1 tubo de vidro, 1 placa de resina, 2 fios de cobre | 1 | 120 | 7 | `CircuitRecipes.java:314-320`, com a troca de `K:tfg/machines/recipes.components.js:73` |
| 2 válvulas eletrônicas | 1 chapa de ferro forjado, 1 tubo de vidro, 2 fios de liga vermelha | 14 | 50 | 7 | `K:tfg/machines/recipes.components.js:29-34` |
| 1 cabo de estanho | 1 fio, 144 mB de borracha derretida | qualquer | 100 | 7 | `WireRecipeHandler.java:157-162` |
| 1 esteira | 1 cabo, 2 motores, 864 mB de borracha | 1 | 100 | 30 | `ComponentRecipes.java:189-195` |
| 1 bomba | 1 cabo, 1 cano de bronze, 1 parafuso e 1 rotor de estanho, 2 anéis de borracha, 1 motor | qualquer | 100 | 30 | `:260-268` |

Na bancada, o cabo gasta uma placa, que são dois lingotes de borracha. Na montadora, um.

**Fora desta etapa:** a carcaça de baixa tensão, que na montadora pede 288 mB de polietileno e não de borracha, e o resistor, que pede fio fino.

## 4. Trefila, com mais dois metais

Fio de estanho em 118 ticks e de liga vermelha em 80, a 7 EU, com o circuito 1 (`GT:data/recipe/generated/WireRecipeHandler.java:109-118`).

## 5. Energia

Tudo cabe em um pacote de 32 V. Uma turbina, com um cabo de estanho no meio, sustenta uma máquina de 30 EU por tick sem parar. Duas montadoras pedem duas turbinas.

## 6. A borracha sem manivela

| Máquina | Bancada | Fonte |
| --- | --- | --- |
| Extrator | `GCG` `EMP` `WCW`: 2 vidros, 2 circuitos, 1 pistão, a carcaça, 1 bomba, 2 cabos | `MetaTileEntityLoader.java:796-797` |
| Reator químico | `GRG` `WEW` `CMC`: 2 vidros, 1 rotor de estanho, 2 cabos, 1 motor, 2 circuitos, a carcaça | `:814-815` |
| Solidificador | `PGP` `WMW` `CBC`: 2 bombas, 1 vidro, 2 cabos, a carcaça, 2 circuitos, 1 baú | `:824-825` |

As peças:

| Peça | De onde | Fonte |
| --- | --- | --- |
| Bomba elétrica | `SXR` `dPw` `RMC`: parafuso e rotor de estanho, 2 anéis de borracha, cano de bronze, motor, cabo, chave de fenda e chave de boca | `ComponentRecipes.java:232-236` |
| Rotor de estanho | `ChC` `SRf` `CdC`: 4 chapas, parafuso, anel, martelo, lima e chave de fenda | `PartsRecipeHandler.java:447-451` |
| Cano de bronze | `XXX` `w h`: 3 chapas, chave de boca e martelo | `PipeRecipeHandler.java:192-194` |
| Anel de borracha | uma placa e a faca | `CraftingRecipeLoader.java:109-110` |
| 8 parafusos ou 4 anéis de estanho | um lingote na bigorna, nível 1 | `K:tfg/ores_and_materials/recipes.material_tag_prefixes.js:349-374` |

As receitas:

| Máquina | Gasta | Dá | Ticks | EU por tick | Fonte |
| --- | --- | --- | ---: | ---: | --- |
| Extrator | 1 tora da selva | 250 mB de látex | 600 | 20 | `K:tfg/primitive/recipes.rubber.js:41-45` |
| Extrator | 1 muda, ou 1 bloco de folhas | 100 ou 50 mB de látex | 750 | 20 | `:47-57` |
| Extrator | 1 lingote ou 1 placa de borracha | 144 mB de borracha derretida | 5 | 30 | `GT:data/recipe/misc/RecyclingRecipes.java:177-187` |
| Reator químico | 1 enxofre, 1 balde de látex | 1 balde de látex vulcanizado | 100 | 20 | `K:tfg/primitive/recipes.rubber.js:150-155` |
| Solidificador | 1 balde de látex vulcanizado | 4 borrachas cruas | 100 | 20 | `:163-167` |
| Solidificador | 1 cinza, 1 balde de látex ou de resina de conífera | 2 resinas pegajosas | 240 | 16 | `:111-123` |

- Cada tanque guarda 8.000 mB (`GT:common/data/machines/GTMachineUtils.java:110-112`). Os do eletrolisador são maiores: 32.000 no de baixa tensão e 48.000 no de média (`:115-116`).
- O líquido pronto passa a cada 5 ticks para a máquina encostada que o aceitar. No GregTech sai por um lado só, que se escolhe; aqui, por todos menos a frente.
- O balde enche o tanque de entrada e esvazia o de saída. O de entrada se esvazia trabalhando, ou com o clique direito nele, na tela, que joga fora o que houver.
- O reator também faz o formaldeído e a resina fenólica, com dois líquidos, e o solidificador, a chapa de baquelite, com o molde. Ver [MEDIUM_VOLTAGE.md](MEDIUM_VOLTAGE.md#7-do-creosoto-ao-circuito-de-média-tensão).

**O que muda:** uma torneira dá um balde de látex em 4 minutos; o extrator, em 2, com quatro toras. A panela leva pouco mais de um minuto por balde, e o reator, 5 segundos. A prensa pede a manivela girando nove segundos por borracha crua; o solidificador faz quatro em 5 segundos.

## 7. A oficina

Seis máquinas de baixa tensão, sem líquido nem circuito. Lido em 29/12/2026.

| Máquina | Bancada | Fonte |
| --- | --- | --- |
| Triturador | `PEG` `WWM` `CCW`: pistão, motor, diamante, 3 cabos, a carcaça, 2 circuitos | `MetaTileEntityLoader.java:802` |
| Torno | `WCW` `EMD` `CWP`: 3 cabos, 2 circuitos, motor, a carcaça, diamante, pistão | `:800` |
| Compressor | ` C ` `PMP` `WCW`: 2 circuitos, 2 pistões, a carcaça, 2 cabos | `:790` |
| Forno elétrico | `ECE` `CMC` `WCW`: 2 circuitos, 4 fios duplos de cobre, a carcaça, 2 cabos | `:794` e `GTCraftingComponents.java:578-591` |
| Fornalha de ligas | a mesma forma, com 4 fios quádruplos | `:782` e o mesmo arquivo |
| Martelo de forja | `ABA` `CDC` `AEA`: 4 cabos, pistão, 2 circuitos, a carcaça, a bigorna de aço | `K:gregtech/recipes.machines.js:136-146` |

O fio duplo são dois fios na bancada, e o quádruplo, quatro, ou dois duplos. A bancada também os separa (`GT:data/recipe/generated/WireCombiningHandler.java:49-80`). A trefila os faz direto, com o circuito 2 ou 4, e gasta o mesmo cobre (`WireRecipeHandler.java:119-128`). O duplo leva 2 A e perde 4 V por bloco, como o simples; o quádruplo leva 4 A e perde 6 V (`GT:common/pipelike/cable/Insulation.java:22-24`).

### Triturador

| Gasta | Dá | Ticks | EU por tick | Fonte |
| --- | --- | ---: | ---: | --- |
| pedrinha de minério | 1 punhado de pó | a massa do minério | 7 | `K:tfg/ores_and_materials/recipes.material_ores.js:18-23` |
| bruto pobre | 1 triturado, em metade das vezes | 40 | 2 | `:138-150` |
| bruto normal ou rico | 1 ou 2 triturados | 40 | 2 | `:219` e `:288` |
| pó de grafite ou carvão vegetal | 4 pós finos | 60 | 2 | `K:tfg/ores_and_materials/recipes.material_tag_prefixes.js:67-71` |
| areia | 1 pó de areia de quartzo | 30 | 2 | `K:tfg/natural_blocks/recipes.sand.js:160` |
| vidro | 1 pó de vidro | 20 | 2 | `K:tfg/ores_and_materials/recipes.quartzes.js:112-118` |
| tora de madeira dura | 4 pós de madeira dura | 70 | 2 | `K:tfg/primitive/recipes.paper.js:68-73` |
| tira de madeira de molho | 3 punhados | 100 | 2 | `:111-116` |

- A mica rende em dobro, e por isso a pobre dá um triturado sempre.
- O triturador de baixa tensão só entrega a primeira saída de cada receita (`GTMachines.java:238-242`). Os triturados a mais, por sorte, vêm na alta tensão.
- A massa de um minério é a média das partes dele: cobre nativo 63, bismutinita 102, esfalerita 48, hematita 32, limonita 22, magnetita 33, garnierita 37, ouro 196, prata 107, cassiterita 50, cobaltita 55 e mica 20.
- **O triturado, o lavado e o refinado** também entram. Ver [ORE.md](ORE.md#a-lavadora-e-as-centrífugas).
- **Fora daqui:** o pó de tijolo, sem uso ainda; e a tora de abeto, que é madeira mole.

### Torno

Um lingote dá duas hastes, a 16 EU, no dobro da massa em ticks. O pack deixa `harderRods` desligado (`config/gtceu.yaml:13`); ligado, seria uma haste e dois punhados de pó (`PartsRecipeHandler.java:491-503`). O pino de aço vira parafuso em 7 ticks, a 4 EU (`:101-106`). A tora perde a casca em 50 ticks e a tábua vira oito gravetos em 20, as duas a 7 EU (`K:tfg/natural_blocks/recipes.wood.js:43-47` e `:1153-1157`).

### Forno elétrico

Faz o que o pack põe em fornalha comum, em 200 ticks, a 4 EU (`GTRecipeTypes.java:82-84`).

- **Minério.** O normal, o triturado, o lavado e o pó dão um lingote, e o rico, dois (`K:recipes.material_ores.js:46-69`, `:238` e `:303`; `OreRecipeHandler.java:58-72`, `:324` e `:440`). Hematita, limonita e magnetita dão ferro (`MaterialFlagAddition.java`). Bismutinita e mica não dão lingote.
- **O pobre** daria quatro pepitas, que quase nenhum metal tem no mod. Fica para o triturador.
- **Barro.** As onze peças que o mod queima no forno de cova (`K:tfg/primitive/recipes.clay.js:60-63`).
- **Cinza e cal.** Uma tora dá quatro cinzas (`K:tfg/primitive/recipes.wood.js:9`), e o fundente vira cal (`K:tfc/recipes.js:38`).
- **Comida.** No pack é a do TerraFirmaCraft. Aqui, a do jogo base: seis carnes e peixes, coelho, batata e alga.

### Fornalha de ligas

A elétrica e a de vapor fazem o mesmo. No GregTech, a receita dá em ticks 50 por lingote que sai, a 16 EU (`MachineRecipeLoader.java:361-412`).

| Gasta | Dá | Ticks | Fonte |
| --- | --- | ---: | --- |
| 3 cobres, 1 estanho | 4 bronzes | 200 | `MachineRecipeLoader.java:362` |
| 3 cobres, 1 zinco | 4 latões | 200 | `:363` |
| 1 ferro ou ferro forjado, 1 estanho | 2 ligas de estanho | 100 | `:370-371` |
| 1 cobre, 4 redstones | 5 ligas vermelhas | 50 | `K:tfg/ores_and_materials/recipes.alloys.js:262` |
| 4 latões, 1 bismuto | 5 bronzes de bismuto | 200 | `:207` |
| 1 cobre, 4 ouros ou 4 pratas | 5 ouros rosados ou pratas de lei | 200 | `:175` e `:183` |
| 1 aço fraco, 1 ferro-gusa | 2 aços negros de alto carbono | 600, a 4 EU | `K:tfc/recipes.metals.js:123` |
| 1 aço azul fraco, 1 aço negro | 2 aços azuis de alto carbono | 700, a 4 EU | `:140` |
| 1 aço vermelho fraco, 1 aço negro | 2 aços vermelhos de alto carbono | 700, a 4 EU | `:157` |

As quatro da borracha e do vidro estão em [RUBBER.md](RUBBER.md). O bronze negro pede eletro, que o mod não tem.

### Compressor

Chapa de aglomerado em 200 ticks, a 7 EU. Nove lingotes ou pepitas de cobre, ferro e ouro, quatro areias, tijolos ou bolas de argila, em 300, a 2 EU (`MaterialRecipeHandler.java:378-382` e `:507-510`; `VanillaStandardRecipes.java:56-84`). Quatro bolas de neve em 40 (`K:tfg/primitive/recipes.ice.js:136`). O pack tira o tijolo de coque dele (`K:gregtech/recipes.machines.js:236`).

### Martelo de forja

Bate a frio o que a bigorna pede quente, a 4 EU: lupa crua, lupa refinada, em 200 ticks; ferro-gusa, aço de alto carbono e aço negro, em 300; aço azul e vermelho, em 400 (`K:tfc/recipes.metals.js:64-111`). Com a fornalha de ligas, os aços sobem do ferro-gusa ao vermelho sem bigorna nem solda. O martelo do pack ainda tritura minério e bate chapa, que o triturador e a dobradeira fazem gastando menos.

## 8. Item que passa de uma máquina a outra

No GregTech, toda máquina tem um lado de saída, que a chave de boca escolhe, e empurra o item pronto por ele a cada 5 ticks (`SimpleTieredMachine.java:239-275`). Aqui também.

- **Escolher:** o meio da face é ela mesma; cada borda, o lado encostado nela; os cantos, o lado de trás (`GTUtil.java:106-156`). Assim se alcança um lado tampado pela máquina vizinha. O mesmo lado de novo fecha a saída. A frente não serve.
- **Ver:** um bocal de cobre aparece no lado escolhido. No GregTech é um desenho na face.
- **Para onde:** qualquer coisa que aceite itens: outra máquina, baú, funil, barril.
- **O que entra:** só o que alguma receita da máquina usa, e cada item em um espaço só. No GregTech entra qualquer coisa, e um item errado trava a fila; esta parte é do mod.
