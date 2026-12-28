# Turbina e trefila: o que falta para montá-las

Lista feita em 28/12/2026, depois da primeira carcaça. Números lidos do código-fonte do pack, não medidos no jogo original. No fim do mesmo dia, tudo o que está aqui já estava no mod.

Siglas dos caminhos: `K:` é `kubejs/server_scripts/` do Modpack-Modern, ramo dev (`61f5a474`). `GT:` é `java/com/gregtechceu/gtceu/` do GregTech-Modern v7.5.3-1.20.1 (`91a79b8a`).

## 1. As duas receitas

| Máquina | Peças |
| --- | --- |
| Trefila | 4 motores, 2 cabos de estanho, 2 circuitos, 1 carcaça |
| Turbina | 2 motores, 1 circuito, 1 carcaça, 2 rotores de latão-cobalto, 2 canos enormes de aço, 1 cabo de estanho |

Carcaça, cabo, motor e cano enorme não pedem nada de novo. O longo são as outras duas peças: o circuito e o rotor.

## 2. As peças, da mais simples à mais longa

| Peça | Receita | O que é novo | Fonte |
| --- | --- | --- | --- |
| Cano enorme de aço | seis chapas duplas de aço, a chave de boca e o martelo | nada | `GT:data/recipe/generated/PipeRecipeHandler.java:273` |
| Motor | 2 cabos de estanho, 4 fios de cobre, 2 hastes de ferro e 1 haste magnética | haste magnética: uma haste de ferro com 4 redstones, sem forma | `GT:data/recipe/misc/ComponentRecipes.java:33-36`, `CraftingRecipeLoader.java:117` |
| Rotor de latão-cobalto | `ChC` / `SRf` / `CdC`: 4 chapas, 1 parafuso e 1 anel dele, com martelo, lima e chave de fenda | cobalto, silicato de alumínio e o anel | `GT:data/recipe/generated/PartsRecipeHandler.java:447` |
| Circuito | placa impressa, 2 resistores, 2 válvulas a vácuo, 1 válvula eletrônica, 50 mB de cola e 1 chapa de aço, no braço mecânico | quase tudo | `K:tfg/machines/recipes.components.js:97-107` |

O **latão-cobalto** sai do cadinho: latão 74 a 81%, cobalto e silicato de alumínio 8 a 14% cada (`K:tfc/recipes.metals.js:43-47`). O cobalto vem de um veio de cobaltita na superfície (`kubejs/data/tfg/worldgen/configured_feature/earth/vein/surface_cobaltite.json`).

## 3. O circuito, por dentro

| Parte | Como | Fonte |
| --- | --- | --- |
| Resina pegajosa | 1 cinza de madeira e 1000 mB de látex ou de resina de conífera na panela, 1200 ticks a 300 °C | `K:tfg/primitive/recipes.rubber.js:82-90` |
| Placa de resina | três placas de madeira e seis resinas dão 3 | `GT:data/recipe/misc/CircuitRecipes.java:770` |
| Placa impressa | uma placa de resina e 8 fios de cobre, com chave de fenda e alicate, em uma grade de 6 por 6 da mesa de artesão | `K:tfg/primitive/recipes.artisan_table.js:569-581`, Core-Modern `common/recipe/ArtisanType.java:175-186` |
| Mesa de artesão | `CBC` / `AAA` / `B B`: três chapas duplas de ferro forjado, três madeiras tratadas e dois parafusos de bronze | mesmo arquivo, `:15-23` |
| Madeira tratada | oito tábuas serradas em volta de uma cera dão 8 tábuas tratadas, e quatro delas dão uma madeira tratada. O breu vale como cera | [Firmalife](https://github.com/eerussianguy/firmalife), ramo 1.20.x (`c14882a2`), `recipes/crafting/treated_lumber.json` e `treated_wood.json`; `K:tfg/primitive/recipes.wax.js:6` |
| 2 resistores | `SPS` / `WCW` / ` P `: 2 papéis, 2 resinas, 2 fios de cobre e 1 pó de carvão, mineral ou vegetal | `GT:data/recipe/misc/CircuitRecipes.java:358-385` |
| Lixívia | cinco cinzas e 1000 mB de água na panela, 2000 ticks a 600 °C | TerraFirmaCraft, `data/tfc/recipes/pot/lye.json` |
| Papel | 1 pó de madeira dura e 300 mB de lixívia na panela, 600 ticks a 300 °C; três pancadas na bigorna; secagem na esteira; raspagem com faca sobre uma tora | `K:tfg/primitive/recipes.paper.js:139-160`, TerraFirmaCraft `data/tfc/recipes/scraping/paper.json` |
| Esteira de secagem | três algas; seca em 12 000 ticks | `K:firmalife/recipes.js:487-489`, `defaultconfigs/firmalife-server.toml:13` |
| Válvula a vácuo | sobre a placa de resina, o braço aplica um pino de aço, dois fios de cobre e um tubo de vidro; depois a prensa puxa o ar por 80 | `K:tfg/machines/recipes.components.js:77-85` |
| Cola líquida | 1 resina pegajosa na bacia quente, com a prensa puxando o ar por 400, dá 100 mB. O breu dá 50 | `K:vintage_improvements/recipes.js:505-528` |

A cola entra por um bocal do Create, que derrama líquido no item do suporte: `CBD` / ` A `, com chave de boca, tanque, chave de fenda e placa de borracha (`K:create/recipes.js:302-311`). O tanque é `ADA` / `BCB` / `AEA`: quatro pinos e duas chapas de cobre, uma vidraça, chave de fenda e chave de boca (`:249-259`).

O **extrator** de cola do pack pede eletricidade. O a vapor não serve: as máquinas a vapor simples não têm saída de líquido (`GT:api/machine/steam/SimpleSteamMachine.java`). Por isso a primeira cola é a da prensa.

## 4. O que isto pede do mod

1. [x] A cinza que sobra na fogueira.
2. [x] O modo de vácuo da prensa. A peça sai do suporte e vai para a bacia, como na borracha, mas sem calor (`VacuumChamberBlockEntity.java`, `matchAssemblyRecipe`).
3. [x] A mesa de artesão, com a madeira tratada e o parafuso de bronze. Os moldes de chapa e de bola voltaram à receita do pack.
4. [x] A cola, a bomba e o bocal. Seção 6.
5. [x] O papel: lixívia, polpa, secagem e raspagem. Seção 7.
6. [x] O veio de cobaltita, o de mica e o latão-cobalto. Seção 8.

O motor e o cano enorme não dependiam de nada disso. O motor também aceita hastes de aço e aço magnético (`ComponentRecipes.java:29-32`), que pede uma máquina elétrica e ficou para depois.

## 5. As regras da mesa de artesão

Lidas em 28/12/2026 no Core-Modern (`a6ae9488`), em `ArtisanTableBlockEntity.java`, `ArtisanTableContainer.java`, `ArtisanPattern.java` e `ArtisanType.java`.

- **Cinco espaços:** dois de material, com pilha de 64, dois de ferramenta, com uma peça cada, e o do resultado. Não importa a ordem dos materiais nem a das ferramentas.
- **A grade se abre sozinha** quando os dois materiais e as duas ferramentas batem com um tipo, já com a quantidade pedida. Para a placa de resina: uma placa, oito fios de cobre, chave de fenda e alicate.
- **A grade é de 6 por 6 e começa cheia.** Cada clique tira uma célula, e não há como devolver. O desenho vale em qualquer posição e espelhado.
- **Com a grade aberta, nada entra** nos espaços de material e de ferramenta, mas tudo sai. Tirar algo que o tipo pede apaga o desenho.
- **O material só é gasto ao pegar o resultado.** Nessa hora cada ferramenta perde um uso. Se ainda houver material, a grade recomeça cheia.
- **O desenho fica no bloco,** e não na tela: fechar e abrir de novo não o apaga.

A diferença para o lascamento, que o mod já tem, está em quem guarda o desenho e em quando o material é gasto. O molde de chapa e o de bola usam a mesma mesa, com martelo e maço.

**No mod:** as mesmas regras, com uma diferença. O resultado não é um item em um espaço, e sim um botão, que põe a peça na mochila. Assim quebrar a mesa com um desenho pronto não devolve a peça junto com os materiais. Ficaram de fora os moldes de extrusão, os outros moldes de fundição, as placas de quatro em quatro, a placa fenólica e as lentes, porque nada do que existe os usa. O maço é o de madeira, com 128 usos (`GT:common/data/materials/UnknownCompositionMaterials.java:474`).

## 6. As regras da cola, da bomba e do bocal

- **Cola na prensa:** receita de vácuo aquecida, na bacia, com tempo 400 (o pack multiplica por 4, em `kubejs/startup_scripts/vintage_improvements/constants.js:4`). Na manivela são 241 ticks, fora a descida.
- **Bomba:** Create 6.0.8, com o nível de aço do Greate. Gasta 1 de força por rotação (`defaultconfigs/greate-server.toml:54`) e leva metade da velocidade em mB por tick. Na manivela, a 32 rotações, são 16 mB por tick. A chave de boca a vira.
- **Bocal:** 1000 mB, dois blocos acima do suporte. Cada peça leva 20 ticks, e o líquido só sai quando faltam 5 (`SpoutBlockEntity.java`). Não gasta força.
- **Simplificado no mod:** ainda não há canos no chão. A bomba encosta nos dois tanques. O bocal só aceita cola, porque é a única receita dele aqui.

## 7. As regras do papel

- **Lixívia e polpa:** receitas de panela, de até cinco itens iguais. A polpa gasta 300 mB por pó, e três pós de uma vez, 900.
- **Bigorna:** `tfg:anvil/soaked_unrefined_paper`, nível 0, três batidas. Não é metal, então se bate fria, até na bigorna de pedra.
- **Esteira:** Firmalife. 12 000 ticks ao ar livre, o dobro sob um teto. A chuva zera o tempo, conferida a cada 60 ticks. O pack a faz com três algas do TerraFirmaCraft; aqui, com a do jogo base.
- **Raspagem:** TerraFirmaCraft. A folha abre sobre uma tora e tem 16 pontos, de 4 por 4. Cada clique com a faca raspa o ponto mirado e gasta um uso.

## 8. O latão-cobalto

| Minério | Pequeno | Pobre | Normal | Rico | Dá |
| --- | ---: | ---: | ---: | ---: | --- |
| Cobaltita (85%) | 16 | 19 | 30 | 40 | cobalto |
| Mica (40%) | 16 | 9 | 13 | 18 | silicato de alumínio |

Em mB, pela conta de `kubejs/startup_scripts/tfc/constants.js:312-316` e pelas porcentagens de `tfg/materials/material_modification.tfc.js:67-75`. O silicato também sai de cianita, espodumênio, polucita, lápis-lazúli e outros, que o mod ainda não tem.

| Metal | Forja | Solda | Derrete | Nível |
| --- | ---: | ---: | ---: | ---: |
| Cobalto | 897 | 1196 | 1495 | 3 |
| Silicato de alumínio | 1540 | 1540 | 1540 | 1 |
| Latão-cobalto | 636 | 848 | 1060 | 3 |

- **Veios:** os dois são de superfície, um em cada 120 pedaços de mapa, com densidade 0,1 e entre 5 e 20 blocos de fundo. O de cobaltita tem raio 15; o de mica, 10 (`surface_cobaltite.json` e `surface_mica.json`).
- **Picareta:** a cobaltita sai com qualquer uma; a mica pede a de pedra.
- **No cadinho:** sete lingotes de latão, um de cobalto e um de silicato dão nove, e cabem de uma vez. O cobalto e o silicato só derretem com o fole.
- **Para dois rotores:** 16 lingotes nas oito chapas, 1 nos parafusos e 1 nos anéis, isto é, 18 lingotes ou duas fornadas do cadinho.
- **Na bigorna, nível 3:** um lingote dá oito parafusos ou quatro anéis (`K:tfg/ores_and_materials/recipes.material_tag_prefixes.js:357-372`).

## 9. O vidro sem fornalha

O bocal pede uma vidraça, e o pack tira a fornalha do caminho. O vidro sai assim:

| Passo | Receita | Fonte |
| --- | --- | --- |
| Cal | pó de fundente a 840 °C dá 1 | TFC, `recipes/heating/lime.json` |
| Barrilha | alga seca a 500 °C dá 3 | TFC, `recipes/heating/soda_ash_from_kelp.json` e `soda_ash_from_seaweed.json` |
| Mistura de vidro de sílica | 4 areias, 1 barrilha e 1 cal dão 4 | TFC, `recipes/crafting/silica_glass_batch.json` |
| Molde de bloco | molde vazio na mesa de artesão, com a grade inteira apagada | `K:tfg/primitive/recipes.artisan_table.js:116` |
| Bloco de vidro | 1 mistura e o molde, que fica: 240 ticks a 16 EU por tick | `K:tfg/ores_and_materials/recipes.quartzes.js:153-158` |
| Vidraça | 1 vidro e a serra dão 2 | GregTech, `data/recipe/configurable/RecipeAddition.java:1337` |

- **Alga:** o pack usa as do TerraFirmaCraft. Aqui vale a do jogo base, fresca ou seca, com o mesmo rendimento.
- **Areia:** a de sílica do TerraFirmaCraft é a branca. Aqui vale a areia comum.
- **Onde se aquece:** no cadinho ou no vaso, sobre a forja.
