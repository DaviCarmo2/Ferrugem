# Aço: argila refratária, cadinho e alto-forno

Números lidos do código-fonte do pack, não medidos no jogo original.

Siglas dos caminhos: `J:` e `D:` são `java/net/dries007/tfc/` e `resources/data/tfc/` do Core-Modern 0.9.38 (`a6ae9488`). `K:` é `kubejs/` do Modpack-Modern, ramo dev (`61f5a474`). `OM:` é `K:server_scripts/tfg/ores_and_materials/`. `GT:` é `java/com/gregtechceu/gtceu/` do GregTech-Modern (`91a79b8a`). `TFC.js` é `K:startup_scripts/tfg/materials/material_modification.tfc.js`.

## 1. O caminho em uma linha

Caulim e grafite → argila refratária → cadinho → **alto-forno** (com oito chapas duplas de ferro forjado, tijolo refratário e ventaneira) → ferro-gusa → três batidas → aço de alto carbono → três batidas → aço.

São três partes, nesta ordem de dependência:

| Parte | O que traz | Do que depende |
| --- | --- | --- |
| A | Caulim, grafite, mó, argila refratária e cadinho | Cerâmica e forja, já feitas |
| B | Argamassa, tijolo refratário, forno de coque e coque | A, e barril |
| C | Ventaneira, alto-forno, ferro-gusa, aço, bigorna e ferramentas | A, B e ferro forjado |

## 2. Caulim

- **No mundo:** disco de raio 18 e altura 6, de y 75 a 110, em um a cada 40 pedaços de mapa, com densidade 1. O terço de cima é vermelho, o do meio rosa e o de baixo branco. Troca terra, cascalho e pedra. Só em planaltos, terras altas e montanhas velhas (`D:worldgen/configured_feature/vein/kaolin*.json`; `D:tags/worldgen/biome/kaolin_clay_spawns_in.json`).
- **Sinal:** o lírio-de-sangue, raridade 10 e espalhamento 5 (mesmo arquivo).
- Dureza 4, 4,5 e 5, de pá (`J:common/blocks/TFCBlocks.java:131-133`). Cada bloco dá de 1 a 4 argilas de caulim (`D:loot_tables/blocks/white_kaolin_clay.json`).
- **Pó de caulinita:** a argila de caulim a 500 °C vira pó em **20%** das vezes; no resto, some. Capacidade 2 (`D:recipes/heating/kaolin_clay.json`). O bloco de quatro argilas dá um pó em 80% das vezes, com capacidade 3 (`K:server_scripts/tfc/recipes.js:117-120`). O rendimento é o mesmo; muda quanto cabe no fogo.
- Em uma pilha, a sorte é tirada item por item (`J:common/recipes/HeatingRecipe.java:131-164`). Por isso o vaso pequeno serve: são até 64 argilas de uma vez.

## 3. Grafite

- **No mundo:** disco de raio 16 e altura 6, de y −64 a −16, em um a cada 80 pedaços de mapa, com densidade 0,4, em rocha ígnea ou metamórfica. De cada 21 blocos, 14 são de grafite, 4 de carvão, 2 de diamante e 1 de minério bruto (`K:data/tfg/worldgen/configured_feature/earth/vein/deep_graphite.json`).
- **Pó:** grafite bruto → mó → triturado (`OM:recipes.material_ores.js:230`) → pó impuro → lavar → pó → mó → **4 pós finos** (`OM:recipes.material_tag_prefixes.js:73`). No TerraFirmaCraft original a mó tira 4 pós direto do minério.

## 4. A mó

`J:common/blockentities/QuernBlockEntity.java` e `J:common/blocks/devices/QuernBlock.java`

- Três espaços: a pedra de mão, a entrada, de até 64 itens, e a saída.
- Cada volta leva **90 ticks** e mói um item (47, 236). Gasta 1 da pedra de mão (90-91), que dura 250 (`J:common/items/TFCItems.java:217`).
- A saída junta no espaço dela, e o que não couber cai (337-342).
- Não tem tela. Vale onde se clica: com item na mão, ele entra; na manivela ou na pedra, gira; na base, sai o que está pronto; agachado na pedra, ela sai (60-90, 150-168).
- Funil enche pelos lados e esvazia por baixo (148-153).
- Dureza 0,5 (`J:common/blocks/TFCBlocks.java:367`).
- Pedra de mão: um graveto sobre três pedras. Mó: três pedras lisas sobre três pedras (`D:recipes/crafting/handstone.json`, `quern.json`).

## 5. Argila refratária

- Quatro pós de caulinita, quatro de grafite e uma bola de argila dão **uma** argila refratária (`D:recipes/crafting/fire_clay.json`).
- Ela se molda como a argila comum: cinco na mão, gastas só quando a peça sai (`D:tfc/knapping_types/fire_clay.json`).

| Peça | Sai | Desenho |
| --- | --- | --- |
| Cadinho cru | 1 | `X   X` quatro vezes e `XXXXX` |
| Tijolo refratário cru | 3 | `XXXXX`, vazio, `XXXXX`, vazio, `XXXXX` |
| Molde refratário cru | 2 | `XXXX`, `X  X` três vezes, `XXXX` |

- Queimam a 1399 °C, como a cerâmica. O molde refratário quebra em 1% das vezes, contra 10% do comum (`K:server_scripts/tfc/recipes.metals.js:182`).

**O custo de um cadinho:** 20 pós de caulinita, que pedem em média 100 argilas de caulim, 20 pós de grafite, que saem de 5 grafites brutos, e 5 bolas de argila.

## 6. O cadinho

`J:common/blockentities/CrucibleBlockEntity.java`

- Guarda **4608 mB**, 32 lingotes, de qualquer mistura de metais (`defaultconfigs/tfc-server.toml:166-181`).
- Nove espaços de entrada, de um item cada, e um de saída, para um molde ou vaso (250).
- **Calor:** a forja ou a fogueira de baixo entrega a temperatura dela na hora, se for a maior das duas (441-452). Sem isso, ele perde 1 °C por tick.
- **Itens:** esquentam com força `2 + 0,0025 × temperatura` (101). Pela fórmula de `HeatCapability.addTemp`, o ganho por tick é `(1,5 + 0,0025 T) / capacidade`. Cada um derrete no ponto do metal dele e entra na mistura.
- **Moldes e vasos na entrada:** se estiverem derretidos, escorrem 1 mB a cada 4 ticks, ou a cada tick com shift.
- **Saída:** com a mistura acima do ponto de fusão, enche 1 mB por tick o molde da saída (154-166).
- Quebrado, vira item com tudo dentro (`J:common/blocks/devices/CrucibleBlock.java:69`). Dureza 3 (`J:common/blocks/TFCBlocks.java:379`).
- A forja aceita o cadinho no lugar do ar em cima dela (`D:tags/blocks/forge_invisible_whitelist.json`).
- Fluidos entram por cima e saem pelos lados.

## 7. O alto-forno

`J:common/blocks/devices/BlastFurnaceBlock.java` e `J:common/blockentities/BlastFurnaceBlockEntity.java`; limites em `defaultconfigs/tfc-server.toml:269-288`

- **Receita:** oito chapas duplas de ferro forjado em volta de um cadinho (`K:server_scripts/tfc/recipes.js:17-24`). São 32 lingotes.
- **Estrutura:** o bloco fica embaixo. Acima dele sobe a chaminé, de um a **cinco** andares de ar ou de coluna derretida. Em cada andar, os quatro lados são tijolo refratário, e cada tijolo leva por fora chapas de nível 3 ou mais, 12 por andar. O pack aceita também o tijolo refratário isolado, sem chapas (`K:server_scripts/tfcbetterbf/recipes.js:18-28`).
- **Capacidade:** por andar, 4 metais, 4 fundentes e 4 carvões. O tanque leva 10 000 mB.
- **Carga:** os itens jogados na chaminé entram a cada 20 ticks. Metal e fundente entram **em pares**; o combustível, à parte (554-650). Metal é tudo o que derrete em ferro fundido.
- **Combustível:** só **coque** (`K:server_scripts/tfc/tags.js:225-230`): 1415 °C e 4400 ticks (`K:server_scripts/tfc/data.js:52`). Queima quatro vezes mais rápido, e oito com fole.
- **Fole:** 200 ticks de ar por sopro, até 600. Só entra com uma **ventaneira** no lugar. Ela gasta 1 a cada 20 ticks de ar, acima de 400 °C (125-131).
- **Fusão:** cada metal esquenta sozinho e, ao derreter, some junto com o fundente dele. Cada mB de ferro vira 1 mB de **ferro-gusa** (`K:server_scripts/tfc/recipes.metals.js:302-303`).
- **Saída:** 1 mB por tick para o que estiver embaixo, em geral um cadinho, que recebe também o calor (200-215).
- **Quebrado:** a carga cai em cima dele e a coluna some.
- A tela tem dois medidores, de metal e de combustível, um termômetro, o tanque e o espaço da ventaneira.

A coluna derretida é a mesma da forja de lupas: quatro camadas a cada oito itens, no mínimo uma (`J:common/blocks/MoltenBlock.java:48-79`).

O ponto de fusão do ferro fundido, 1535 °C, fica acima dos 1415 °C do coque. **Sem fole, nada derrete.**

## 8. Os metais

| Metal | Forja | Solda | Fusão | Nível |
| --- | --- | --- | --- | --- |
| Ferro-gusa | 921 | 1228 | 1535 | 3 |
| Aço de alto carbono | 924 | 1232 | 1540 | 3 |
| Aço | 924 | 1232 | 1540 | 4 |

Capacidade térmica de 0,00857 por mB nos três (`TFC.js:20`). O pack não redefine o ferro-gusa nem o alto carbono, então valem os números do TerraFirmaCraft (`D:tfc/item_heats/metal/pig_iron_ingot.json`): o lingote deles pesa 2,857, o dobro do de aço, que segue a conta do pack, de 1,429. A chapa dupla pesa 5,75 (`K:server_scripts/gregtech/data.js:49`), e a ventaneira, 11,429 (`D:tfc/item_heats/metal/copper_tuyere.json`).

O molde de lingote leva ferro-gusa e aço, mas não o aço de alto carbono (`K:server_scripts/tfc/tags.js:713`).

- Ferro-gusa → aço de alto carbono: três batidas, bigorna de nível 3 (`D:recipes/anvil/high_carbon_steel_ingot.json`).
- Aço de alto carbono → aço: três batidas, nível 3 (`K:server_scripts/tfc/recipes.metals.js:278-280`).
- Chapa e cabeças de aço: nível 4. Solda de aço: nível 3 (`D:recipes/anvil/steel_*.json`).
- Bigorna de aço: sete lingotes duplos, `XXX / X / XXX`, nível 4 (`D:recipes/crafting/metal/anvil/steel.json`).
- Ferramentas de aço: velocidade 5, dano 3,75, 512 × 5 = **2560** usos e nível 3 (`K:startup_scripts/tfg/materials/material_modification.tools.js:227,279`).
- Ventaneira: chapa dupla de cobre, dobrar por último e dobrar em penúltimo, nível 1, com bônus de forja (`K:server_scripts/tfc/recipes.material_tfc.js:86-89`). Derrete em 288 mB. A de cobre dura 600; a de ferro forjado, 2200; a de aço, 3300 (`J:common/TFCTiers.java:30-38`).

O metal seguinte é o aço preto: aço fraco soldado com ferro-gusa, em bigorna de nível 4.

## 9. Argamassa, tijolo e coque

### O barril

- **Serra:** um lingote, com bater e bater na penúltima; cabeça e graveto dão a ferramenta (`D:recipes/anvil/copper_saw_blade.json`, `K:server_scripts/tfg/ores_and_materials/recipes.material_tfc.js:233-236`). Também sai de um molde de cerâmica.
- **Ripas:** tora e serra dão oito; tábua e serra, quatro (`D:recipes/crafting/wood/oak_lumber_log.json`).
- **Barril:** sete ripas em U (`D:recipes/crafting/wood/oak_barrel.json`). Leva 10 000 mB (`defaultconfigs/tfc-server.toml:221`).
- Agachar de mão vazia fecha e abre. Fechado, a receita conta o tempo; aberto, só valem as que saem na hora (`J:common/blockentities/BarrelBlockEntity.java:102-160`).
- Uma receita gasta o múltiplo que o líquido e os itens permitem. Se sai outro líquido, o que sobra do primeiro se perde (`J:common/recipes/BarrelRecipe.java:58-140`).
- Aberto e em pé, engole o que cai dentro a cada 20 ticks e enche 1 mB a cada 4 ticks de chuva (167-178).

| Receita | Entra | Sai | Tempo |
| --- | --- | --- | --- |
| Água de cal | 1 fundente e 500 mB de água | 500 mB | na hora, aberto |
| Argamassa | 1 areia e 100 mB de água de cal | 16 | 8000 ticks, fechado |
| Argamassa de pó de pedra | 1 pó e 25 mB de água de cal | 1 | 8000 ticks, fechado |

As duas primeiras são do TerraFirmaCraft (`D:recipes/barrel/limewater.json` e `mortar.json`), e a última é do pack (`K:server_scripts/tfc/recipes.js:166-169`).

### O tijolo

- **Bloco de tijolo refratário:** cinco tijolos e quatro argamassas dão dois blocos (`D:recipes/crafting/fire_bricks.json`).
- **Forma de tijolo:** quatro tábuas e uma serra dão a forma vazia (`K:server_scripts/tfg/primitive/recipes.wood.js:64-70`); a faca a recorta (`GT:data/recipe/misc/CraftingRecipeLoader.java:81`). Ela não se gasta. Com ela, cinco argilas refratárias dão três tijolos crus sem lascar (`K:server_scripts/tfg/primitive/recipes.clay.js:111`).
- **Tijolo de coque:** três bolas de argila, cinco areias e a forma dão **uma** argila de coque prensada, que queima a 1399 °C (`K:server_scripts/tfg/primitive/recipes.clay.js:163-176`).
- **Bloco de tijolo de coque:** quatro tijolos e cinco argamassas dão um (`K:server_scripts/gregtech/recipes.machines.js:238-245`).

### O forno de coque

- **Controlador:** quatro blocos de tijolo de coque nos cantos, quatro chapas de ferro forjado e uma chave de boca no meio (`K:server_scripts/gregtech/recipes.machines.js:255-263`).
- **Chave de boca:** a cabeça sai de um lingote duplo, com puxar por último e bater duas vezes antes; na bancada leva duas hastes, um parafuso e a chave de fenda (`K:server_scripts/tfg/ores_and_materials/recipes.material_tfc.js:186-190` e `recipes.material_tools.js:55-64`).
- **Estrutura:** cubo de 3×3×3, oco, com o controlador no meio de uma face e 25 blocos de tijolo de coque em volta (`GT:common/data/machines/GTMultiMachines.java:96-117`).
- **Trabalho:** um item por vez, em 900 ticks, sem combustível. Carvão mineral do jogo base vira um coque e 500 mB de creosoto; tora vira carvão vegetal e 250 mB (`GT:data/recipe/misc/MachineRecipeLoader.java:252-257`). O carvão betuminoso do TerraFirmaCraft dá dois coques (`K:server_scripts/tfg/powergen/recipes.coal.js:52-56`), mas ainda não existe no nosso mundo.
- A tela tem uma entrada, uma saída, o progresso e o tanque de creosoto, que se esvazia com balde.

**O custo do primeiro coque:** 29 blocos de tijolo de coque, que são 116 tijolos, 348 bolas de argila, 580 areias e 145 argamassas.

## 10. O que esta adaptação muda

Na parte A, do caulim ao cadinho:

- O caulim do nosso mundo é um punhado de discos menores, porque o disco do jogo base vai só até o raio 8. Nasce nas colinas, nos planaltos e nas montanhas do jogo base, que são o que há de mais parecido.
- O lírio-de-sangue nasce só em cima do caulim, em vez de perto dele.
- Não há grama própria sobre o caulim: o disco aparece vermelho na superfície, o que também o denuncia.
- O veio de grafite não traz carvão nem diamante. O jogo base já os tem.
- O grafite triturado vira pó com o martelo, na bancada, e a lavagem ficou de fora.
- O caulim assa no vaso, dentro da forja. No forno de cova ainda não.
- Ao quebrar o cadinho, o metal vai com ele; os itens dos espaços caem.
- Um funil ainda não mexe no cadinho, e não há o modo rápido de verter com shift.
- Ficaram de fora o molde refratário e o bloco de quatro argilas de caulim.

Na parte C, do alto-forno ao aço:

- A parede só vale com o tijolo refratário isolado, do próprio pack. A do TerraFirmaCraft, de tijolo comum com três chapas por fora de cada um, ficou de fora: pediria chapas postas no mundo como bloco.
- O ferro-gusa que ainda não pingou se perde quando o alto-forno quebra. A carga, o coque e a ventaneira caem.
- O fundente entra contado junto com o metal dele. Na tela há um medidor só para os dois.
- O fole tem de encostar no alto-forno. Cano para o ar não existe no projeto.
- Aço de alto carbono não vai ao molde, como no pack; ferro-gusa e aço vão.
- As ventaneiras são quatro, uma por metal que o projeto tem. Bronze e bronze negro entram quando existirem.

Na parte B, do barril ao coque:

- O barril é um só, e aceita qualquer madeira do jogo base. No pack há um por madeira.
- Ele fica sempre em pé. Deitado, com torneira, ficou de fora.
- Das receitas de barril, só a água de cal e as duas argamassas. A de pó de pedra usa o cascalho moído que ainda não existe; por isso só a de areia está ligada.
- A tela mostra o que está guardado por escrito, porque o item sai do espaço quando o barril fecha.
- A chuva enche o barril aberto; a neve, não.
- A lâmina de serra e as duas cabeças saem só da bigorna. O molde de lâmina ficou de fora.
- O forno de coque só se monta com o controlador no meio de uma face vertical. As escotilhas, que ligam cano e funil, ficaram de fora: entra e sai pela tela e pelo balde.
- Só o carvão do jogo base e as toras entram no forno.
- O creosoto ainda não serve para nada: nem combustível, nem tratamento de madeira.

## 11. Aço negro e aço vermelho

A carcaça das máquinas pede aço vermelho (`K:server_scripts/tfg/ores_and_materials/recipes.alloys.js:11`), e ele passa pelo aço negro. O projeto faz os dois.

| Passo | Como | Fonte |
| --- | --- | --- |
| Bronze negro | cobre 50 a 70%, prata 10 a 25%, ouro 10 a 25%, no cadinho ou no vaso | `D:recipes/alloy/black_bronze.json` |
| Aço fraco | aço 50 a 70%, níquel 15 a 25%, bronze negro 15 a 25%, no cadinho | `D:recipes/alloy/weak_steel.json` |
| Aço negro de alto carbono | solda de aço fraco com ferro-gusa, nível 4 | `K:server_scripts/tfc/recipes.metals.js:113`. A do TerraFirmaCraft, de nível 3, é removida (`recipes.removes.js:6`) |
| Aço negro | três batidas, nível 4 | `:283-285` |
| Ouro rosa | cobre 15 a 30%, ouro 70 a 85% | `D:recipes/alloy/rose_gold.json` |
| Aço vermelho fraco | aço negro 50 a 55%, aço 20 a 25%, latão 10 a 15%, ouro rosa 10 a 15% | `D:recipes/alloy/weak_red_steel.json` |
| Aço vermelho de alto carbono | solda de aço vermelho fraco com aço negro, nível 5 | `K:server_scripts/tfc/recipes.metals.js:147` |
| Aço vermelho | três batidas, nível 5 | `:288-290` |

A caldeira pede uma chapa de aço negro, e a carcaça, duas de aço vermelho. As outras peças das duas estão na [referência da energia](FIRST_ENERGY.md#7-o-que-falta-entre-a-chapa-de-cobre-e-a-trefila).

### Metais, peças e ferramentas

Pontos de forja, solda e fusão em graus, e o calor de cada mB (`TFC.js`, `K:server_scripts/gregtech/data.js:120-140`, `D:tfc/metals/`).

| Metal | Forja | Solda | Fusão | Nível | Calor por mB |
| --- | --- | --- | --- | --- | --- |
| Níquel | 872 | 1162 | 1453 | 1 | 0,00625 |
| Ouro | 636 | 848 | 1060 | 1 | 0,005 |
| Prata | 577 | 769 | 961 | 1 | 0,00625 |
| Estanho | 138 | 184 | 230 | 1 | 0,02143 |
| Bronze | 570 | 760 | 950 | 2 | 0,00857 |
| Bronze negro | 642 | 856 | 1070 | 2 | 0,00857 |
| Aço fraco e aço negro de alto carbono | 924 | 1232 | 1540 | 4 | 0,00857 |
| Aço negro | 891 | 1188 | 1485 | 5 | 0,00857 |
| Ouro rosa | 576 | 768 | 960 | 1 | 0,00857 |
| Aço vermelho fraco e de alto carbono | 924 | 1232 | 1540 | 5 | 0,00857 |
| Aço vermelho | 924 | 1232 | 1540 | 6 | 0,00857 |
| Liga de estanho | 1000 | 1100 | 1250 | 3 | 0,00829 |

- **Bronze:** cobre 70 a 80%, estanho 20 a 30%. O pack apaga a receita do TerraFirmaCraft, de 88 a 92% de cobre, e põe a dele (`K:server_scripts/tfc/recipes.metals.js:10-13`). O latão também é do pack, com os mesmos números que o projeto já usava: cobre 70 a 80%, zinco 20 a 30% (`:15-18`).
- **Liga de estanho:** estanho e ferro fundido, 45 a 55% de cada (`:27-30`). O ferro forjado derrete em ferro fundido. Pontos e nível em `K:server_scripts/gregtech/data.js:147` e `K:startup_scripts/tfg/materials/material_modification.tfc.js:61`.
- **Lingotes:** 1,429 de capacidade, a regra do pack. Os de aço fraco, de aço vermelho fraco e os dois de alto carbono têm 2,857, porque só o TerraFirmaCraft os define (`D:tfc/item_heats/metal/`).
- **Molde de lingote:** leva todos, menos os dois de alto carbono (`K:server_scripts/tfc/tags.js:694-749`). O aço fraco e o aço vermelho fraco não estão entre os que o pack tira nem entre os que ele põe; a lista de origem não está na cópia local, então que eles vão ao molde é dedução. Os de cabeça levam também o bronze e o bronze negro.
- **Bigornas de aço negro e de aço vermelho:** sete lingotes duplos, como as outras. Chapa, cabeças e ventaneira têm as mesmas batidas dos outros metais, nos níveis 5 e 6 (`D:recipes/anvil/black_steel_*.json`, `red_steel_*.json`). O lingote duplo de aço vermelho já se solda na de aço negro.
- **Haste de aço:** um lingote dá duas, com o último golpe de estirar, no nível 4 (`K:server_scripts/tfg/ores_and_materials/recipes.material_tag_prefixes.js:301`).

Ferramentas (`K:startup_scripts/tfg/materials/material_modification.tools.js:264-292`). A velocidade de cavar é 4 mais a do metal.

| Metal | Velocidade | Dano | Usos | Nível | Usos da ventaneira |
| --- | --- | --- | --- | --- | --- |
| Bronze | 3 | 2,5 | 1060 | 2 | 1300 |
| Bronze negro | 3,1 | 2,25 | 940 | 2 | 1460 |
| Aço negro | 6 | 6 | 3060 | 3 | 4200 |
| Aço vermelho | 6 | 9 | 7800 | 3 | 6500 |

Os do aço vermelho são 1560 usos vezes 5 (`:291-292`). Os usos da ventaneira vêm de `J:common/TFCTiers.java:32-43`.

### Onde ficam os metais que faltam

O projeto põe no mundo os quatro que contam da superfície: `surface_nickel`, `surface_gold`, `high_tin` e `high_lead`. Os outros pedem as rochas do TerraFirmaCraft. Os de superfície do cobre, do bismuto, do zinco e do ferro estão na tabela seguinte.

Arquivos em `K:data/tfg/worldgen/configured_feature/earth/vein/`. A raridade é de um veio a cada tantos pedaços de mapa. O peso é o do minério naquele veio, sobre a soma dos pesos da primeira rocha da lista. Altura marcada com * conta a partir da superfície, não do nível zero (`J:world/feature/vein/VeinFeature.java:124-136`).

| Metal | Veio | Raridade | Densidade | Altura | Peso | Rochas |
| --- | --- | --- | --- | --- | --- | --- |
| Níquel | `surface_nickel` | 90 | 0,15 | −20 a −5 * | garnierita, sozinha | 8, sedimentares |
| Níquel | `normal_garnierite` | 170 | 0,28 | 10 a 70 | garnierita 60 e níquel 20, de 116 | 8, sedimentares |
| Níquel | `deep_nickel` | 180 | 0,27 | −50 a 20 | garnierita 14, níquel 8 e pentlandita 6, de 39 | granito, diorito e gabro |
| Ouro | `surface_gold` | 85 | 0,25 | −20 a −5 * | ouro, sozinho | 5, vulcânicas |
| Ouro | `normal_gold` | 140 | 0,33 | 10 a 70 | ouro 4, de 7 | 11, a partir das vulcânicas |
| Estanho | `high_tin` | 50 | 0,3 | −50 a 0 * | cassiterita 6 e estanho 4, de 10 | 22, só em montanha |
| Prata | `high_lead` | 60 | 0,2 | −30 a 0 * | prata 4, de 10 | 22, só em montanha |
| Prata | `normal_galena` | 150 | 0,18 | 10 a 70 | prata 20, de 91 | 8 |

Os seis que entraram depois, todos de tamanho 15, com um sinal a cada 15 colunas (16 no de bismuto) até 35 blocos de fundo:

| Metal | Veio | Raridade | Densidade | Altura | O que o bloco rende: pobre, normal e rico |
| --- | --- | --- | --- | --- | --- |
| Cobre | `surface_native_copper` | 70 | 0,2 | −20 a −5 * | 24, 36 e 48 mB |
| Bismuto | `surface_bismuth`, só em `#tfg:earth/is_normal` | 70 | 0,25 | −30 a −10 * | 24, 36 e 48 |
| Zinco | `surface_sphalerite` | 80 | 0,25 | −20 a −5 * | 21, 31 e 42 |
| Ferro | `surface_hematite` | 75 | 0,3 | −20 a −5 * | 21, 31 e 42 |
| Ferro | `surface_limonite` | 120 | 0,25 | −20 a −5 * | 21, 31 e 42 |
| Ferro | `surface_magnetite` | 120 | 0,25 | −20 a −5 * | 21, 31 e 42 |

Os de zinco e de ferro rendem 90% do metal (`K:startup_scripts/tfg/materials/material_modification.tfc.js:38-40` e `:55`), com o arredondamento de `K:startup_scripts/tfc/constants.js:312-316`. Os três de ferro pedem picareta de pedra ou melhor; os outros, qualquer uma.

Dois veios de profundidade, o da terra de pisão e o da safira, estão em [MEDIUM_VOLTAGE.md](MEDIUM_VOLTAGE.md#4-de-onde-sai-o-alumínio). O pack tem ainda veios de cobre em malaquita, tetraedrita, calcopirita e calcosita, e outros de profundidade. Ficam para quando houver as rochas do TerraFirmaCraft.

Derretem a 1453 °C (níquel), 1060 °C (ouro), 961 °C (prata) e 230 °C (estanho), pelos arquivos de `D:tfc/metals/`. O níquel fica acima dos 1350 °C do carvão vegetal e dos 1415 °C do coque, então pede o fole, que o projeto já tem. O aço negro derrete a 1485 °C e o aço vermelho a 1540 °C.

A prata tem o melhor veio só em montanha; fora dela, resta o `normal_galena`, raro e pobre. Os veios de superfície do níquel e do ouro saem em terreno comum e são o menor caminho.

### Do minério ao lingote

- **O bloco dá um minério bruto:** rico em 20% das vezes, normal em 60% e pobre em 20%. Junto vêm pó da rocha, em 20%, e um pó mínimo do minério, em 5% (`OM:loot.ores.js:77-86`).
- **No vaso ou no cadinho:** o pobre dá 24 mB, o normal 36 e o rico 48; o pequeno, 16 (`OM:recipes.material_ores.js:29`, `:171`, `:243`, `:308`). Moer e lavar rende mais: 100 mB o pó impuro e 120 o puro (`:532`, `:597`).
- **Que metal sai:** garnierita dá níquel inteiro e pentlandita, 85% dele, as duas a 1453 °C. Cassiterita dá estanho a 230 °C (`K:startup_scripts/tfg/materials/material_modification.tfc.js:53-57`). Prata e ouro derretem no próprio ponto (`:27`, `:32`).
- **Bigorna:** ouro, prata, níquel, estanho e ouro rosa são de nível 1, o bronze negro de nível 2, o aço negro de nível 5 e o aço vermelho de nível 6 (`:18-33`).

- **Picareta:** o nível do bloco é o do material menos um (`GT:api/data/chemical/material/Material.java:355`, `GT:core/MixinHelpers.java:154`). A garnierita pede o nível de ferro. No TerraFirmaCraft só o bronze o teria, mas o pack dá nível 2, o mesmo do ferro, já à picareta de cobre (`K:startup_scripts/tfg/materials/material_modification.tools.js:264`), então ela basta. Ouro, prata, níquel e pentlandita pedem o de pedra. A cassiterita sai com qualquer uma (`GT:common/data/materials/FirstDegreeMaterials.java:129`, `:248`).
- **Marca na superfície:** o minério pequeno do próprio metal, um a cada 15 colunas nos veios de níquel e de ouro, e um a cada 12 nos de estanho e de prata. No de prata, 6 de cada 10 marcas são de chumbo.

### Como nasce um veio

`J:world/feature/vein/VeinFeature.java:48-190`, `ClusterVeinFeature.java:32-50` e `J:world/noise/Metaballs3D.java`. Os quatro do projeto são do tipo `cluster_vein`.

- **Onde:** cada pedaço de mapa tem o próprio sorteio, `Xoroshiro128++`, com as duas metades da semente tiradas da semente do mundo, do nome do veio e das coordenadas do pedaço (80). O primeiro número diz se nasce ali um veio, e os seguintes, o centro. Por isso cada pedaço sabe quais veios vizinhos o alcançam sem consultar o mundo, e a mesma semente dá sempre os mesmos centros.
- **Forma:** cinco ou seis bolas, de centro até metade do tamanho para cada lado e peso sorteado até 0,3 do tamanho. Está dentro do veio o ponto em que a soma de peso² sobre distância² passa de 1.
- **Altura:** nestes quatro, a do ponto conta a partir do chão da coluna, sem a água. O dobro do tamanho passa sempre da faixa de altura, então o centro cai no meio dela.
- **Densidade:** cada ponto dentro da forma vira minério com essa chance, se for rocha.
- **Sinal:** cada coluna com minério tem uma chance em 15, ou em 12, de deixar um minério pequeno na superfície, a até 14 blocos em cada eixo, se o topo do veio estiver a menos de 35, ou 60, blocos dali.
- **Tamanho e profundidade do sinal:** níquel e ouro têm tamanho 15 e sinal até 35; estanho, tamanho 35 e sinal até 60; chumbo com prata, tamanho 25 e sinal até 60.
- **Sinal nas cavernas (178-191):** todos os veios o deixam. Ver [ORE.md](ORE.md#sinais-nas-cavernas). O debaixo da água ficou de fora.
