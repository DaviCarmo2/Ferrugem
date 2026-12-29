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

- Cada tanque guarda 8.000 mB (`GT:common/data/machines/GTMachineUtils.java:110-112`).
- O líquido pronto passa a cada 5 ticks para a máquina encostada que o aceitar. No GregTech sai por um lado só, que se escolhe; aqui, por todos menos a frente.
- O balde enche o tanque de entrada e esvazia o de saída. O de entrada só se esvazia trabalhando, ou quebrando a máquina.
- As receitas com molde e as que pedem dois itens no reator ainda não existem.

**O que muda:** uma torneira dá um balde de látex em 4 minutos; o extrator, em 2, com quatro toras. A panela leva pouco mais de um minuto por balde, e o reator, 5 segundos. A prensa pede a manivela girando nove segundos por borracha crua; o solidificador faz quatro em 5 segundos.
