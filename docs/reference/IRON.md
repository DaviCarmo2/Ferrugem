# Ferro forjado: forja de lupas, bigorna e ferramentas

Números lidos do código-fonte do pack, não medidos no jogo original.

Siglas dos caminhos: `J:` e `D:` são `java/net/dries007/tfc/` e `resources/data/tfc/` do Core-Modern 0.9.38 (`a6ae9488`). `K:` é `kubejs/` do Modpack-Modern, ramo dev (`61f5a474`). `OM:` é `K:server_scripts/tfg/ores_and_materials/`. `TFC.js` é `K:startup_scripts/tfg/materials/material_modification.tfc.js`.

## 1. O caminho em uma linha

Nove minérios pequenos e um carvão → forja de lupas, 12 min 30 s → lupa crua → três batidas → lupa refinada → três batidas → lingote de ferro forjado → bigorna de nível 3 e ferramentas.

## 2. A estrutura

`J:common/blocks/devices/BloomeryBlock.java`

- O **portão** fica em um buraco da parede. O **miolo** é o bloco atrás dele, e o carvão com o minério entra por cima, pela **chaminé**.
- A forja está montada quando (102-120):
  - o miolo tem ar, coluna derretida ou lupa;
  - embaixo do miolo e nos outros três lados dele há isolante;
  - dos dois lados e embaixo do portão há isolante;
  - os quatro lados do bloco acima do miolo são isolantes.
- Cada andar da chaminé é um bloco de ar ou de coluna derretida, com isolante nos quatro lados (122-125). Contam até três andares (144-155; `defaultconfigs/tfc-server.toml:259-267`).
- O portão só fica onde os dois lados, o de cima e o de baixo são isolantes (127-133, 157-167). Sem isso ele cai e volta como item (210-213).
- Ao colocar, vale a direção horizontal mais perto do olhar em que ele cabe (217-234).
- Clicar abre e fecha, só com a forja apagada (196-206). Aberto, dá para alcançar o miolo por ele.
- Isolante: pedra, pedregulho, tijolo de pedra, pedra lisa, tijolo, tijolo refratário e concreto (`D:tags/blocks/bloomery_insulation.json`). O pack soma todas as formas das rochas (`K:server_scripts/tfg/natural_blocks/tags.rocks.js:334-457`) e a pedra-negra com ouro (`K:server_scripts/tfg/worldgen/tags.general_worldgen.js:51`).

A menor forja, de um andar, leva 11 isolantes e o portão. A de três andares leva 19.

O portão custa caro: oito chapas duplas de qualquer bronze, na forma `XXX / X X / XXX` (`D:recipes/crafting/bloomery.json`). São 16 chapas, ou **32 lingotes**. A chapa dupla é a solda de duas chapas (`OM:recipes.material_tag_prefixes.js:221-251`). Ela pede uma bigorna de um nível a menos que o do metal (`OM:recipes.materials.js:227`), derrete em 288 mB e tem capacidade 5,75 (`K:server_scripts/gregtech/data.js:49`).

## 3. Como ela funciona

`J:common/blockentities/BloomeryBlockEntity.java`

- Tudo é conferido a cada 20 ticks (58).
- **Capacidade:** 16 itens por andar, minério e carvão somados. Zero se a estrutura não está montada (418-429).
- **Carga:** apagada, ela puxa os itens soltos no miolo e na chaminé, um a um, até encher (316-403). Vazia, só começa quando vê minério **e** carvão. Depois aceita qualquer um dos dois.
- **Acender:** pede chama forte, como isqueiro e acendedor (`J:ForgeEventHandler.java:767-773`). Basta haver algum ferro na carga; a proporção não é conferida (194-218). Acender fecha o portão.
- **Tempo:** 15 000 ticks, ou 12 min 30 s. Continua contando com a região descarregada (238-261).
- **Fim:** o número de lupas é o menor entre `ferro / 144 mB` e `carvões / 1`. **Tudo é gasto; o que sobra se perde** (434-485). As lupas nascem a 1534 °C.
- **Estrutura quebrada:** o que passar da capacidade cai no portão, do último para o primeiro, e o fogo apaga (75-91).
- **Portão quebrado:** a carga cai inteira, mesmo acesa, e a coluna some (231-235, 289-300, 405-413).

A carga aparece como uma coluna derretida: quatro camadas a cada 16 itens, no mínimo uma (`J:common/blocks/MoltenBlock.java:48-79`). Acesa, brilha no nível 15 e fere quem pisa, com 1 de dano (94-101). A mão não a quebra (`J:common/blocks/TFCBlocks.java:384`).

A receita vem de `K:server_scripts/tfc/recipes.metals.js:298`: 1 carvão vegetal e 144 mB de ferro dão 1 lupa crua. O TerraFirmaCraft original pede 2 carvões e 100 mB.

| Andares | Itens | Melhor carga com minério pequeno | Lupas |
| --- | --- | --- | --- |
| 1 | 16 | 9 minérios e 1 carvão | 1 |
| 2 | 32 | 27 minérios e 3 carvões | 3 |
| 3 | 48 | 36 minérios e 4 carvões | 4 |

Também serve qualquer coisa que derreta em ferro. Com lingotes de ferro fundido, cada par de lingote e carvão dá uma lupa: 24 em três andares.

### O bloco de lupas

`J:common/blocks/BloomBlock.java` e `J:common/blockentities/BloomBlockEntity.java`

De uma a oito camadas, uma por lupa até oito. Cada quebra tira **uma** lupa, que cai no portão, e o bloco fica até acabar. Dureza 3, de picareta (`J:common/blocks/TFCBlocks.java:383`).

## 4. Metais e peças

Em graus: forja, solda e fusão.

| Metal | Forja | Solda | Fusão | Nível | Calor por mB | `TFC.js` | `K:server_scripts/gregtech/data.js` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Ferro forjado | 921 | 1228 | 1535 | 3 | 0,00857 | 19 | 126 |
| Ferro fundido | 921 | 1228 | 1535 | 3 | 0,00857 | 36 | 132 |

- **Ferro forjado não existe líquido nesta era.** Ao derreter, vira ferro fundido. Por isso não há molde que o dê: só a bigorna.
- Ferro fundido só entra no molde de lingote (`OM:recipes.materials.js:147-168`), e o lingote é o `minecraft:iron_ingot`. Ele não vira ferramenta: "Cast iron tools don't make sense" (`K:startup_scripts/tfg/materials/material_modification.tools.js:221-224`). As receitas de ferro do jogo base são desligadas (`data/minecraft/recipes/iron_*.json` do Core-Modern).
- Carvão queima a 1350 °C. **Derreter ferro na forja de carvão pede o fole**; a forja de lupas não.

| Peça | Capacidade | Rende ao derreter | Fonte |
| --- | --- | --- | --- |
| Lupa crua e refinada | 2,857 | 144 mB de ferro fundido | `D:tfc/item_heats/blooms.json`, `K:server_scripts/tfc/recipes.metals.js:243-250` |
| Lingote, cabeças | 1,429 | 144 mB | `K:server_scripts/gregtech/data.js:54` |
| Lingote duplo | 2,875 | 288 mB | linha 55 |
| Chapa | 2,875 | 144 mB | linha 47 |

## 5. Minérios

Os três dão 16 mB de ferro (`OM:recipes.material_ores.js:29`), têm capacidade 1,143 (`D:tfc/item_heats/ore/`) e derretem a 1535 °C. Veios em `K:data/tfg/worldgen/configured_feature/earth/vein/`, sem limite de bioma nos arquivos (`K:server_scripts/tfg/tags.veins.js:73-75`).

| Minério | Veio | Raridade | Rocha |
| --- | --- | --- | --- |
| Hematita | `surface_hematite` | 1 em 75 chunks | extrusiva: riolito, basalto, andesito, dacito |
| Limonita | `surface_limonite` | 1 em 120 | sedimentar: folhelho, argilito, calcário, conglomerado, dolomita, sílex, giz, tufo |
| Magnetita | `surface_magnetite` | 1 em 120 | sedimentar, as mesmas |

## 6. Bigorna

| Receita | Nível | Regras | Fonte |
| --- | --- | --- | --- |
| `tfc:anvil/refined_iron_bloom`: lupa crua → refinada | 2 | três batidas | `D:recipes/anvil/refined_iron_bloom.json` |
| `tfc:anvil/wrought_iron_from_bloom`: refinada → lingote | 2 | três batidas | `K:server_scripts/tfc/recipes.metals.js:273-275` |
| `tfc:anvil/wrought_iron_sheet`: lingote duplo → chapa | 3 | as do cobre | `D:recipes/anvil/wrought_iron_sheet.json` |
| `tfc:anvil/wrought_iron_*_head`: lingote → cabeça | 3 | as do cobre | `D:recipes/anvil/wrought_iron_*_head.json` |

- **As duas receitas da lupa são a exceção à regra do nível:** a peça já é de ferro, mas a bigorna de bronze basta. É por isso que o bronze vem antes.
- Soldar dois lingotes de ferro forjado pede nível 2, um a menos que o do metal.
- A bigorna de ferro forjado leva sete lingotes duplos (`D:recipes/crafting/metal/anvil/wrought_iron.json`) e é de nível 3. A de nível 2 basta para chegar a ela.

## 7. Ferramentas

`K:startup_scripts/tfg/materials/material_modification.tools.js:276`: velocidade 4, ataque 2,75, 1920 usos, nível de coleta 2, o mesmo do cobre e do bronze.

| Ferramenta | Velocidade | Dano somado |
| --- | --- | --- |
| Picareta | 8,0 | 3,75 |
| Machado | 6,0 | 7,75 |
| Pá | 8,0 | 4,25 |
| Enxada | 8,0 | 0,75 |

Soma o mesmo valor por ferramenta que já valia no cobre e no bronze de bismuto.

## 8. O que o projeto faz diferente

- **Sem as rochas do TerraFirmaCraft**, as três pepitas saem em todo o mundo da superfície, com a raridade da tabela. A quantidade por grupo é estimativa, a mesma do cobre.
- **Com lupas no miolo, a forja não aceita carga nova.** Na referência, a coluna nova apaga as lupas que ficaram (`MoltenBlock.java:62-66` troca o bloco sem devolver nada).
- **A carga volta fria e sem marcas.** A forja guarda só o tipo e a quantidade de cada item. Um lingote quente jogado nela e devolvido esfria.
- **O clique também conta o que há dentro** e quantas lupas a carga rende. No pack quem mostra isso é o Jade.
- **O tempo é o do mundo**, como na pilha de toras. O pack usa o calendário próprio, que também anda quando o jogador dorme.
- Quebrar a carga derruba tudo no portão, e não um bloco à frente.
- A forja a vapor do pack (`steam_bloomery`) e o ferro fundido em molde de blocos ficaram de fora.
- **A lupa cai no portão com um empurrão para fora.** Solta sem direção, ela às vezes quicava para o miolo, e a forja a recebia de volta como ferro.
