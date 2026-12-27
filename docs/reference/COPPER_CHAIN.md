# Cadeia do cobre: do graveto à ferramenta

Referência de comportamento para reimplementação nativa. Dados legíveis por máquina em [`copper_chain.json`](copper_chain.json) (padrões completos, combustíveis, receitas e vetores de teste).

- **Data da extração:** 26/12/2026.
- **Método:** leitura de código e dados. Nada foi confirmado executando o jogo.
- **Unidades:** 20 ticks = 1 s; temperaturas em °C; fluidos em mB; `C` = capacidade térmica do item.

## Fontes e siglas

| Sigla | Fonte | Versão |
|---|---|---|
| `J:` | `TerraFirmaGreg-Team/Core-Modern`, `src/main/java/net/dries007/tfc/` | tag 0.9.38, `a6ae9488` |
| `D:` | mesmo repositório, `src/main/resources/data/tfc/` | idem |
| `C:` | mesmo repositório, `src/main/java/su/terrafirmagreg/core/` | idem |
| `K:` | `TerraFirmaGreg-Team/Modpack-Modern`, `kubejs/` | dev, `61f5a474` |
| `TOML` | mesmo repositório, `defaultconfigs/tfc-server.toml` | idem |
| `W:` | `TerraFirmaCraft/TerraFirmaCraft`, `resources/`, gerador dos dados do TFC | tag v3.2.23, `5170d84a` |
| `GT:` | `GregTechCEu/GregTech-Modern`, `src/main/java/com/gregtechceu/gtceu/` | v7.5.3-1.20.1, `91a79b8a` |

**Onde está o TFC do pack.** O `pakku-lock.json` não lista o TerraFirmaCraft. O `CHANGELOG.md:443-444` informa que ele foi bifurcado, e o código do fork está dentro do Core-Modern. A última versão upstream citada é a 3.2.23 (`CHANGELOG.md:977`). Comparei o fork com a tag upstream v3.2.23 (`5170d84a`):

- **Dados:** 2.283 arquivos comparados. Só divergem uma tag de lascamento (`any_knapping`) e dois `item_heats` exclusivos do fork. As pastas `recipes/anvil` e `recipes/fire_clay_knapping` ficaram fora dessa comparação.
- **Código:** calor, receitas de aquecimento e moldagem, vaso, fogueira e ligas são equivalentes.

Por isso, "TFC puro" abaixo significa dados e padrões de configuração do fork, antes do KubeJS e do `tfc-server.toml` do pack. Os mixins do Core-Modern não alteram a lógica de calor, forno de cova, fogueira ou moldagem.

O pacote de servidor tem seu próprio `tfc-server.toml` (`.pakku/server-overrides/defaultconfigs/`). Ele só difere do de cliente em `enableNetherPortals` e `foodDecayModifier`, portanto os números daqui valem para ambos.

## 1. Lascamento de pedra

### TFC puro

- **Grade:** 5×5, começa cheia; cada clique remove uma célula (`J:util/KnappingPattern.java:17-18`, `J:common/container/KnappingContainer.java:71`).
- **Comparação:** testa todas as translações e o espelho horizontal. Não há rotação nem espelho vertical. Células fora do padrão devem ser iguais a `outside_slot_required`, cujo padrão é `true` = mantidas (`KnappingPattern.java:23,153-205`).
- **Consumo da pedra:** exige 2 na mão e consome 1 no primeiro clique, mesmo que o jogador desista (`D:tfc/knapping_types/rock.json`, `KnappingContainer.java:74-81`).
- **Um resultado por abertura:** depois da retirada, a grade fica vazia.

Padrões de pedra (`D:recipes/rock_knapping/*.json`, todos com `outside_slot_required = false`; `X` = mantida, `.` = removida):

```text
machado   martelo   enxada    dardo     faca   pá
.X...     XXXXX     XXXXX     XXX..     X.     XXX
XXXX.     XXXXX     ...XX     XXXX.     XX     XXX
XXXXX     ..X..               XXXXX     XX     XXX
XXXX.                         .XXX.     XX     XXX
.X...                         ..X..     XX     .X.
```

Há variantes que rendem 2 cabeças: duas de enxada e três de faca (no JSON). No JSON, a célula removida é um espaço.

- **Montagem:** receita em forma, cabeça em cima de `#forge:rods/wooden` (`D:recipes/crafting/stone/*.json`).
- **Resultado:** cada forma existe para quatro categorias de rocha (`tfc:stone/<forma>_head/<categoria>`).

### Alterado pelo TFG

- As cabeças por categoria de machado, martelo, enxada, faca e pá são removidas. Em seu lugar há uma única `gtceu:stone_*_head` por forma, com os **mesmos padrões**, feita com qualquer rocha de `#tfc:rock_knapping` (`K:server_scripts/tfg/primitive/recipes.knapping.js:9-292`).
- O dardo de pedra por categoria **não** é removido.
- Há lascamento de sílex (exige 2, consome 1) para machado, enxada, faca, pá e espada (`K:server_scripts/tfc/data.js:162`).
- **Montagem:** receita sem forma, cabeça + `#forge:rods` (qualquer haste, não só madeira). Copia bônus de forja e calor (`K:server_scripts/tfg/ores_and_materials/recipes.material_tools.js:80-85`).

## 2. Pedras soltas e gravetos

### TFC puro

| Categoria (`J:common/blocks/rock/Rock.java:38-57`) | Rochas |
|---|---|
| Ígnea intrusiva | granito, diorito, gabro |
| Ígnea extrusiva | riolito, basalto, andesito, dacito |
| Sedimentar | folhelho, argilito, calcário, conglomerado, dolomito, sílex córneo (chert), giz |
| Metamórfica | quartzito, ardósia, filito, xisto, gnaisse, mármore |

- **Pedra solta:** bloco com contagem de 1 a 3; derruba a mesma quantidade (`J:common/blocks/rock/LooseRockBlock.java:38`, `D:loot_tables/blocks/rock/loose`).
- **Graveto no chão:** 1 `minecraft:stick`. **Sílex no chão:** 1 (`D:loot_tables/blocks/groundcover`).
- **Folhas (carvalho):** 1–2 gravetos com 20 % de chance usando ferramenta afiada, 5 % sem ela (`D:loot_tables/blocks/wood/leaves/oak.json`).
- **Palha:** 1 bloco de sapê rende 4 (`D:recipes/crafting/straw.json`).
- **Onde se clica:** a tela de lascamento só abre clicando no ar; no chão, o clique coloca a pedra (`J:util/InteractionManager.java:384`).

Densidade no terreno, por chunk (`W:world_gen.py:915-930`). Cada tentativa sorteia um lugar e falha se ele estiver ocupado:

| Peça | Onde | Frequência | Tentativas | Raio |
|---|---|---|---:|---:|
| Pedra solta | todo bioma, depois da vegetação e antes da neve | todo chunk | 8 | 7 |
| Graveto | floresta | 1 a cada 3 chunks | 20 | 15 |
| Graveto | praia | 1 a cada 2 chunks | 18 | 15 |

### Alterado pelo TFG

- Pedra endurecida derruba 1–4 pedras soltas, ou pedregulho se quebrada com martelo (`K:server_scripts/tfg/natural_blocks/loot.stones.js:8-26`).

## 3. Fogo

### Acendedor (TFC puro, sem mudança no TFG)

- **Receita:** dois `#forge:rods/wooden` em diagonal (`D:recipes/crafting/firestarter.json`). Durabilidade 8 (`J:common/items/TFCItems.java:208`).
- **Uso:** 72 ticks; o efeito ocorre no último. Cada uso gasta 1 de durabilidade, com ou sem sucesso (`J:common/items/FirestarterItem.java:69-74,159-162`).
- **Materiais jogados no chão**, em uma caixa que vai de −0,5 a +1,5 em x/z e 1 de altura sobre o bloco: pelo menos **3 gravetos** e **1 tora**. Acendalha (kindling) é opcional (`:77-103`).
- **Chance** (`:63,105-106`, `J:config/ServerConfig.java:294`):

```text
p = 0,5 × (0,3 se chove) + min(0,1 × acendalhas, 0,5)
```

- **Sucesso:** destrói inteiras todas as pilhas de graveto e acendalha e a pilha de tora usada, mesmo se houver sobra. Uma tora vai para o primeiro slot e a fogueira nasce acesa (`:108-122`).
- **Falha:** nada é consumido além da durabilidade.
- **Sem esses materiais:** acende o bloco clicado **sem sorteio** (`:132`). É assim que se acende forno de cova, fogueira apagada e pilha de carvão.

O TFG só amplia as tags de acendalha e de toras (`K:server_scripts/tfc/tags.js:496-513`).

### Fogueira (TFC puro, lógica igual no TFG)

- **Slots:** 0–3 combustível (1 item cada, queima o 0), 4 entrada, 5–6 saída (`J:common/blockentities/AbstractFirepitBlockEntity.java:334-338`).
- **Queima:** 1 tick de combustível por tick; 2 com fole ou chuva (`:90-95`).
- **Aquecimento do aparelho:** 1 °C/tick até o alvo; com ar, +2 e −0,5 °C/tick (`J:common/capabilities/heat/HeatCapability.java:141-155`).
- **Alvo** (`HeatCapability.java:157-177`):

```text
alvo = T_combustível + min(4 × ticks_de_ar, 600, 0,5 × T_combustível) − (300 se chove), mínimo 0
```

- **Fole:** +200 ticks de ar por uso, máximo 600 (`J:common/blockentities/BellowsBlockEntity.java:37-38`).

Não há temperatura máxima fixa: ela depende do combustível. A melhor tora chega a 762 °C e o feixe de gravetos a 900 °C, abaixo dos 1080 °C do cobre. Com fole constante, a nogueira-americana chegaria a 1143 °C, valor calculado pela fórmula e não observado.

### Combustíveis (`D:tfc/fuels/*.json`)

| Combustível | Duração (ticks) | Temperatura (°C) |
|---|---:|---:|
| Carvalho | 2250 | 728 |
| Bétula | 1750 | 652 |
| Pinho | 1250 | 627 |
| Bordo | 2000 | 745 |
| Nogueira-americana (hickory) | 2000 | 762 |
| Feixe de gravetos | 600 | 900 |
| Turfa | 2500 (TFG: 2000) | 600 (TFG: 627) |
| Carvão vegetal | 1800 | 1350 |
| Linhito | 2200 | 1350 |
| Carvão mineral / betuminoso | 2200 | 1415 |

O JSON traz as 20 madeiras e os acréscimos do TFG (coque, blocos e pós de carvão, madeiras extras; `K:server_scripts/tfc/data.js:36-84`).

## 4. Sistema de calor

### Estado e fórmulas (iguais no TFC e no TFG)

O item guarda a temperatura (`float`) e o tick de calendário da última atualização (`long`). A temperatura atual é calculada na leitura (`J:common/capabilities/heat/HeatHandler.java:32-69`).

```text
Resfriamento:  T(agora) = max(0, T0 − Δticks × k_resfria / C)
addTemp:       T' = min(alvo, T + (k_resfria − 1 + m × k_aquece) / C)     (m padrão = 3)
               só grava se T' > T
```

Referências: `HeatCapability.java:186-194` e `:196-215`. Com `m = 3`, o ganho líquido é **2/C por tick**, porque o resfriamento de 1 tick já foi descontado na leitura. `adjustTempTowards` move até 1 °C/tick (× `k_aparelho`) sem ultrapassar o alvo (`:105-130`).

Mudar a capacidade térmica primeiro fixa a temperatura atual e só depois troca `C`, para não haver salto (`HeatHandler.java:130-138`).

| Configuração | TFC puro (`ServerConfig.java`) | TFG (`TOML`) |
|---|---:|---:|
| `deviceHeatingModifier` | 1 (`:560`) | 1 (`:653`) |
| `itemHeatingModifier` | 1 (`:561`) | 1 (`:657`) |
| `itemCoolingModifier` | **0,8** (`:562`) | **0,5** (`:661`) |

### Faixas (`J:common/capabilities/heat/Heat.java:20-30`)

| Faixa | °C | Faixa | °C |
|---|---|---|---|
| Warming | 1–80 | Orange | 930–1100 |
| Hot | 80–210 | Yellow | 1100–1300 |
| Very Hot | 210–480 | Yellow White | 1300–1400 |
| Faint Red | 480–580 | White | 1400–1500 |
| Dark Red | 580–730 | Brilliant White | 1500 ou mais |
| Bright Red | 730–930 | | |

### Capacidades e temperaturas de trabalho do cobre

Cobre: **forja a partir de 648 °C**, **solda a partir de 864 °C** nos dois casos.

| Item | `C` no TFC (`D:tfc/item_heats/`) | `C` no TFG (`K:server_scripts/gregtech/data.js:34-113`) |
|---|---:|---:|
| Lingote | 2,857 | 1,429 (conflito, ver abaixo) |
| Lingote duplo | 5,714 | 2,875 |
| Minério pequeno | 1,143 | 1,143 (sem definição nova) |
| Minério pobre/normal/rico | 1,143 | 1,429 (conflito, ver abaixo) |
| Cabeças de ferramenta (maioria) | 2,857 | 1,429 |
| Lâmina de espada | 5,714 | 2,875 |

**Conflito não resolvido.** No TFG, lingote e minério graduado casam com duas definições ao mesmo tempo, a do TFC e a do KubeJS. O código usa a primeira encontrada, e a ordem vem de um mapa hash. A leitura do código não permite dizer qual vence.

**Mão quente:** o mod TFC Hot or Not faz itens a 500 °C ou mais queimarem e serem jogados, salvo com pinça ou luva (`config/tfchotornot-common.toml`).

## 5. Cerâmica

### TFC puro

- **Argila:** toda peça usa **5** unidades. Elas são consumidas ao retirar o resultado, ou ao fechar a tela com resultado pronto (`D:tfc/knapping_types/clay.json`, `KnappingContainer.java:100-114,165-179`).
- **Cadinho e molde de lingote refratário:** usam **5 argilas refratárias** (`D:recipes/fire_clay_knapping/`).

Padrões principais (`D:recipes/clay_knapping/*.json`; os moldes de pá, faca, picareta e outros estão no JSON):

```text
vaso    molde de lingote (×2)   molde de machado   molde de martelo   cadinho (refratária)
.XXX.   XXXX                    X.XXX              XXXXX              X...X
XXXXX   X..X                    ....X              .....              X...X
XXXXX   X..X                    .....              .....              X...X
XXXXX   X..X                    ....X              XX.XX              X...X
.XXX.   XXXX                    X.XXX              XXXXX              XXXXX
```

**Forno de cova** (`J:common/blockentities/PitKilnBlockEntity.java`, `J:common/blocks/devices/PitKilnBlock.java`):

- **Montagem:** até 4 itens colocados no chão, depois **8 palhas** e **8 toras**, uma por clique (`:42-43`).
- **Estrutura:** 4 lados sólidos e não inflamáveis e chão sólido (`:113-126`).
- **Duração:** **8000 ticks**, ou 6 min 40 s (`ServerConfig.java:372`).
- **Curva** (`:296-319`): `T(t) = 1400 × clamp(1,125 × t / 8000, 0, 1)`. Passa de 1399 °C no tick 7107.
- **Queima da cerâmica:** todas as peças ficam prontas a **1399 °C** (`D:recipes/heating/`).
- **Falha:** estrutura quebrada, ou outro bloco no lugar do fogo acima, perde palha e toras. As peças continuam cruas (`:49-72`).
- **Vizinhos:** acende também os fornos nas 4 diagonais (`:246-254`).

### Alterado pelo TFG

- Duração e temperatura iguais (`TOML`).
- Toda peça crua também pode ser queimada em fornalha comum (`K:server_scripts/tfg/primitive/recipes.clay.js:17-63`).
- Novos moldes de haste, pepita, engrenagem pequena, fuso e lampião (`recipes.knapping.js:338-386`).

## 6. Cobre: fusão e moldagem

### Metal

| Propriedade | Valor | Fonte |
|---|---|---|
| Ponto de fusão | **1080 °C** | `D:tfc/metals/copper.json` |
| Calor específico | **0,00857 por mB** | idem |
| Nível | 1 | idem |
| Fluido | TFC `tfc:metal/copper`; TFG `gtceu:copper` | idem; `K:server_scripts/gregtech/data.js:122` |

### Rendimento por peça (mB, a 1080 °C)

| Minério | Pequeno | Pobre | Normal | Rico |
|---|---:|---:|---:|---:|
| **TFC:** cobre nativo, malaquita, tetraedrita | 10 | 15 | 25 | 35 |
| **TFG:** cobre nativo (100 %) | 16 | 24 | 36 | 48 |
| **TFG:** malaquita, tetraedrita, bornita (90 %) | 16 | 21 | 31 | 42 |
| **TFG:** calcopirita (85 %) | 16 | 19 | 30 | 40 |
| **TFG:** calcocita (95 %) | 16 | 22 | 33 | 45 |

- **TFC:** `D:recipes/heating/ore/*.json`.
- **TFG:** base 24/36/48 em `K:server_scripts/tfg/ores_and_materials/recipes.material_ores.js:171,243,308`, pequeno fixo em `:29`, percentuais em `K:startup_scripts/tfg/materials/material_modification.tfc.js:47-51`.
- **Arredondamento** (`K:startup_scripts/tfc/constants.js:312-316`): `v = base × pct / 100` (para pct ≤ 100); se `v` é par, usa `v`; senão usa `round(v) − 1`.

### Capacidades (mB)

| Recipiente | TFC puro | TFG |
|---|---:|---:|
| Lingote | **100** | **144** |
| Moldes em geral | 100 | 144 |
| Moldes de espada e maça | 200 | 288 |
| Vaso pequeno | 3000 | 3024 |
| Cadinho | 4000 | 4608 |

Fontes: `ServerConfig.java:377,516-536`; `TOML:170,530,543-595`.

### Vaso pequeno (`J:common/items/VesselItem.java`)

- 4 slots, até 16 itens cada, tamanho máximo *small* (`:66,254-257,296-299`). Lingotes são *large* e não cabem.
- `C = 1,2 + 0,7 × Σ(Cᵢ·nᵢ) + 0,3 × Σ(Cᵢ·nᵢ)/Σnᵢ`; com liga, soma `calor específico × (1 + 0,7 × (mB − 1))` (`:525-554`).
- Sem metal, só abre e só recebe itens a exatamente 0 °C. Acima disso, avisa "Too hot to open!" (`:59-63,161-166`).
- Ao atingir 1080 °C, os itens viram metal líquido dentro do vaso. O que passar da capacidade se perde (`:462-501`).
- **Liga:** mistura proporcional dos metais. Proporção fora de qualquer receita vira metal desconhecido (funde a 400 °C). Bronze: TFC 88–92 % cobre e 8–12 % estanho; TFG 70–80 % e 20–30 % (`D:recipes/alloy/bronze.json`, `K:server_scripts/tfc/recipes.metals.js:10-13`).

### Verter, esfriar e desmoldar

- Do vaso para o molde: **1 mB por tick**, só com o metal líquido. O molde recebe a temperatura por média ponderada (`J:common/container/MoldLikeAlloyContainer.java:47-76`).
- Molde: `C = 1,2 + 0,00857 × mB` (`J:common/items/MoldItem.java:409-422`). Só esvazia líquido e só desmolda sólido, isto é, abaixo de 1080 °C. O item sai com a temperatura do molde.
- O molde cheio **não** precisa estar frio: basta estar abaixo do ponto de fusão.

| Chance de quebrar o molde | TFC puro (`D:recipes/casting/`) | TFG (`K:.../recipes.materials.js:163`) |
|---|---:|---:|
| Lingote, molde comum | 0,1 | 0,1 |
| Lingote, molde refratário | 0,01 | 0,01 |
| Cabeças de ferramenta | **1 (sempre quebra)** | **0,1** |

### Forja de carvão vegetal (`J:common/blockentities/CharcoalForgeBlockEntity.java`)

- Nasce de uma pilha de carvão com **7 ou mais camadas**, com paredes e fundo isolantes, espaço livre acima e ao menos uma posição com céu visível, até 2 blocos na horizontal (`J:common/blocks/devices/CharcoalForgeBlock.java:57-73`).
- Começa com 200 ticks a 500 °C e depois consome combustível (`:248-253`).
- Com carvão vegetal chega a **1350 °C** sem fole, acima do ponto de fusão. Com ar, até 1950 °C.
- 5 slots de combustível, 5 de entrada e 4 para recipientes de fluido.

### Carvoaria (TFC puro, sem mudança no TFG)

Fontes: `J:common/blocks/devices/BurningLogPileBlock.java:28-140`, `J:common/blockentities/BurningLogPileBlockEntity.java:22-120`, `J:common/blockentities/LogPileBlockEntity.java:28-101`, `J:util/InteractionManager.java:285-345`.

- **Pilha:** 4 espaços de 4 toras, 16 no total. Nasce ao clicar **agachado** com uma tora em chão firme. Agachado sobre ela, entram todas as que couberem; se estiver cheia, nasce outra ao lado. Sem agachar, entra uma. Quebrar devolve tudo.
- **Acender:** isqueiro, acendedor ou fogo encostado. Acesa, a pilha não devolve mais as toras.
- **Tampa:** ao acender e a cada tick aleatório, confere os seis lados. Pilha de toras vizinha pega fogo 30 ticks depois. No ar, nasce fogo. Bloco que queima ou sem face firme dá 1 chance em 7 de a pilha virar fogo e se perder.
- **Tempo:** mais de `charcoalTicks` = **18 000 ticks** (15 min), valor mantido pelo pack (`TOML:154`).
- **Rendimento por bloco:** `toras × (0,25 + 0,25 × sorteio)`, arredondado para baixo e limitado a 8. Uma pilha cheia rende de 4 a 7.
- **Fim:** o bloco do topo resolve a coluna inteira. Soma o carvão, completa a pilha de carvão que houver embaixo e enche os blocos de baixo para cima, 8 camadas em cada. O que sobrar vira ar.

### Cadinho (`J:common/blockentities/CrucibleBlockEntity.java`)

- 9 entradas e 1 saída. Segue a temperatura da fonte abaixo a 1 °C/tick. Aquece itens com `m = 2 + 0,0025 × T` (`:78,101`).
- Enche o molde de saída a 1 mB/tick (`:155-165`).

## 7. Ferramentas de cobre

### Obtenção

- **Fundida:** líquido no molde da forma, 100 mB no TFC e 144 mB no TFG (espada e maça: o dobro).
- **Na bigorna:** lingote de cobre a 648 °C ou mais, nível 1 (espada e maça: lingote duplo). Só a forja dá bônus.

| Cabeça | Regras no TFC (`D:recipes/anvil/`) | TFG (`K:.../recipes.material_tfc.js:148-262`) |
|---|---|---|
| Machado | punch último, hit penúltimo, upset antepenúltimo | igual |
| Picareta | punch último, bend não último, draw não último | igual |
| Pá | punch último, hit não último | igual |
| Enxada | punch último, hit não último, bend não último | igual |
| Martelo | punch último, shrink não último | igual |
| Serra | hit último, hit penúltimo | igual |
| Faca | hit último, draw penúltimo, draw antepenúltimo | punch último, bend não último, draw não último |
| Foice | hit último, draw penúltimo, bend antepenúltimo | punch último, bend não último, draw não último |
| Espada | hit último, bend penúltimo, bend antepenúltimo | punch último, bend não último, draw não último |

- **Montagem no TFC:** cabeça sobre graveto, copia o bônus de forja (`D:recipes/crafting/metal/<forma>/copper.json`).
- **Montagem no TFG:** igual à da pedra (seção 1).

### Atributos no TFC puro

| Material (`J:common/TFCTiers.java:25-30`) | Durabilidade | Velocidade | Nível | Dano do nível |
|---|---:|---:|---:|---:|
| Cobre | 600 | 5,25 | 1 | 3,25 |
| Ígnea intrusiva | 60 | 4,7 | 0 | 2,0 |
| Ígnea extrusiva | 70 | 4,7 | 0 | 2,0 |
| Sedimentar | 50 | 4,0 | 0 | 2,0 |
| Metamórfica | 55 | 4,35 | 0 | 2,0 |

Dano do item = multiplicador × dano do nível, sem o 1 de base do jogador (`J:common/items/ToolItem.java:30-33`, `J:util/Metal.java:526-550`). Exemplos em cobre: picareta 3,25; machado 4,875; pá 2,84; faca 1,95.

### Atributos no TFG

As ferramentas passam a ser do GregTech. Material (`K:startup_scripts/tfg/materials/material_modification.tools.js:227-264`):

| Material | Velocidade | Ataque | Durabilidade | Nível |
|---|---:|---:|---:|---:|
| Pedra | 1,2 | 0,1 | 48 | 1 |
| Sílex | 1,5 | 0,25 | 120 | 1 |
| Cobre | 2,0 | 0,25 | **660** | 2 |

Cobre com os valores por tipo de ferramenta (`GT:api/item/IGTTool.java:248-300`, `GT:api/item/tool/GTToolType.java:45-247`, eficiência base padrão 4 em `ToolDefinitionBuilder.java:50`):

| Ferramenta | Velocidade | Ataque | Durabilidade |
|---|---:|---:|---:|
| Picareta | 6,0 | 1,25 | 660 |
| Pá | 6,0 | 1,75 | 660 |
| Machado | 4,0 | 5,25 | 660 |
| Martelo | 6,0 | 1,25 | 660 |
| Faca | 6,0 | 0,25 | 660 |
| Foice | 6,0 | 5,25 | 1980 |
| Espada | 6,0 | 3,25 | 660 |

Pedra, pela mesma conta. Não há picareta de pedra: quem quebra rocha nessa fase é o martelo, que colhe `mineable/pickaxe`. A velocidade de ataque é a do tipo de ferramenta:

| Ferramenta | Velocidade | Ataque | Velocidade de ataque | Durabilidade |
|---|---:|---:|---:|---:|
| Machado | 3,2 | 5,1 | −3,2 | 48 |
| Pá | 5,2 | 1,6 | −3,0 | 48 |
| Enxada | 5,2 | 0 | −1,0 | 48 |
| Martelo | 5,2 | 1,1 | −2,8 | 48 |
| Faca | 5,2 | 0,1 | +3,0 | 48 |

Picareta de prospecção, cinzel, dardo e maça **continuam sendo itens do TFC**, com os atributos do TFC.

## 8. O que o TerraFirmaGreg muda

| Tema | TFC puro | TFG |
|---|---|---|
| Unidade de lingote | 100 mB | 144 mB |
| Resfriamento de itens | 0,8 | 0,5 (37,5 % mais lento) |
| Cabeças de pedra | uma por categoria de rocha | uma genérica do GregTech |
| Ferramentas de cobre | itens do TFC | itens do GregTech (exceto quatro) |
| Molde de cabeça | quebra sempre | quebra em 10 % |
| Fluido do cobre | `tfc:metal/copper` | `gtceu:copper` |
| Bronze | 88–92 % Cu | 70–80 % Cu |

- **Receitas removidas:** todas as `tfc:casting`, `tfc:welding`, `tfc:heating/metal/*` e `tfc:heating/ore/*`, recriadas a partir dos materiais do GregTech (`K:server_scripts/tfc/recipes.js:14`, `recipes.removes.js:6-8`).
- **Minério:** os veios usam blocos `gtceu:<rocha>_<minério>_ore`. A queda é uma peça bruta por peso: rica 20, normal 60, pobre 20; mais 20 % de pó da rocha e 5 % de pó minúsculo (`K:server_scripts/tfg/ores_and_materials/loot.ores.js:67-84`). As peças continuam sendo os itens `tfc:ore/*` (`C:common/tfgt/material/TFGMaterialHandler.java:292-328`). No TFC puro, o bloco já tem graduação e derruba 1 peça do seu grau.
- **Cobre de superfície:** `surface_native_copper` em rochas extrusivas, y −20 a −5 projetado na superfície, raridade 70, densidade 0,2 (`K:data/tfg/worldgen/configured_feature/earth/vein/surface_native_copper.json`).
- **Caminhos paralelos:** o minério bruto também vira lingote ou pepitas direto na fornalha comum (`recipes.material_ores.js:46-69`). Outros caminhos: moinho manual, extrusora e Create.

## 9. Persistência (NBT)

| Objeto | Campos | Fonte |
|---|---|---|
| Calor do item (`tfc:item_heat`) | `ticks` long, `heat` float | `HeatHandler.java:101-125` |
| Vaso | calor + tag do item `inventory`, `alloy` | `VesselItem.java:511-513,560-563` |
| Liga | `maxUnits` int, `totalUnits` int, `contents` {metal: double} | `J:util/Alloy.java:202-240` |
| Molde | calor + tag do item `tank` {`FluidName`, `Amount`}; ausente se vazio | `MoldItem.java:401-405,424-436` |
| Fogueira | `temperature` float, `burnTicks` int, `airTicks` int, `burnTemperature` float, `lastPlayerTick` long, `dirtiness` float, `lastMaxBurnTicks` int, `ash` int, `inventory` | `AbstractFirepitBlockEntity.java:176-204` |
| Forno de cova | `isLit` bool, `litTick` long, `strawItems`, `logItems`, `isHoldingLargeItem` bool, `rotation1`–`rotation4` float, `inventory` | `PitKilnBlockEntity.java:146-164`, `PlacedItemBlockEntity.java:206-221` |
| Forja | `temperature` float, `burnTicks` int, `airTicks` int, `burnTemperature` float, `lastPlayerTick` long, `inventory` | `CharcoalForgeBlockEntity.java:263-282` |
| Cadinho | `temperature` float, `targetTemperature` float, `targetTemperatureStabilityTicks` int, `empty` bool, `lastUpdateTick` long, `inventory` {`inventory`, `alloy`} | `CrucibleBlockEntity.java:277-296,363-376` |
| Pilha de toras em queima | `logs` int | `BurningLogPileBlockEntity.java:40-51` |

- **Gravação do calor:** se a temperatura atual é ≤ 0, grava 0/0. Senão grava os valores armazenados, sem recalcular (`HeatHandler.java:104-116`).
- **Tempo fora do chunk:** fogueira e forja consomem combustível pelo salto de calendário ao recarregar. Se ele acaba, apagam e zeram a temperatura dos itens (`HeatCapability.java:242-276`, `CharcoalForgeBlockEntity.java:194-217`). O forno de cova deriva tudo de `litTick`.

## 10. Bigorna, solda e bônus de forja

Lidos em `J:common/blockentities/AnvilBlockEntity.java`, `J:common/capabilities/forge/`, `J:common/recipes/AnvilRecipe.java` e `WeldingRecipe.java`, com as receitas do pack em `K:server_scripts/tfg/ores_and_materials/recipes.material_tag_prefixes.js` e `recipes.material_tfc.js`.

### Níveis

- **Bigorna de pedra, nível 0:** martelo na face de cima de rocha ígnea bruta ou endurecida, com ar em cima e sem cinzel na outra mão (`RockConvertableToAnvilBlock.java`). O pack acrescenta a pedra-negra (`K:server_scripts/tfg/events.js:128-144`). Tem 14 px de altura e solta de 1 a 4 pedras.
- **Bigorna de cobre, nível 1:** 7 lingotes duplos, `XXX/ X /XXX`. Equivale a 14 lingotes, ou 2 016 mB.
- **Cobre tem nível 1** (`K:startup_scripts/tfg/materials/material_modification.tfc.js:15`). Forjar pede o nível do metal; soldar pede um a menos. Logo, **a bigorna de pedra só solda cobre; para forjá-lo é preciso a de cobre**.

### Golpes

| Golpe | Trabalho | Golpe | Trabalho |
|---|---:|---|---:|
| Batida leve | −3 | Perfurar | +2 |
| Batida média | −6 | Dobrar | +7 |
| Batida forte | −9 | Recalcar | +13 |
| Estirar | −15 | Encolher | +16 |

- A barra vai de 0 a 150. Fora dela, a peça se perde.
- Com trabalho 0 e sem golpes, um golpe negativo é recusado.
- Cada golpe pede martelo (no espaço da bigorna ou na mão), peça a 648 °C ou mais, e gasta 1 de durabilidade.
- **Fim:** o trabalho igual ao alvo (margem 0, `TOML:187`) e as regras cumpridas nos três últimos golpes. "Batida" vale para as três.
- **Alvo:** `40 + sorteio(74)`, de 40 a 113, tirado da semente do mundo e do nome da receita (`AnvilRecipe.computeTarget`). É o mesmo para todos no mesmo mundo.
- O item guarda trabalho, alvo, receita e os três últimos golpes. Tirado sem nenhum golpe, esquece a receita.
- Se só uma receita serve, ela é escolhida sozinha. O resultado mantém o calor da peça.

### Receitas de cobre no pack usadas aqui

| Resultado | Entrada | Regras | Bônus |
|---|---|---|---|
| Chapa | lingote duplo | batida último, penúltimo e antepenúltimo | não |
| Cabeça de picareta | lingote | perfurar último, dobrar não último, estirar não último | sim |
| Cabeça de machado | lingote | perfurar último, batida penúltimo, recalcar antepenúltimo | sim |
| Cabeça de pá | lingote | perfurar último, batida não último | sim |
| Cabeça de enxada | lingote | perfurar último, batida não último, dobrar não último | sim |

O pack tem ainda haste, parafusos, anéis, folhas, engrenagem, chapa dupla, armadura e as outras cabeças.

### Solda

- Agachado com o martelo, ou pelo botão do mod TFC Weld Button, que vem no pack.
- Dois lingotes de cobre a 864 °C ou mais e 1 fundente dão um lingote duplo. O resultado fica com a maior das duas temperaturas. A solda não gasta o martelo.
- **Fundente:** 1 pedra de `#tfc:fluxstone` + martelo dá 2, com desgaste do martelo (`D:recipes/crafting/flux.json`). O pack mantém e põe o espeleotema na tag (`K:server_scripts/tfc/tags.js:483`).

### Bônus

Razão entre golpes dados e o mínimo calculado (`ForgeRule.calculateOptimalStepsToTarget`), com os limites de `TOML:191-215`:

| Razão | Nome | Velocidade | Poupa desgaste | Dano |
|---|---|---:|---:|---:|
| menor que 1,5 | perfeito | 1,8× | 50% | 1,5× |
| menor que 2 | excelente | 1,6× | 37,5% | 1,375× |
| menor que 5 | bom | 1,4× | 25% | 1,25× |
| menor que 10 | modesto | 1,2× | 12,5% | 1,125× |

A montagem da ferramenta copia o bônus e o calor da cabeça.

### O que derrete na forja

Uma peça que chega a 1080 °C vira líquido e entra nos recipientes da forja, na ordem. O que não couber **se perde** (`CharcoalForgeBlockEntity.handleInputMelting`, `Helpers.mergeOutputFluidIntoSlot`).

## Vetores de teste derivados

Calculados por este projeto com as fórmulas acima, **não observados em jogo**. A lista completa está em `derived_test_vectors` no JSON.

| Caso | TFC puro | TFG |
|---|---:|---:|
| 1080 °C, `C` = 2,857, após 100 ticks | 1052,00 °C | 1062,50 °C |
| 100 °C, `C` = 1,429, um `addTemp` com `m` = 3 | 101,96 °C | 101,75 °C |
| Molde de lingote cheio: resfriamento por tick | 0,389 °C | 0,205 °C |
| Menor quantidade de cobre nativo pequeno para 1 lingote | 10 peças | 9 peças |
| Vaso com essa carga em forja nova, até 1080 °C | 5153 ticks | 4722 ticks |

## Não verificado

1. Nenhum comportamento foi confirmado com o jogo em execução.
2. A versão upstream exata em que o fork do TFC se baseia. O repositório não a declara.
3. Qual capacidade térmica vence no TFG para lingote de cobre (2,857 ou 1,429) e para minério pobre/normal/rico (1,143 ou 1,429).
4. A densidade de geração de sílex no terreno. A de pedras soltas e gravetos está na seção 2, lida do gerador do TFC v3.2.23, não do fork.
5. As diferenças do fork em `InteractionManager`, que diverge do upstream e não foi analisado. `AnvilRecipe` e `WeldingRecipe` foram lidos no próprio fork (seção 10).
6. O efeito de `tfcchannelcasting` e `TFCBetterBlastFurnace` nesta cadeia.
7. O nível de coleta que os blocos de minério do GregTech exigem e se a ferramenta de pedra do TFG os quebra.
8. O aninhamento final da capability `tfc:item_heat` dentro do NBT salvo do item.
9. O commit analisado é o topo da branch de desenvolvimento. Não comparei com o pacote publicado da 0.13.21.
