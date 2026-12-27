# Os três bronzes: liga, bigorna e ferramentas

Números lidos do código-fonte do pack, não medidos no jogo original. Escolha do projeto: **bronze de bismuto**. Motivo na [seção 5](#5-qual-o-jogador-alcança-primeiro).

Siglas dos caminhos: `J:` e `D:` são `java/net/dries007/tfc/` e `resources/data/tfc/` do Core-Modern 0.9.38 (`a6ae9488`). `K:` é `kubejs/` do Modpack-Modern, ramo dev (`61f5a474`). `OM:` é `K:server_scripts/tfg/ores_and_materials/`. `TFC.js` é `K:startup_scripts/tfg/materials/material_modification.tfc.js`.

## 1. Proporções

| Liga | Metais | Fonte |
| --- | --- | --- |
| Bronze | 70 a 80% de cobre, 20 a 30% de estanho | `K:server_scripts/tfc/recipes.metals.js:10` |
| Bronze de bismuto | 50 a 65% de cobre, 20 a 30% de zinco, 10 a 20% de bismuto | `D:recipes/alloy/bismuth_bronze.json` |
| Bronze negro | 50 a 70% de cobre, 10 a 25% de prata, 10 a 25% de ouro | `D:recipes/alloy/black_bronze.json` |
| Latão, vizinho do bronze de bismuto | 70 a 80% de cobre, 20 a 30% de zinco | `K:server_scripts/tfc/recipes.metals.js:15` |

O pack muda o bronze e o latão para casar com o GregTech. Os outros dois bronzes seguem o TerraFirmaCraft.

Os limites valem, com folga de arredondamento (`J:util/Alloy.java:38`). Um metal a mais ou a menos, ou uma proporção fora da faixa, dá metal desconhecido. Se a mistura já tem a própria liga pronta, essa parte sai da conta (`J:util/Alloy.java:242`).

## 2. Temperaturas, nível e calor

Em graus: forja, solda e fusão. O calor é a capacidade térmica de 1 mB.

| Metal | Forja | Solda | Fusão | Nível | Calor por mB | `TFC.js` | `K:server_scripts/gregtech/data.js` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Cobre | 648 | 864 | 1080 | 1 | 0,00857 | 15 | 122 |
| Bronze de bismuto | 591 | 788 | 985 | 2 | 0,00857 | 16 | 123 |
| Bronze | 570 | 760 | 950 | 2 | 0,00857 | 17 | 124 |
| Bronze negro | 642 | 856 | 1070 | 2 | 0,00857 | 18 | 125 |
| Bismuto | 162 | 216 | 270 | 1 | 0,02143 | 28 | 134 |
| Zinco | 252 | 336 | 420 | 1 | 0,01429 | 34 | 135 |
| Latão | 558 | 744 | 930 | 2 | 0,00857 | 29 | 141 |
| Estanho | 138 | 184 | 230 | 1 | 0,02143 | 33 | 133 |
| Ouro | 636 | 848 | 1060 | 1 | 0,005 | 27 | 139 |
| Prata | 577 | 769 | 961 | 1 | 0,00625 | 32 | 138 |

O metal desconhecido derrete a 400 °C, tem calor 0,006 e nível 0 (`D:tfc/metals/unknown.json`). O lingote dele forja a 240 e solda a 320 (`D:tfc/item_heats/metal/unknown_ingot.json`), mas não entra em nenhuma receita.

Forjar pede uma bigorna do nível do metal (`OM:recipes.materials.js:57`). Soldar lingotes pede um nível a menos (`OM:recipes.material_tag_prefixes.js:122`). Então o bronze se solda na bigorna de cobre e se forja na de bronze.

## 3. Minério pequeno

Cada um rende 16 mB (`OM:recipes.material_ores.js:29`) e derrete no ponto do próprio metal (`OM:recipes.materials.js:35`). Capacidades de `D:tfc/item_heats/ore/`.

| Minério | Metal | Capacidade |
| --- | --- | --- |
| Cobre nativo | cobre | 1,143 |
| Bismutinita | bismuto | 2,857 |
| Esfalerita | zinco | 1,905 |
| Cassiterita | estanho | 2,857 |
| Ouro nativo | ouro | 0,667 |
| Prata nativa | prata | 0,833 |

Um lingote pede 144 mB, ou nove minérios. **Com nove não há como acertar o bronze de bismuto; com dez, há três jeitos.** Em cobre, zinco e bismuto: 6-2-2, 6-3-1 e 5-3-2. Sobram 16 mB no vaso.

## 4. Vaso e molde

- Quatro espaços de 16. Só aceita minério frio e sem metal dentro (`J:common/items/VesselItem.java`).
- Cada minério derrete quando o vaso chega ao ponto dele. Bismuto e zinco viram líquido muito antes do cobre, e a mistura passa por "bismuto" e "metal desconhecido" até virar bronze.
- A mistura está derretida quando a temperatura passa do ponto de fusão **do resultado**, não de cada parte. Dá para verter com minério ainda sólido no fundo.
- Verter tira de cada metal na proporção dele (`J:util/Alloy.java:152`).
- O que passar de 3024 mB se perde (`defaultconfigs/tfc-server.toml:530`).
- O molde de lingote aceita todos estes metais (`K:server_scripts/tfc/tags.js:719` em diante). Os de cabeça só aceitam cobre e os três bronzes (`K:server_scripts/tfc/tags.js:755-758`).

Tempo em uma forja nova, com cinco carvões e sem fole, para 6 cobres, 2 bismutinitas e 2 esfaleritas:

| Tick | O que derrete | No vaso |
| --- | --- | --- |
| 1777 | bismutinita, a 270 °C | 32 mB de bismuto |
| 2493 | esfalerita, a 420 °C | 64 mB de metal desconhecido |
| 4676 | cobre, a 1080 °C | 160 mB de bronze de bismuto |

A conta sai de `tools/ingame/melting.mjs`, escrita à parte da simulação do mod. As duas e o jogo dão os mesmos ticks.

## 5. Qual o jogador alcança primeiro

Os indicadores são as pepitas que ficam no chão (`J:world/feature/vein/VeinFeature.java:148`). Veios em `K:data/tfg/worldgen/configured_feature/earth/vein/`.

| Metal | Veio que chega à superfície | Raridade | Onde |
| --- | --- | --- | --- |
| Cobre | `surface_native_copper` | 1 em 70 chunks | qualquer bioma, rocha extrusiva |
| Bismuto | `surface_bismuth` | 1 em 70 | planícies, colinas e planaltos (`#tfg:earth/is_normal`) |
| Zinco | `surface_sphalerite` | 1 em 80 | qualquer bioma, rocha ígnea |
| Ouro | `surface_gold` | 1 em 85 | rocha extrusiva |
| Estanho | `high_tin` | 1 em 50 | só montanhas |
| Estanho | `normal_asbestos_dry` | 1 em 130 | só biomas secos |
| Estanho | `sand_tin` | 1 em 270 | areia |
| Prata | `high_lead` | 1 em 60 | só montanhas |

- **Bronze de bismuto:** os três metais têm veio de superfície em terreno comum.
- **Bronze:** precisa de estanho, que pede montanha ou bioma seco.
- **Bronze negro:** precisa de prata, que pede montanha.

Peneirar cascalho também dá cassiterita, ouro e prata (`K:server_scripts/tfc/recipes.metals.js`, "Gravel Deposit Washing"). Esse caminho não foi examinado. Quem começa ao pé de uma montanha pode chegar antes ao estanho.

## 6. Bigorna e ferramentas

- Bigorna: sete lingotes duplos, ou 14 lingotes, na mesma forma da de cobre (`D:recipes/crafting/metal/anvil/bismuth_bronze.json`). A missão do pack diz o mesmo e aceita qualquer dos três bronzes, sem misturar (`K:assets/tfg/lang/en_us/quests/metal_age.json`, `quests.metal_age.bronze_anvil.desc`).
- As regras de forja são as mesmas para todos os metais. O nome da receita muda, e com ele o alvo: `tfc:anvil/bismuth_bronze_pickaxe_head`.

Valores do GregTech em `K:startup_scripts/tfg/materials/material_modification.tools.js`:

| Metal | Velocidade | Ataque | Usos | Nível de coleta | Linha |
| --- | --- | --- | --- | --- | --- |
| Cobre | 2,0 | 0,25 | 660 | 2 | 264 |
| Bronze de bismuto | 2,7 | 2,0 | 975 | 2 | 267 |
| Bronze negro | 3,1 | 2,25 | 940 | 2 | 270 |
| Bronze | 3,0 | 2,5 | 1060 | 2 | 273 |

Cada ferramenta soma um valor próprio. No bronze de bismuto: picareta e pá a 6,7, machado a 4,7, enxada a 6,7. Dano somado: picareta 3, pá 3,5, machado 7, enxada 0.

**O nível de coleta é o mesmo do cobre.** O ganho é velocidade, dano, usos e a bigorna de nível 2, que transforma a lupa em lingote de ferro forjado (`K:server_scripts/tfc/recipes.metals.js:273`).

## 7. O que o projeto faz diferente

- Sem as rochas do TerraFirmaCraft, o bismuto fica em planícies, florestas, desertos, savanas, selvas, pântanos e mesas do jogo base, e o zinco em todo o mundo da superfície. A quantidade de pepitas por grupo é estimativa, a mesma do cobre.
- Não há tela de vaso. A outra mão entrega o minério. Agachar com a outra mão livre devolve a última pilha, para corrigir a proporção.
- Bronze, bronze negro, estanho, ouro e prata estão só nesta página.
