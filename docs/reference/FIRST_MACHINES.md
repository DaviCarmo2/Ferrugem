# Turbina e trefila: o que falta para montá-las

Lista feita em 28/12/2026, depois da primeira carcaça. Números lidos do código-fonte do pack, não medidos no jogo original. Nada daqui está no mod ainda.

Siglas dos caminhos: `K:` é `kubejs/server_scripts/` do Modpack-Modern, ramo dev (`61f5a474`). `GT:` é `java/com/gregtechceu/gtceu/` do GregTech-Modern v7.5.3-1.20.1 (`91a79b8a`).

## 1. As duas receitas

| Máquina | Peças |
| --- | --- |
| Trefila | 4 motores, 2 cabos de estanho, 2 circuitos, 1 carcaça |
| Turbina | 2 motores, 1 circuito, 1 carcaça, 2 rotores de latão-cobalto, 2 canos enormes de aço, 1 cabo de estanho |

Carcaça e cabo já se fazem. Faltam quatro peças: motor, circuito, rotor e cano enorme.

## 2. As peças, da mais simples à mais longa

| Peça | Receita | O que é novo | Fonte |
| --- | --- | --- | --- |
| Cano enorme de aço | seis chapas duplas de aço, a chave de boca e o martelo | nada | `GT:data/recipe/generated/PipeRecipeHandler.java:273` |
| Motor | 2 cabos de estanho, 4 fios de cobre, 2 hastes de ferro e 1 haste magnética | ferro magnético: um lingote de ferro com 8 redstones. Falta conferir como ele vira haste antes da eletricidade | `GT:data/recipe/misc/ComponentRecipes.java:29-36`, `K:gregtech/recipes.js:637` |
| Rotor de latão-cobalto | 4 chapas, 1 parafuso e 1 anel dele, com martelo, lima e chave de fenda | cobalto, silicato de alumínio e o anel | `GT:data/recipe/generated/PartsRecipeHandler.java:447` |
| Circuito | placa impressa, 2 resistores, 2 válvulas a vácuo, 1 válvula eletrônica, 50 mB de cola e 1 chapa de aço, no braço mecânico | quase tudo | `K:tfg/machines/recipes.components.js:97-107` |

O **latão-cobalto** sai do cadinho: latão 74 a 81%, cobalto e silicato de alumínio 8 a 14% cada (`K:tfc/recipes.metals.js:43-47`). O cobalto vem de um veio de cobaltita na superfície (`kubejs/data/tfg/worldgen/configured_feature/earth/vein/surface_cobaltite.json`).

## 3. O circuito, por dentro

| Parte | Como | Fonte |
| --- | --- | --- |
| Resina pegajosa | 1 cinza de madeira e 1000 mB de látex ou de resina de conífera na panela, 1200 ticks a 300 °C | `K:tfg/primitive/recipes.rubber.js:82-90` |
| Placa de resina | três placas de madeira e seis resinas dão 3 | `GT:data/recipe/misc/CircuitRecipes.java:770` |
| Placa impressa | a de resina, entalhada na mesa de artesão em uma grade de 6 por 6 | `K:tfg/primitive/recipes.artisan_table.js:569-581` |
| Mesa de artesão | `CBC` / `AAA` / `B B`: três chapas duplas de ferro forjado, três madeiras tratadas e dois parafusos de bronze | mesmo arquivo, `:15-23` |
| 2 resistores | 3 papéis, 2 resinas, 2 fios de cobre e 1 pó de carvão | `GT:data/recipe/misc/CircuitRecipes.java:358-377` |
| Papel | serragem fervida em lixívia, batida três vezes na bigorna e seca, ou tiras de papiro | `K:tfg/primitive/recipes.paper.js` |
| Válvula a vácuo | sobre a placa de resina, o braço aplica um pino de aço, dois fios de cobre e um tubo de vidro; depois a prensa puxa o ar por 80 | `K:tfg/machines/recipes.components.js:77-85` |
| Cola líquida | a resina pegajosa em um extrator, 200 ticks a 5 EU/t, dá 100 mB | `K:tfg/primitive/recipes.glue_and_chipboard.js:12-16` |

A cola entra por um bocal do Create, que derrama líquido no item do suporte. O extrator pode ser o de vapor, a conferir.

## 4. O que isto pede do mod

1. A cinza que sobra na fogueira.
2. O modo de vácuo da prensa, sobre o suporte em vez da bacia.
3. A mesa de artesão. Com ela, os moldes de chapa e de bola voltam à receita do pack.
4. O extrator a vapor e o bocal.
5. O papel: lixívia e secagem.
6. O veio de cobaltita e o silicato de alumínio.

O motor e o cano enorme não dependem de nada disso, e são o melhor começo.
