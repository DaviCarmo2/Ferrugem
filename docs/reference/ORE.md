# Do minério ao metal: triturar e lavar

Lido do código do TerraFirmaGreg Modern (`61f5a474`) em 28/12/2026, sem jogar o pack. `K:` é `kubejs/server_scripts/tfg/ores_and_materials/`.

O bruto derretido direto é o pior negócio. Uma volta na mó e um banho de água quase triplicam o metal, e os dois já existem na idade do cobre.

| Forma | Rende | De onde sai |
| --- | ---: | --- |
| Pedrinha da superfície | 16 mB | do chão |
| Bruto pobre, normal e rico | 24, 36 e 48 | do bloco |
| Triturado | 80 | mó: um do normal, dois do rico |
| Lavado | 100 | água: o triturado atirado nela, ou posto no barril aberto, que gasta 10 mB por um |
| Punhado de pó | 36 | mó: dois do pobre, um da pedrinha |
| Pó | 144 | quatro punhados na bancada |

Assim, a pedrinha passa de 16 para 36 mB, um minério pobre, de 24 para 72, um normal, de 36 para 100, e um rico, de 48 para 200.

- Na mó: `K:recipes.material_ores.js:25` (pedrinha), `:152-163` (pobre), `:230` (normal) e `:299` (rico).
- Triturado e lavado: `:369-392` e `:430-433`. Punhado e pó: `K:recipes.material_tag_prefixes.js:9-22`.
- **Metal na conta:** esfalerita e os três de ferro têm 90 em cem, cobaltita, 85, e mica, 40. O resultado se arredonda como em `kubejs/startup_scripts/tfc/constants.js:320-324`: um número par fica, e qualquer outro perde um depois de arredondado.
- **Mica dá em dobro:** dois triturados do normal, quatro do rico e um do pobre, porque o GregTech a declara com `ore(2, 1)`. A cassiterita também vinha assim, e o pack a volta para um (`material_modification.ores.js:45`).
- **Calor:** todas têm a capacidade do lingote, 1,429, menos o punhado, com metade (`K:../../gregtech/data.js:36-76`).

## Com eletricidade

- **Triturador.** O de baixa tensão só entrega a primeira saída de cada receita (`GTMachines.java:238-242` e `RecipeHelper.doTrim`, no GregTech CEu Modern). Do normal e do rico ele tira o mesmo que a mó, e do pobre, um triturado em metade das vezes. A vantagem é não girar a mó.
- **Forno elétrico.** O normal, o triturado, o lavado e o pó dão um lingote inteiro, 144 mB, e o rico, dois. É o fim da conta em mB para quem tem energia. Ver [FACTORY.md](FACTORY.md#7-a-oficina).

## A lavadora e as centrífugas

Lido em 31/12/2026. `GT` é o GregTech CEu Modern 7.5.3, em `src/main/java/com/gregtechceu/gtceu`. Onde o pack muda a receita, vale a do pack, em `K:recipes.material_ores.js`.

| Máquina | Entra | Sai sempre | Em parte das vezes | Ticks | EU por tick |
| --- | --- | --- | --- | ---: | ---: |
| Lavadora, circuito 1 | triturado e 100 mB de água | lavado e pó de pedra | o primeiro, 33,33% | 40 | 15 |
| Lavadora, circuito 2 | triturado, pó impuro ou pó puro, e 100 mB de água | lavado ou pó limpo | nada | 8 | 4 |
| Triturador | triturado | pó impuro | | 20 | 2 |
| Triturador | lavado | pó puro | | 20 | 15 |
| Triturador | refinado | pó limpo | | 20 | 15 |
| Centrífuga | pó impuro | pó limpo | o primeiro, 1/9 | 4 × massa | 24 |
| Centrífuga | pó puro | pó limpo | o segundo, 1/9 | 100 | 5 |
| Centrífuga térmica | triturado | refinado e pó de pedra | o segundo, 1/3 | 400 | 30 |
| Centrífuga térmica | lavado | refinado | o segundo, 1/3 | 400 | 30 |

- Lavadora, circuito 1, e triturador: `K:recipes.material_ores.js:327-352`, `:409-425` e `:450-464`. O resto: `GT:data/recipe/generated/OreRecipeHandler.java`.
- O pó impuro e o puro também se limpam na água do mundo e no barril, com 10 mB, sem separar nada (`K:` `:502-506` e `:567-571`).
- **Ao derreter:** o pó impuro rende 100 mB, o refinado, 110, e o puro, 120, na mesma conta das outras formas.

O que cada minério solta (`GT:common/data/materials/MaterialFlagAddition.java`):

| Minério | O primeiro | O segundo |
| --- | --- | --- |
| Cobre nativo | cobalto | ouro |
| Bismutinita | ela mesma | ela mesma |
| Esfalerita | granada amarela | **gálio** |
| Hematita | magnetita | cálcio |
| Limonita | níquel | goethita |
| Magnetita | ferro | ouro |
| Garnierita | ferro | níquel |
| Ouro nativo | cobre | níquel |
| Prata nativa | chumbo | enxofre |
| Cassiterita | estanho | bismuto |
| Cobaltita | enxofre | cobalto |
| Mica | potássio | alumínio |
| Terra de pisão | alumínio | silício |

A bismutinita solta ela mesma porque o pack cria a propriedade dela sem dizer o que sai (`startup_scripts/tfg/materials/material_modification.ores.js:9`), e o GregTech usa o próprio material no lugar.

**As máquinas:** `GT:data/recipe/misc/MetaTileEntityLoader.java:806-813`. A resistência da térmica, em baixa tensão, é fio quádruplo de cobre (`GTCraftingComponents.java:589-591`).

## Do realgar ao diodo

- **O arsênio** sai do realgar, que a centrífuga separa em arsênio e enxofre: dois pós dão um de cada, em 159 ticks a 30 EU (`DecompositionRecipeHandler.java`). A cobaltita também tem arsênio, mas pede 60 EU por tick, que já é média tensão.
- **O veio** `high_realgar` é um disco de 12 blocos para cima e para baixo, nas colinas (`#tfg:earth/is_hill`), 1 em 70. De cada 71 blocos dele, 10 são de realgar; o resto é calcopirita e zeolita, que ainda não existem aqui. A parte de cima é duas vezes e meia mais rica (`DiscVeinFeature.java`).
- **Arseneto de gálio:** um pó de cada dá dois, no misturador, circuito 1, 200 ticks a 7 EU (`MixerRecipes.java:172-177`).
- **Vidro derretido:** 144 mB de um pó de vidro, em 20 ticks a 30 EU, ou de uma massa de vidro, em 50 ticks a 2 EU (`RecyclingRecipes.java:159-186` e `K:recipes.quartzes.js:115-119`).
- **Diodo:** quatro fios finos de cobre, um punhado de arseneto de gálio e 144 mB de vidro derretido, na montadora, 400 ticks a 30 EU (`CircuitRecipes.java:459-464`).
- **Alumínio em pó:** o da mica e o da terra de pisão derretem no alto-forno elétrico, a 1700 K, 884 ticks a 120 EU (`MaterialRecipeHandler.java`, `processEBFRecipe`). As duas portas de baixa tensão dão 128, menos a perda do fio: só com o duplo de cuproníquel chegam os 120.

## Sinais nas cavernas

Todos os veios do pack deixam sinais também no chão das cavernas: 200 tentativas por coluna, uma em 40 vinga. A altura é a do mundo mesmo nos veios que seguem a superfície (`VeinFeature.java`, `minY` sem a projeção), e por isso o sinal de um veio raso aparece perto de y −20 a 25, bem embaixo dele.

## O que falta

- **As saídas de mais:** a centrífuga do pack tem seis, e a daqui, três. Nenhuma receita de agora pede mais.
- **Água destilada** na lavadora: metade da água e metade do tempo.
- **O que o triturador solta por sorte:** 14% do primeiro subproduto junto do pó impuro, o terceiro junto do refinado, e triturados a mais do minério bruto. Tudo isso sai da segunda saída em diante, que o de baixa tensão não entrega.
- **Banho químico, peneira e separador magnético.**
- **O martelo de forja** faz os mesmos pós que o triturador, em 10 ticks a 16 EU. Aqui, só o da terra de pisão.
