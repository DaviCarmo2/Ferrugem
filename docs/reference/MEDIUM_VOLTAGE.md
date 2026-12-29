# Da oficina à média tensão

O que o pack pede entre as máquinas de baixa tensão e o primeiro alumínio. Lido em 29/12/2026. Nada daqui está no mod ainda.

`GT` é o GregTech CEu Modern 7.5.3, em `src/main/java/com/gregtechceu/gtceu`. `K` é o `kubejs` do pack, no commit `61f5a474`.

## 1. O alto-forno elétrico

É ele que abre o alumínio, e com ele a carcaça de média tensão.

- **Forma:** 3 por 3, com quatro andares. A base e o topo são de carcaça de invar, com pelo menos nove; os dois andares do meio são de serpentina, ocos no centro. O abafador fica no meio do topo e o controlador, no meio da frente da base (`GT:common/data/machines/GTMultiMachines.java:134-151`).
- **Portas:** entrada e saída de item, entrada de energia, manutenção e abafador. O pack deixa a manutenção ligada (`config/gtceu.yaml:236`).
- **Calor:** 1800 K com serpentina de cuproníquel (`GT:common/block/CoilBlock.java:59`).

| Peça | Receita | Fonte |
| --- | --- | --- |
| Controlador | `AAA` `BCB` `DBD`: 3 fornos elétricos ou 3 a vapor, 3 circuitos, carcaça de invar, 2 cabos de estanho | `K:server_scripts/tfg/machines/recipes.multiblocks.js:29-49` |
| 2 carcaças de invar | 6 chapas e uma armação de invar, com martelo e chave de boca; ou na montadora, circuito 6, 50 ticks, 16 EU | `GT:data/recipe/misc/MetaTileEntityLoader.java:78-81` e `MachineRecipeLoader.java:741-744` |
| Serpentina de cuproníquel | na montadora: 8 fios duplos de cuproníquel, 8 folhas de bronze e 144 mB de liga de estanho, 200 ticks, 30 EU | `MachineRecipeLoader.java:704-707` |
| Entrada de energia | bobina de tensão, 2 cabos de estanho e a carcaça; ou na montadora, 200 ticks, 30 EU | `MetaTileEntityMachineRecipeLoader.java:197-209` |
| Porta de manutenção | a carcaça e oito ferramentas em volta | `MetaTileEntityLoader.java:396-397` |
| Abafador | `HM` `PR`: carcaça, motor, cano e rotor | `MetaTileEntityLoader.java:879` |

São 16 serpentinas. Com o fio duplo, isso dá 128 lingotes de cuproníquel: 64 de cobre e 64 de níquel.

## 2. Os metais

- **Cuproníquel:** cobre e níquel, metade de cada. Sai do cadinho (`K:server_scripts/tfc/recipes.metals.js:54-57`, de 45 a 55%) ou da fornalha de ligas (`MachineRecipeLoader.java:364`). Os dois metais já existem no mod.
- **Invar:** no cadinho, de 30 a 40% de níquel e o resto de ferro fundido (`K:server_scripts/tfc/recipes.metals.js:32-35`), ou dois ferros e um níquel na fornalha de ligas (`MachineRecipeLoader.java:372-373`).
- **Folha:** a dobradeira tira quatro de uma chapa, com o circuito 1, ou de um lingote, com o 10. Leva a massa do metal em ticks, a 24 EU (`GT:data/recipe/generated/PartsRecipeHandler.java:125-138`).
- **Alumínio:** o pó vira lingote a 1700 K, 120 EU por tick (`GT:common/data/materials/ElementMaterials.java:31-45` e `data/recipe/generated/MaterialRecipeHandler.java:180-214`). A conta do tempo é massa vezes temperatura sobre 50, uns 45 segundos, ou dois terços disso com um gás.

## 3. De onde sai o alumínio

| Origem | O que pede | Fonte |
| --- | --- | --- |
| Safira, safira verde ou rubi | o alto-forno elétrico, a 1200 K e 100 EU: 3 pepitas por pedra | `MachineRecipeLoader.java:1085-1101` |
| Bauxita | misturador, lixívia, separador, eletrolisador | `K:server_scripts/gregtech/recipes.js:729-753` |

A safira é o caminho curto, e tem veio próprio, fundo, no quartzito (`K:data/tfg/worldgen/configured_feature/earth/vein/deep_sapphire.json`: cano, raridade 180, de -50 a 20). O mod ainda não tem as rochas do TerraFirmaCraft, então o veio vai precisar da mesma troca que os outros.

Os 100 EU por tick passam do que uma porta de baixa tensão recebe, 32 V a 2 A. Falta conferir se duas portas bastam, como no GregTech, ou se é preciso um transformador.

## 4. Depois do alumínio

- **Motor de média tensão:** cabo de cobre, fio duplo de cuproníquel, haste de alumínio e haste magnética de aço (`GT:data/recipe/misc/ComponentRecipes.java:37-40`).
- **Circuito de média tensão:** no suporte, sobre uma placa fenólica: 2 diodos, 2 fios de cobre, 3 circuitos de baixa tensão e uma chapa de aço (`K:server_scripts/tfg/machines/recipes.components.js:109-123`). A placa e o diodo ainda não existem no mod.

## 5. Ordem sugerida

1. Cuproníquel, fio duplo dele, folha de bronze e serpentina.
2. Invar, armação e carcaça.
3. Portas de item, de energia, de manutenção e abafador.
4. O alto-forno elétrico.
5. Safira e alumínio.

O aço comum pede oxigênio nesse forno (`MachineRecipeLoader.java:1102-1107`), e os aços coloridos, o pó deles (`K:server_scripts/tfg/ores_and_materials/recipes.alloys.js:20-70`). A primeira receita útil é mesmo a da safira.
