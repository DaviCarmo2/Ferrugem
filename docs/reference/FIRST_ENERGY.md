# Primeira energia: do vapor à primeira máquina elétrica

Referência de comportamento para reimplementação nativa: o que o TerraFirmaGreg usa primeiro como gerador, cabo e máquina.

- **Data da extração:** 26/12/2026; a seção 7 foi refeita em 28/12/2026.
- **Método:** leitura de código, receitas e textos das missões. Nada foi confirmado executando o jogo.
- **Unidades:** 20 ticks = 1 s; fluidos em mB; energia em EU; temperatura da caldeira em °C e dos cabos em K, como na fonte.

## Fontes e siglas

| Sigla | Fonte | Versão |
|---|---|---|
| `GT:` | `GregTechCEu/GregTech-Modern`, `src/main/java/com/gregtechceu/gtceu/` | v7.5.3-1.20.1, `91a79b8a` |
| `K:` | `TerraFirmaGreg-Team/Modpack-Modern`, `kubejs/server_scripts/` | dev, `61f5a474` |
| `KS:` | mesmo repositório, `kubejs/startup_scripts/` | idem |
| `Q:` | mesmo repositório, `kubejs/assets/tfg/lang/en_us/quests/` | idem |
| `Y:` | mesmo repositório, `config/gtceu.yaml` | idem |
| `C:` | `TerraFirmaGreg-Team/Core-Modern`, `src/main/java/su/terrafirmagreg/core/` | tag 0.9.38, `a6ae9488` |

Os arquivos de receita, configuração e missão citados aqui não mudaram entre a versão publicada 0.13.21 e a dev lida.

## Resumo

| Papel | O que o pack usa primeiro | Números |
|---|---|---|
| Vapor | Caldeira sólida de alta pressão | até 15 mB/t, ou 7,5 EU/t |
| Gerador | Turbina a vapor de baixa tensão | 32 V, 1 A, 64 mB/t de vapor |
| Cabo | Estanho com borracha; cobre nu também serve | estanho 32 V, 1 A, perde 1 EU por bloco; cobre nu 128 V, 1 A, perde 4 |
| Máquina | Trefila de baixa tensão | 7 EU/t, 63 ticks por lingote de cobre |

## 1. Tensão e corrente

- **Tensões:** ULV 8, LV 32, MV 128, HV 512 (`GT:api/GTValues.java:60`). As receitas gastam um pouco menos: 7 em ULV, 30 em LV, 120 em MV (`:72`).
- **Pacotes:** a energia anda em pacotes do tamanho da tensão. Cada ampere é um pacote por tick.
- **Reserva:** 64 pacotes da própria tensão, ou 2.048 EU em LV, tanto na máquina quanto no gerador (`GT:api/machine/WorkableTieredMachine.java:106-116`, `TieredEnergyMachine.java:47-54`).
- **Saída:** a cada tick, com pelo menos um pacote guardado, oferece até a amperagem de saída aos vizinhos e só desconta o que foi aceito (`GT:api/machine/trait/NotifiableEnergyContainer.java:163-186`).
- **Entrada:** aceita o pacote inteiro ou nada. O limite por tick é a amperagem, e o espaço livre precisa caber a tensão que chegou (`:260-283`). Tensão acima da nominal explode a máquina.
- **Amperagem pedida:** 1 A, e 2 A enquanto trabalha com menos da metade da reserva (`GT:api/machine/trait/RecipeAmperageEnergyContainer.java:26-39`).

## 2. Caldeira de alta pressão

- **Por que ela:** a missão da caldeira só aceita as três de alta pressão, a sólida, a líquida e a solar (`config/ftbquests/quests/chapters/questssteam_age.snbt:100`, `Q:steam_age.json:120-121`). A de baixa pressão, de bronze, mantém a receita original do GregTech.
- **Tanques:** água e vapor, 16.000 mB cada (`GT:api/machine/steam/SteamBoilerMachine.java:107-113`). A água é qualquer uma de `#minecraft:water` (`C:mixins/common/gtceu/SteamBoilerMachineMixin.java:19-25`) e entra com balde na mão (`SteamBoilerMachine.java:311-319`).
- **Aquecer:** com fogo, +1 °C a cada 12 ticks, até 1.000 °C (`:182-191,248-250`). São 10 minutos até o topo.
- **Esfriar:** sem fogo, −1 °C a cada 41 ticks: a espera de 40 e o tick da queda (`:192-197,239-246`).
- **Vapor:** a cada 10 ticks, a partir de 100 °C, gasta 1 mB de água e faz `300 × temperatura / 1.000 / 2` mB (`:199-208,259-262`, `Y:323-327`). No topo são 150 mB a cada 10 ticks.
- **Cheia:** sem espaço para vapor, solta 4.000 mB no ar (`:212-233`).
- **Seca:** quente e sem água, a volta da água explode com força 2 (`:209-211`).
- **Entrega:** a cada 5 ticks empurra vapor para os vizinhos, menos para a frente e para baixo (`:149-167`). Encostada na turbina, dispensa cano.
- **Combustível:** a alta pressão queima na metade do tempo (`:273-282`). O carvão vegetal vale 1.200 ticks, três quartos dos 1.600 do jogo base, e as toras valem 300 (`K:tfg/powergen/recipes.boiler.js:70-74,119-124`). Na caldeira são 600 e 150.
- **Cinza:** o carvão vegetal deixa cinza em 30% das vezes (`GT:common/machine/steam/SteamSolidBoilerMachine.java:110-129`).

## 3. Turbina a vapor

- **Por que ela:** o texto da missão a chama de primeiro gerador da maioria dos jogadores e ensina a conta de 2 mB por EU (`Q:low_voltage.json:32`, `Q:gregtech_energy.json`, `lv_generator`). As alternativas da missão pedem biodiesel ou gás. O alternador do Create Additions perde a receita (`K:create_additions/recipes.js:7`).
- **Receita de combustível:** 640 mB de vapor, 10 ticks, 32 EU/t, sobra 4 mB de água destilada (`GT:data/recipe/misc/FuelRecipes.java:206-211`). O pack não a altera. Sem espaço, a água se perde e a turbina segue (`GT:api/machine/SimpleGeneratorMachine.java:118-121`).
- **Tanque de vapor:** 16.000 mB (`GT:common/data/machines/GTMachineUtils.java:117-118`).
- **Saída:** só pela frente, 1 A (`SimpleGeneratorMachine.java:62-66`).
- **Reserva cheia:** a turbina espera, sem gastar vapor nem voltar atrás (`:113-116`).

## 4. Cabos e perdas

| Condutor | Tensão | Corrente | Perda por bloco e por ampere | Fonte |
|---|---:|---:|---:|---|
| Cabo de estanho | 32 V | 1 A | 1 EU | `GT:common/data/materials/ElementMaterials.java:854` |
| Fio de estanho | 32 V | 1 A | 2 EU | idem |
| **Fio de cobre** | 128 V | 1 A | 4 EU | `:212` |
| Cabo de cobre | 128 V | 1 A | 2 EU | idem |

O fio nu perde o dobro do cabo e tem 3 pixels de espessura; o cabo tem 4 (`GT:common/pipelike/cable/Insulation.java:22-32,62-70`).

- **Rotas:** a partir do fio de entrada, a rede acha cada máquina e ordena pela distância (`GT:api/pipenet/PipeNetWalker.java`, `GT:common/pipelike/cable/EnergyNetWalker.java`). A lista fica guardada e só é refeita quando um vizinho ou uma ligação muda.
- **Perda:** soma todos os fios do caminho, inclusive o de entrada (`EnergyNetWalker.java:57-60`). O gerador gasta o pacote de 32; a máquina recebe 32 menos a perda.
- **Longe demais:** se a perda alcança a tensão, a rota é ignorada (`EnergyNetHandler.java:55-58`). Com 32 V, o fio de cobre alcança 7 blocos e o cabo de estanho, 31.
- **Corrente demais:** cada ampere acima do limite do fio soma 40 K por tick (`GT:common/blockentity/CableBlockEntity.java:220-234`). O fio parte de 293 K e vira fogo a 3.000 K (`:59,207-213,243-253`). Dois geradores no mesmo fio de cobre o queimam em 68 ticks.
- **Esfriar:** nos ticks sem excesso, perde `(T − 293)^0,35` K, com a temperatura truncada para inteiro (`:266-272`).
- **Tensão demais:** esquenta `ln(diferença de níveis) × 45 + 36,5` K e limita o que passa (`EnergyNetHandler.java:73-88`).
- **Choque:** fio nu com corrente fere quem encosta: `(nível + 1) × corrente média × 4`, com a média do último segundo (`GT:common/block/CableBlock.java:119-151`). Em LV e 1 A são 8 de dano.

## 5. Trefila

- **Por que ela:** a missão a chama de melhor ponto de partida da era elétrica (`Q:low_voltage.json:90-92`), e o texto da era do vapor recomenda curvadora, trefila ou misturador (`Q:steam_age.json:283`).
- **Receita observável:** 1 lingote de cobre, com o circuito programado em 1, vira 2 fios simples em 63 ticks a 7 EU/t, ou 441 EU (`GT:data/recipe/generated/WireRecipeHandler.java:101-107`). A duração é a massa do cobre, 29 + 34 (`GT:common/data/GTElements.java:50`). O pack não a altera.
- **Outras do cobre:** circuito 3 faz 8 fios finos em 189 ticks; circuitos maiores juntam mais lingotes em fios grossos (`:109-128`).
- **Circuito programado:** não se gasta e é escolhido na tela, sem item (`Y:258`).
- **Sem aceleração:** receita ULV não acelera em máquina LV (`GT:api/recipe/OverclockingLogic.java:75-79`).
- **Ciclo:** gasta a entrada ao começar, só se a saída couber; cobra energia a cada tick; entrega ao terminar e já tenta a próxima (`GT:api/machine/trait/RecipeLogic.java:205-240,390-412,507-550`).
- **Sem energia:** o progresso volta a 1 e a máquina espera 60 ticks antes de tentar de novo. Cada falha seguida soma 60 à espera, até 300 (`:276-332`).

## 6. Água e chuva

A turbina e a trefila com energia guardada podem explodir ou pegar fogo com água ao lado ou sob chuva, com 1 chance em 1.000 por tick (`GT:api/machine/feature/IExplosionMachine.java:23-47`, `TieredEnergyMachine.java:59-82`). O pack mantém a regra ligada.

## 7. O que falta entre a chapa de cobre e a trefila

### Receitas do pack

| Peça | Receita | Fonte |
|---|---|---|
| Trefila | 4 motores, 2 cabos de estanho, 2 circuitos, 1 carcaça | `GT:data/recipe/misc/MetaTileEntityLoader.java:804` |
| Turbina | 2 motores, 1 circuito, 1 carcaça, 2 rotores de latão-cobalto, 2 canos enormes de aço, 1 cabo de estanho | `K:gregtech/recipes.machines.js:910-924` |
| Caldeira | `FEF` / `ADA` / `BCB`: 2 hastes de aço (F), 1 chapa de aço negro (E), 2 de aço (A), 1 cadinho (D), 2 canos pequenos de liga de estanho (B), 1 casco com tijolos (C) | `K:gregtech/recipes.machines.js:284-298` |
| Casco com tijolos | `PPP` / `PhP` / `BBB`: 5 chapas de ferro forjado, martelo, 3 blocos de tijolo | `MetaTileEntityLoader.java:435` |
| Bloco de tijolo | `BAB` / `ABA` / `BAB`: 5 tijolos e 4 argamassas dão 4, no lugar da receita do jogo base | `K:minecraft/recipes.js:681` |
| Tijolo cru | 5 bolas de argila e a forma de tijolo dão 3; lascando 5 argilas em três faixas, também 3. Queima a 1399 °C e vira o tijolo do jogo base | `K:tfg/primitive/recipes.clay.js:108`, `clay_knapping/brick.json` do TerraFirmaCraft |
| Cano pequeno | chave, chapa e martelo em linha dão 1 | `GT:data/recipe/generated/PipeRecipeHandler.java:151` |
| Caixa | `PPP` / `PwP` / `PPP`: 8 chapas de aço e a chave | `MetaTileEntityLoader.java:41-42` |
| Carcaça | `PLP` / `CHC`: 2 chapas de **aço vermelho** (P), 1 de aço (L), 2 cabos de estanho (C), 1 caixa (H) | `:61`, com o aço vermelho no lugar do ferro forjado em `K:tfg/ores_and_materials/recipes.alloys.js:11` |
| Cabo de estanho | 1 fio de estanho e 1 placa de borracha, sem forma | `GT:data/recipe/generated/WireRecipeHandler.java` |
| Fio de estanho | 1 chapa de estanho e o alicate dão 1 | `WireRecipeHandler.java:130-134` |
| Motor | 2 cabos de estanho, 4 fios de cobre, 2 hastes, 1 haste magnética | `GT:data/recipe/misc/ComponentRecipes.java:29-36` |
| Circuito | placa de resina, 2 resistores, 2 válvulas, 1 tubo de elétrons, cola, 1 chapa de aço, em montagem do Create | `K:tfg/machines/recipes.components.js:95-107` |

### Materiais ausentes no projeto

Lista de 28/12/2026. A caldeira já se faz inteira. A carcaça também: a borracha do cabo dela ganhou origem na fatia da borracha.

- **Metais:** latão-cobalto.
- **Outros:** resina, cola, papel e haste magnética.
- **Peças:** canos enormes, rotores, motores e circuitos.
- **Aparelhos:** a montagem do Create já existe, com o suporte e o braço mecânico. Falta conferir o que o circuito pede dela.

O que cada uma pede está em [FIRST_MACHINES.md](FIRST_MACHINES.md). O caminho completo é uma era inteira do pack, não uma receita.

### A borracha

É o que separava o projeto da primeira carcaça. O caminho inteiro, com receitas e números, está em [RUBBER.md](RUBBER.md). Em resumo, tudo em `K:tfg/primitive/recipes.rubber.js`:

| Passo | Como | Linhas |
|---|---|---|
| Látex | sangria da seringueira, da figueira-borracha ou da sumaúma, árvores do pack: 3, 2 e 4 mB, com calor mínimo de 8, 4 e 12 °C e tronco natural | 6-39 |
| Látex vulcanizado | 1000 mB de látex e 1 pó de enxofre na panela, 1200 ticks a 300 °C | 139-141 |
| Polpa de borracha crua | 250 mB na câmara de vácuo do Vintage Improvements, em modo de pressão e com a bacia aquecida | 158-161 |
| Lingote de borracha | 3 polpas e 4 pós de enxofre na fornalha de ligas, a 7 EU/t por 100 ticks | 132-136 |

A câmara de vácuo é uma máquina movida a eixo, e a fornalha de ligas pode ser a de vapor de alta pressão, que o pack monta em `K:gregtech/recipes.machines.js:385`. Ou seja, a primeira máquina elétrica pede antes a força mecânica do Create. Os reatores do mesmo arquivo são outros caminhos, mais adiante.

### O elo que já dá para fazer: fio de cobre à mão

A chapa e um alicate viram 1 fio simples (`WireRecipeHandler.java:130-134`). O alicate pode ser de cobre (`KS:tfg/materials/material_modification.tools.js:22-41,263-264`), e a bigorna faz todas as peças dele:

| Peça | De | Últimos golpes | Fonte |
|---|---|---|---|
| 2 hastes | 1 lingote | estirar | `K:tfg/ores_and_materials/recipes.material_tag_prefixes.js:301` |
| Mola pequena | 1 haste | batida; antes, dobrar duas vezes | `:553` |
| Ponta de chave de fenda | 1 lingote | estirar; antes, bater duas vezes | `K:tfg/ores_and_materials/recipes.material_tfc.js:183` |
| Cabeça de alicate | 1 lingote duplo | estirar; antes, bater duas vezes | `:201` |

- **Chave de fenda:** ponta e uma haste qualquer, sem forma (`K:tfg/ores_and_materials/recipes.material_tools.js:79-86`).
- **Alicate:** ` AD` / `CBC`, com cabeça, chave de fenda, duas hastes e a mola (`:67-78`).
- **Custo:** 5 lingotes no primeiro alicate e 2 por fio, contra meio lingote por fio na trefila.

## 8. Caminho escolhido

1. Caldeira de alta pressão, turbina, fio de cobre nu e trefila, com os números do pack.
2. Fio de cobre alcançável no jogo, pela bigorna e pelo alicate.
3. Caldeira com a receita do pack, desde 28/12/2026. Turbina e trefila continuam sem receita, só por comando ou modo criativo, até existirem as peças. Uma receita provisória esconderia a distância que falta.
4. Fio e cabo de estanho, caixa e carcaça com a receita do pack. A borracha tem origem desde a [fatia dela](RUBBER.md).

Hoje se fabricam os fios nus de cobre e de estanho, o cabo de estanho e a carcaça. O de cobre serve em baixa tensão, mas cobra por isso: com um bloco de fio, a caldeira no topo entrega 6,6 EU/t dos 7 que a trefila pede. Encostada na turbina, sem fio, ela sustenta a máquina.

### Fora desta etapa

Cinza e cano de vapor; água destilada; cabo de cobre; médias tensões, explosão e calor por tensão demais; fios grossos e finos; explosão por chuva ou água ao lado; frente da máquina para cima ou para baixo; a carcaça como bloco de energia, que no GregTech passa 32 V e 1 A pela frente (aqui ela é só ingrediente e enfeite); canos que levam fluido (o cano pequeno é só ingrediente).
