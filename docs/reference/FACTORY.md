# Dobradeira e montadora

As duas máquinas que vêm logo depois da trefila. Lido do código em 28/12/2026, sem jogar o pack.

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

**Fora desta etapa:** as que pedem líquido, como a esteira com borracha derretida, o cabo coberto, a carcaça e o resistor com cola. O mod ainda não tem borracha líquida, e a montadora não tem tanque.

## 4. Trefila, com mais dois metais

Fio de estanho em 118 ticks e de liga vermelha em 80, a 7 EU, com o circuito 1 (`GT:data/recipe/generated/WireRecipeHandler.java:109-118`).

## 5. Energia

Tudo cabe em um pacote de 32 V. Uma turbina, com um cabo de estanho no meio, sustenta uma máquina de 30 EU por tick sem parar. Duas montadoras pedem duas turbinas.
