# Turbina e trefila: o que falta para montá-las

Lista feita em 28/12/2026, depois da primeira carcaça. Números lidos do código-fonte do pack, não medidos no jogo original. Já estão no mod: motor, cano enorme, cinza, resina pegajosa, placa de resina e válvula a vácuo.

Siglas dos caminhos: `K:` é `kubejs/server_scripts/` do Modpack-Modern, ramo dev (`61f5a474`). `GT:` é `java/com/gregtechceu/gtceu/` do GregTech-Modern v7.5.3-1.20.1 (`91a79b8a`).

## 1. As duas receitas

| Máquina | Peças |
| --- | --- |
| Trefila | 4 motores, 2 cabos de estanho, 2 circuitos, 1 carcaça |
| Turbina | 2 motores, 1 circuito, 1 carcaça, 2 rotores de latão-cobalto, 2 canos enormes de aço, 1 cabo de estanho |

Carcaça, cabo, motor e cano enorme já se fazem. Faltam duas peças: o circuito e o rotor.

## 2. As peças, da mais simples à mais longa

| Peça | Receita | O que é novo | Fonte |
| --- | --- | --- | --- |
| Cano enorme de aço | seis chapas duplas de aço, a chave de boca e o martelo | nada | `GT:data/recipe/generated/PipeRecipeHandler.java:273` |
| Motor | 2 cabos de estanho, 4 fios de cobre, 2 hastes de ferro e 1 haste magnética | haste magnética: uma haste de ferro com 4 redstones, sem forma | `GT:data/recipe/misc/ComponentRecipes.java:33-36`, `CraftingRecipeLoader.java:117` |
| Rotor de latão-cobalto | 4 chapas, 1 parafuso e 1 anel dele, com martelo, lima e chave de fenda | cobalto, silicato de alumínio e o anel | `GT:data/recipe/generated/PartsRecipeHandler.java:447` |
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
| 2 resistores | `SPS` / `WCW` / ` P `: 3 papéis, 2 resinas, 2 fios de cobre e 1 pó de carvão, mineral ou vegetal | `GT:data/recipe/misc/CircuitRecipes.java:358-385` |
| Papel | 1 pó de madeira dura e 300 mB de lixívia na panela, 600 ticks a 300 °C; três pancadas na bigorna; secagem | `K:tfg/primitive/recipes.paper.js:139-160` |
| Válvula a vácuo | sobre a placa de resina, o braço aplica um pino de aço, dois fios de cobre e um tubo de vidro; depois a prensa puxa o ar por 80 | `K:tfg/machines/recipes.components.js:77-85` |
| Cola líquida | a resina pegajosa em um extrator, 200 ticks a 5 EU/t, dá 100 mB | `K:tfg/primitive/recipes.glue_and_chipboard.js:12-16` |

A cola entra por um bocal do Create, que derrama líquido no item do suporte: `CBD` / ` A `, com chave de boca, tanque, chave de fenda e placa de borracha (`K:create/recipes.js:302-311`). O extrator pode ser o de vapor. O de alta pressão pede o de bronze, cinco canos de estanho, uma chapa de aço e duas de ferro forjado (`GT:data/recipe/misc/MetaTileEntityLoader.java:484-493`).

## 4. O que isto pede do mod

1. [x] A cinza que sobra na fogueira.
2. [x] O modo de vácuo da prensa. A peça sai do suporte e vai para a bacia, como na borracha, mas sem calor (`VacuumChamberBlockEntity.java`, `matchAssemblyRecipe`).
3. [ ] A mesa de artesão. Só faltam a madeira tratada, que sai de tábuas e breu, e o parafuso de bronze. Com ela, os moldes de chapa e de bola voltam à receita do pack.
4. [ ] O extrator a vapor e o bocal.
5. [ ] O papel: lixívia e secagem.
6. [ ] O veio de cobaltita e o silicato de alumínio.

O motor e o cano enorme não dependiam de nada disso, e já estão no mod. O motor também aceita hastes de aço e aço magnético (`ComponentRecipes.java:29-32`), que pede uma máquina elétrica e ficou para depois.

## 5. As regras da mesa de artesão

Lidas em 28/12/2026 no Core-Modern (`a6ae9488`), em `ArtisanTableBlockEntity.java`, `ArtisanTableContainer.java`, `ArtisanPattern.java` e `ArtisanType.java`. Nada disto está no mod.

- **Cinco espaços:** dois de material, com pilha de 64, dois de ferramenta, com uma peça cada, e o do resultado. Não importa a ordem dos materiais nem a das ferramentas.
- **A grade se abre sozinha** quando os dois materiais e as duas ferramentas batem com um tipo, já com a quantidade pedida. Para a placa de resina: uma placa, oito fios de cobre, chave de fenda e alicate.
- **A grade é de 6 por 6 e começa cheia.** Cada clique tira uma célula, e não há como devolver. O desenho vale em qualquer posição e espelhado.
- **Com a grade aberta, nada entra** nos espaços de material e de ferramenta, mas tudo sai. Tirar algo que o tipo pede apaga o desenho.
- **O material só é gasto ao pegar o resultado.** Nessa hora cada ferramenta perde um uso. Se ainda houver material, a grade recomeça cheia.
- **O desenho fica no bloco,** e não na tela: fechar e abrir de novo não o apaga.

A diferença para o lascamento, que o mod já tem, está em quem guarda o desenho e em quando o material é gasto. O molde de placa e o de bola usam a mesma mesa, com martelo e maço ou com alicate e lima.
