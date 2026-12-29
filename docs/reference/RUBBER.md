# Borracha: da seringueira à placa que isola o cabo

Números lidos do código-fonte do pack, não medidos no jogo original.

Siglas dos caminhos: `J:` e `D:` são `java/net/dries007/tfc/` e `resources/data/tfc/` do Core-Modern 0.9.38 (`a6ae9488`). `K:` é `kubejs/server_scripts/` do Modpack-Modern, ramo dev (`61f5a474`), e `KS:` é `kubejs/startup_scripts/` dele. `OM:` é `K:tfg/ores_and_materials/`. `GT:` é `java/com/gregtechceu/gtceu/` do GregTech-Modern (`91a79b8a`). `AFC:` é o ArborFirmaCraft, `VI:` o Create: Vintage Improvements e `C:` o Create, lidos nos repositórios deles em 28/12/2026.

## 1. O caminho em uma linha

Torneira na árvore → látex → panela com enxofre → látex vulcanizado → **prensa aquecida** → borracha crua → **fornalha de ligas a vapor** com mais enxofre → lingote → placa → cabo de estanho.

A prensa é a câmara de vácuo do Vintage Improvements no modo de pressão. Ela pede força de eixo, e a receita dela pede quase tudo o que o pack ensina antes da eletricidade.

| Parte | O que traz | Do que depende |
| --- | --- | --- |
| A | Torneira, látex, resina de conífera, panela, enxofre, breu | Bigorna de cobre, fogueira e cerâmica |
| B | Manivela, eixo, roda dentada, bacia | Aço, bronze |
| C | Aço azul, prata de lei, liga vermelha; parafusos, engrenagens e molas; lima, cinzel e pilão | Aço negro, cadinho |
| D | Fornalha de ligas e compressor a vapor, moldes, vidro, placa de madeira | Caldeira, B e C |
| E | Válvula eletrônica, braço mecânico, mecanismo de precisão, prensa, borracha crua | B, C e D |

## 2. A torneira

- **Fazer:** um lingote de cobre na bigorna de nível 1; batida por último, recalque no penúltimo e no antepenúltimo golpe, sem bônus (`K:afc/recipes.js:35-38,49`). Capacidade 0,2345 (`K:afc/data.js:8`).
- **Onde vale:** em um dos quatro lados de uma tora. A tora precisa ter outra igual em cima e outra embaixo (`AFC:TapBlockEntity.java:73-78`), e as árvores do látex pedem tronco natural, não toras postas à mão (`:163`).
- **Ritmo:** de 20 em 20 ticks vezes o número de torneiras na mesma tora, cai uma dose no que estiver logo abaixo (`:114-140`). Duas torneiras não rendem mais que uma.

| Árvore no pack | Rende | Calor mínimo | Fonte |
| --- | --- | --- | --- |
| Sumaúma | 4 mB de látex | 12 °C | `K:tfg/primitive/recipes.rubber.js:6-39` |
| Seringueira | 3 mB de látex | 8 °C | mesmo arquivo |
| Figueira-borracha | 2 mB de látex | 4 °C | mesmo arquivo |
| Abeto e outras coníferas | 4 mB de resina | −15 °C | `K:tfg/primitive/recipes.wax.js` |

**No mod:** ainda não há árvores próprias. A tora da selva faz o papel da sumaúma, e o pinheiro do jogo base, o da conífera. Um tronco é natural quando sobe até folhas que a árvore criou. O calor do lugar ainda não conta.

## 3. A panela

`J:common/blockentities/PotBlockEntity.java` e `J:common/blocks/devices/PotBlock.java`

- **Fazer:** cinco argilas no desenho `X   X` três vezes, `XXXXX` e ` XXX `, queimadas a 1399 °C.
- Vai sobre uma fogueira, que guarda as toras, a chama e o calor. Agachado e de mão vazia, ela volta para a mão, menos fervendo (`PotBlock.java:70-87`).
- Cinco espaços, de um item cada, e 1000 mB (`PotBlockEntity.java:338`).
- Na temperatura da receita, espera 100 ticks e começa a ferver (`:48,122`). Esfriou, volta ao começo (`:203-205`). Fervendo, o balde não tira nada (`:367`).

| Na panela | Sai | Tempo e calor | Fonte |
| --- | --- | --- | --- |
| 1 pó de enxofre e 1000 mB de látex | 1000 mB de látex vulcanizado | 1200 ticks, 300 °C | `K:tfg/primitive/recipes.rubber.js:139-141` |
| 1 pó de carvão vegetal e 1000 mB de resina | 1 breu | 1200 ticks, 300 °C | `K:tfg/primitive/recipes.wax.js:97` |
| 1 cinza de madeira e 1000 mB de látex ou de resina | 1 resina pegajosa | 1200 ticks, 300 °C | `K:tfg/primitive/recipes.rubber.js:83-90` |

**Cinza:** cada tora que começa a queimar deixa uma cinza na fogueira metade das vezes, até oito. Apagada, a mão vazia a tira; com a panela, agachado. Quebrada, a fogueira a solta (`J:common/blockentities/AbstractFirepitBlockEntity.java:382-385,464-477`, `FirepitBlock.java:230-236`, `PotBlock.java:77-83`).

O breu vale como cera (`K:tfg/primitive/tags.primitive.js:57-62`). O pó de carvão sai da mó: um carvão vegetal dá quatro (`D:recipes/quern/charcoal.json`).

## 4. Enxofre

A fonte mais simples do pack é o cristal de enxofre no chão das cavernas fundas, do mod Beneath: 15 tentativas por pedaço de mapa, de y −56 a −40, cada uma com 24 cristais espalhados em 6 blocos para os lados e 4 na altura. Cada cristal dá um pó (`kubejs/data/tfg/worldgen/configured_feature/earth/sulfur_patch.json` e `placed_feature/earth/sulfur_patch.json`). Há também dois veios, um perto da lava e um em rocha vulcânica, que o mod ainda não tem.

## 5. Força de eixo

Números do servidor do pack, em `defaultconfigs/create-server.toml:217-315` e `vintageimprovements-server.toml:86`.

- **Manivela:** gira a 32 rotações por 10 ticks a cada clique (`C:HandCrankBlockEntity.java`, `HandCrankBlock.java`) e aguenta 2 de esforço por rotação, ou seja, 64.
- **Gastos por rotação:** braço mecânico 0,25, prensa 0,5. A 32 rotações, 8 e 16.
- A prensa pede velocidade média, que no pack é 30 (`create-server.toml:217`). A manivela basta.
- **No mod:** só a manivela faz a conta da rede, e só enquanto gira. O sentido do giro não entra: com eixos retos e rodas pequenas, ele nunca se contradiz.
- Eixo liga pelas pontas. Duas rodas dentadas pequenas lado a lado, no mesmo eixo, giram em sentidos opostos.

| Peça | Receita | Fonte |
| --- | --- | --- |
| Manivela | `AAA` / `  B`: três ripas e uma haste de qualquer bronze | `K:create/recipes.js:137-143` |
| 9 eixos de aço | uma chapa de aço e a serra | `K:greate/recipes.js:28` |
| Roda dentada de aço | um eixo e uma engrenagem pequena de ferro forjado | `K:greate/recipes.js:157` |
| Bacia | `ABA` / ` A `: três lingotes de ferro e o martelo | `K:create/recipes.js:146-152` |
| Suporte | chapa dupla de ferro forjado sobre uma carcaça de andesito | `K:create/recipes.js:163-169` |
| Carcaça de andesito | chapa de ferro forjado em uma tora descascada, no mundo | `K:create/recipes.js:624` |
| Carcaça de aço sombrio | chapa de aço negro em uma tora descascada, no mundo | `K:create/recipes.js:660` |

## 6. A prensa

`VI:VacuumChamberBlockEntity.java`

- Fica dois blocos acima da bacia. Uma roda dentada ao lado, em pé, a move; ela não tem eixo.
- A chave de boca troca entre vácuo e pressão, parada. Começa em vácuo.
- A cabeça desce em 20 ticks, trabalha e sobe em 20. O trabalho dura `log2(512 / velocidade) × ⌈(duração / 100) × 15⌉ + 1` ticks, com teto de 512.
- **Receita:** 250 mB de látex vulcanizado, aquecidos, dão uma borracha crua, com duração 240 (`K:tfg/primitive/recipes.rubber.js:158-161`). Na manivela, são 145 ticks de trabalho.
- **Vácuo:** puxa o ar de um item na bacia, sem pedir calor. A válvula a vácuo, com duração 80, leva 49 ticks de trabalho na manivela (`K:tfg/machines/recipes.components.js:77-85`).
- **Aquecido:** a forja embaixo da bacia conta a partir do nível 3 de calor (Core-Modern, `mixins/common/create/BasinBlockEntityMixin.java`), que são 534 °C (`J:common/blockentities/CharcoalForgeBlockEntity.java:95`).

**Receita da prensa** (`K:vintage_improvements/recipes.js:26-38`): `EBE` / `DAG` / `FCF`.

| Letra | Peça | De onde vem |
| --- | --- | --- |
| E, duas | Válvula eletrônica | seção 8 |
| B | Bomba mecânica de aço | ` AB` / `CDE` / ` AB`: dois breus, dois parafusos de aço, chave de boca, cano, roda dentada de aço (`K:greate/recipes.js:558-568`). O cano: `BAB`, duas chapas de cobre e o martelo (`K:create/recipes.js:208`) |
| D | Mola de aço azul | seção 7 |
| A | Caixa de máquina de tensão ultrabaixa | oito chapas de ferro forjado e a chave de boca, em volta dela |
| G | Mecanismo de precisão | seção 9 |
| F, duas | Chapa de aço negro | já feita |
| C | Pistão | `WWW` / `GFG` / `CRC`: três tábuas, duas engrenagens pequenas de ferro forjado, uma cerca, dois pedregulhos, uma chapa de liga vermelha (`GT:data/recipe/configurable/RecipeAddition.java:278`) |

## 7. Metais e peças pequenas

| Metal | Mistura no cadinho | Solda e funde | Nível |
| --- | --- | --- | --- |
| Prata de lei | cobre 20 a 40%, prata 60 a 80% | 760 e 950 °C | 1 |
| Aço azul fraco | aço negro 50 a 55%, aço 20 a 25%, bronze de bismuto 10 a 15%, prata de lei 10 a 15% | 1232 e 1540 °C | 6 |
| Liga vermelha | redstone 75 a 85%, cobre 15 a 25% | 650 e 740 °C | 2 |

- Aço azul: o fraco soldado ao aço negro, na bigorna de nível 5, dá o de alto carbono (`K:tfc/recipes.metals.js:130`), e três batidas dão o aço azul (`:293`).
- Redstone derrete a 460 °C (`K:gregtech/data.js:145`), 144 mB por pó. A mistura está em `K:tfc/recipes.metals.js:22-25`.

Peças da bigorna (`OM:recipes.material_tag_prefixes.js`):

| Peça | De | Golpes, do último para trás | Linha |
| --- | --- | --- | --- |
| 4 ou 8 pinos | haste ou lingote | furar, estirar, estirar | 336-337 |
| 4 ou 8 parafusos | haste ou lingote | furar, furar, encolher | 357-358 |
| Mola | haste longa | bater, dobrar, dobrar | 541 |
| Mola pequena | haste | bater, dobrar, dobrar | 553 |
| Engrenagem pequena | lingote | bater, encolher, estirar | 594 |

Ferramentas novas de bancada: **lima** (cabeça de um lingote, recalque por último, dobra e furo antes, mais uma haste; `OM:recipes.material_tfc.js:246-250`), **cinzel** e **pilão** (`CA ` / ` B `: cinzel, lingote e pedra bruta; `OM:recipes.material_tools.js:10-28`). O pilão começa no bronze; os outros dois, no cobre.

## 8. Máquinas a vapor e a válvula eletrônica

As duas máquinas são as de alta pressão, que gastam 2 mB de vapor por EU, guardam 16 000 mB e precisam de ar livre na saída, onde o vapor fere (`GT:api/machine/steam`).

| Máquina | Receita | Fonte |
| --- | --- | --- |
| Fornalha de ligas | `FCF` / `DAD` / `CBC`: duas hastes de aço negro, três chapas de aço, duas de ferro forjado, casco de aço e tijolo, um cano pequeno | `K:gregtech/recipes.machines.js:385-395` |
| Compressor | `BCB` / `EAE` / `DFD`: dois canos pequenos, chapa de aço, dois pistões, casco, duas chapas de ferro forjado, lingote de aço negro | `K:gregtech/recipes.machines.js:344-355` |

| Na máquina | Sai | Tempo e energia | Fonte |
| --- | --- | --- | --- |
| 1 pó de vidro, molde de bola | 1 tubo de vidro | 160 ticks, 16 EU/t | `GT:data/recipe/misc/CircuitRecipes.java:338` |
| 4 pós de enxofre, 3 borrachas cruas | 1 lingote de borracha | 100 ticks, 7 EU/t | `K:tfg/primitive/recipes.rubber.js:132-136` |
| 2 lingotes de borracha, molde de chapa | 1 placa de borracha | 10 ticks, 7 EU/t | `GT:data/recipe/misc/MachineRecipeLoader.java:421` |
| 1 aglomerado, no compressor | 1 placa de madeira | 200 ticks, 7 EU/t | `K:tfg/primitive/recipes.glue_and_chipboard.js:146-150` |

Desde 29/12/2026 as duas fazem tudo o que as elétricas do mesmo nome fazem, como no GregTech: bronze, latão, ligas vermelha e de estanho e os aços de alto carbono na fornalha, e blocos no compressor. A tabela inteira está em [FACTORY.md](FACTORY.md#fornalha-de-ligas).

- **Moldes:** o vazio é `hf` / `PP` / `PP`, com quatro chapas de aço, martelo e lima; o de bola e o de chapa saem dele com o martelo (`GT:data/recipe/misc/CraftingRecipeLoader.java:172-240`). Não se gastam. O pack troca essas duas receitas pela mesa de artesão (`K:tfg/primitive/recipes.artisan_table.js:7`), que o mod ainda não tem: vale a do GregTech.
- **Pó de vidro:** pó de areia, que é areia no pilão (`K:tfg/natural_blocks/recipes.sand.js:151-158`), e uma pitada de pó de sílex, um nono do que o pilão tira de um sílex (`GT:data/recipe/misc/VanillaStandardRecipes.java:173-175`).
- **Aglomerado:** dois pós de madeira e um breu dão dois, na tigela de mistura do Firmalife (`K:tfg/primitive/recipes.glue_and_chipboard.js:70-73`). O mod ainda não tem a tigela: aqui a mistura é na bancada.
- **Pó de madeira:** tora descascada e machado dão quatro tiras; cada tira passa 12 000 ticks no barril com 100 mB de água e a mó tira dela dois pós pequenos. Quatro pequenos fazem um (`K:tfg/primitive/recipes.paper.js:94-118`).
- **Válvula eletrônica:** `FAG` / `BCB` / `DED`: chave de fenda, tubo de vidro, alicate, dois pinos de aço, placa de madeira, dois fios de liga vermelha, chapa de ferro forjado (`K:tfg/machines/recipes.components.js:6-18`).

## 9. Mecanismo de precisão e braço mecânico

- **Mecanismo:** uma chapa de ouro no suporte recebe, três vezes seguidas, uma mola pequena de ouro, uma engrenagem pequena de latão e um pino de ferro forjado (`K:create/recipes.js:1416-1422`). São nove aplicações.
- **Braço mecânico:** ` A ` / `DBF` / ` CE`: roda dentada, carcaça de aço sombrio, mão de latão, chave de boca, chave de fenda, válvula eletrônica (`K:create/recipes.js:931-941`). A mão: ` AB` / `CCD` / ` C `, com martelo, lingote de latão, três pinos de latão e lima (`:902-911`).
- Ele fica dois blocos acima do suporte. Vai e volta em 1000 unidades cada, gastando o dobro da velocidade por tick (`C:DeployerBlockEntity.java`): na manivela, 16 ticks de ida e 16 de volta.
