# Inventário de mods

<!-- Gerado por tools/inventory/build-inventory.mjs. Edite o script, não este arquivo. -->

Inventário do **TerraFirmaGreg Modern 0.13.21**, versão estável publicada em 13/12/2026 (Minecraft 1.20.1, Forge 47.4.13). Tag `0.13.21`, commit `151dec3267870115da2d5fd0356741b88f9e2dac`. Dados coletados em 25 e 26/12/2026.

> **Atenção ao TerraFirmaCraft.** Ele não aparece no lock. O pack usa um fork próprio, TFC 3.2.28, embutido no JAR do TerraFirmaGreg Core 0.9.38. São 1.467 arquivos Java, 17.002 de dados e 21.937 de recursos. A referência de comportamento é esse fork, não o TFC oficial.

## Resumo

| Medida | Quantidade | Denominador |
| --- | --- | --- |
| Projetos no `pakku-lock.json` | 286 | — |
| Mods | 275 | 286 projetos |
| Pacotes de recursos | 9 | 286 projetos |
| Shaders | 2 | 286 projetos |
| Mods nos dois lados | 147 | 275 mods |
| Mods só no cliente | 53 | 275 mods |
| Mods só no servidor | 19 | 275 mods |
| Mods sem lado declarado | 56 | 275 mods |
| Mods embutidos no JAR do Core, fora do lock | 3 | — |
| Projetos no CurseForge e no Modrinth | 220 | 286 projetos |
| Só no CurseForge | 64 | 286 projetos |
| Só no Modrinth | 2 | 286 projetos |
| Projetos cujo arquivo difere entre as duas lojas (SHA-1) | 32 | 220 projetos nas duas lojas |

O lado vem do campo `side` do lock. Quando ele falta, a tabela diz "não declarado". Nos 32 projetos com arquivos diferentes, a versão instalada depende da loja de origem (MR é Modrinth, CF é CurseForge).

## Método e classes

A classe é um **julgamento preliminar**, feito a partir da descrição do projeto e da documentação do Horizon. Nenhum componente foi importado, compilado ou testado aqui.

| Classe | Critério | Projetos | % de 286 |
| --- | --- | --- | --- |
| A | Importação automática possível | 0 | 0,0% |
| B | Importação parcial | 13 | 4,5% |
| C | Reimplementação nativa necessária | 139 | 48,6% |
| D | Dispensável no Horizon | 117 | 40,9% |
| E | Extensão do motor provável | 4 | 1,4% |
| F | Bloqueado por licença ou limite técnico | 10 | 3,5% |
| G | Não investigado | 3 | 1,0% |

- **Nenhum item está em A.** O importador do Horizon trata JARs feitos para 1.20 ou anterior como "não roda" no verificador e como "parcial" na importação de pacotes ([docs/modpacks.md](https://github.com/horizon-rust/horizon/blob/307ab3b81efe3cbcee2bae4a2666e3468db53287/docs/modpacks.md)).
- **C** vale para a lógica. Dados e recursos podem ser reaproveitados quando a licença permitir.
- **E** indica suspeita, ainda sem prova, de que a API de mods não basta.
- **F** marca componentes cujo valor está em arte ou código com todos os direitos reservados. Um mod ARR com comportamento reproduzível fica em C, com a restrição na coluna de licença.
- **Prioridade:** P0 sustenta o primeiro objetivo (do graveto à ferramenta de cobre), P1 o segundo (energia e indústria), P2 a progressão posterior, P3 é opcional.
- **Dependências** são as obrigatórias declaradas nas lojas e podem estar incompletas. "Exigido por" conta dependentes diretos quando há três ou mais.
- **Conferência:** 72 dos 286 projetos constam da tabela revisada do importador do Horizon. Em 61 deles as duas fontes concordam sobre o mod ser ou não dispensável. Divergem: controlling (client × D), curios (none × C), drippy-loading-screen (client × D), extreme-sound-muffler (client × D), ftb-filter-system (none × C), fancymenu (client × D), kubejs (none × C), lithostitched (none × B), mouse-tweaks (client × D), not-enough-animations (client × D), patchouli (none × C).
- **Portes e equivalentes de terceiros** foram localizados por nome no registro [horizon-mods](https://github.com/horizon-rust/horizon-mods/tree/3ad4d4f99e0225ae7255bd55eaf0437aed748ee8). A cobertura e a qualidade deles não foram avaliadas. Não há porte do TerraFirmaCraft.

### Licenças por grupo

| Grupo | Projetos | % de 286 |
| --- | --- | --- |
| permissiva | 113 | 39,5% |
| copyleft fraco | 67 | 23,4% |
| **Todos os direitos reservados (ARR)** | 50 | 17,5% |
| copyleft forte | 29 | 10,1% |
| própria/múltipla | 10 | 3,5% |
| NC/ND | 5 | 1,7% |
| divergente | 4 | 1,4% |
| não verificada | 4 | 1,4% |
| mista com ARR | 2 | 0,7% |
| mista com NC/ND | 2 | 0,7% |

Fontes: Modrinth, campo `license` do JAR e, no núcleo, o arquivo LICENSE do repositório. Detalhes e obrigações em [LICENSES.md](LICENSES.md).

## Componentes do núcleo

As três primeiras linhas são os mods embutidos no Core.

| ID | Nome e versão | Função e lado | Dependências | Fonte | Licença | Classe A–G | Prioridade | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| tfc | TerraFirmaCraft (fork do TFG)<br>`3.2.28`, dentro de `TerraFirmaGreg-Core-Modern-0.9.38` | Base de sobrevivência: rochas, clima, calendário, metalurgia, comida, animais, plantas e geração do mundo. Lado: ambos | patchouli, forge | [Core-Modern](https://github.com/TerraFirmaGreg-Team/Core-Modern/tree/0.9.38) | EUPL-1.2 (cabeçalho dos arquivos) | C | P0 | Inventariado. Não consta do lock |
| tfcambiental | TFG Ambiental<br>`0.9.38`, dentro de `TerraFirmaGreg-Core-Modern-0.9.38` | Temperatura do jogador, roupas e abrigo. Lado: ambos | curios, tfc, forge | [Core-Modern](https://github.com/TerraFirmaGreg-Team/Core-Modern/tree/0.9.38) | LGPL-3.0 (mods.toml); origem TFC Ambiental a verificar | C | P1 | Inventariado. Não consta do lock |
| tfc_textile | TFG Textile<br>`0.9.38`, dentro de `TerraFirmaGreg-Core-Modern-0.9.38` | Tecidos e roupas ligados à temperatura. Lado: ambos | tfc, forge | [Core-Modern](https://github.com/TerraFirmaGreg-Team/Core-Modern/tree/0.9.38) | LGPL-3.0 (mods.toml); origem a verificar | C | P1 | Inventariado. Não consta do lock |
| terrafirmagreg-core | TerraFirmaGreg-Core<br>`TerraFirmaGreg-Core-Modern-0.9.38` | Mod próprio do pack: integra TFC e GregTech, traz planetas, worldgen novo, multiblocos e mixins em dezenas de mods. O mesmo JAR embute o fork do TFC, o TFG Ambiental e o TFG Textile. Lado: ambos | terrafirmacraft (embutido no Core) | [repositório](https://github.com/TerraFirmaGreg-Team/Core-Modern/tree/0.9.38) | LGPL-3.0 (Core); EUPL-1.2 nos arquivos do TFC embutido | C | P0 | Inventariado |
| gregtechceu-modern | GregTech CEu Modern<br>`gtceu-1.20.1-7.5.3` | Base industrial: materiais, veios de minério, máquinas por voltagem (EU), multiblocos, cabos, tubos e covers. Lado: ambos | —<br>Exigido por 6 | [repositório](https://github.com/GregTechCEu/GregTech-Modern) | LGPL-3.0 | C | P1 | Inventariado. No registro do Horizon, não testado: gtceu 0.2.1 (jogo 26.3) |
| create | Create<br>`create-1.20.1-6.0.8` | Rede cinética (RPM e estresse), processamento mecânico, logística, contraptions e trens. As contraptions podem exigir extensão do motor. Lado: ambos | —<br>Exigido por 18 | [repositório](https://github.com/Creators-of-Create/Create) | Código MIT; `assets/` **ARR** | E | P1 | Inventariado. No registro do Horizon, não testado: create_rs 0.1.10 (jogo 26.4.1); create_reborn 0.1.42 (jogo 26.4.1) |
| greate | Greate<br>`greate-0.0.81` | Funde Create e GregTech: componentes cinéticos por nível de voltagem e receitas GT em máquinas Create. Lado: ambos | create, gregtechceu-modern | [repositório](https://github.com/GreateBeyondTheHorizon/Greate) | MIT | C | P1 | Inventariado |
| kubejs | KubeJS<br>`kubejs-forge-2001.6.5-build.24` | Motor de scripts JS que define itens, blocos, receitas, tags e eventos do pack. Sem JS no Horizon, o conteúdo dos scripts precisa virar dados ou Rust. Lado: ambos | architectury-api, rhino<br>Exigido por 7 | [repositório](https://github.com/KubeJS-Mods/KubeJS) | LGPL-3.0 | C | P0 | Inventariado |
| kubejs-tfc | KubeJS TFC<br>`kubejs_tfc-1.20.1-1.3.6` | Expõe ao KubeJS receitas, dados, clima e registros do TFC. Define o vocabulário que o conversor de scripts precisa cobrir. Lado: ambos | kubejs, terrafirmacraft (embutido no Core) | [repositório](https://github.com/Notenoughmail/KubeJS-TFC) | MIT | C | P0 | Inventariado |
| kubejs-create | KubeJS Create<br>`kubejs-create-forge-2001.3.0-build.8` | Expõe ao KubeJS os tipos de receita do Create. Mesmo papel no conversor. Lado: ambos | create, kubejs | [repositório](https://github.com/KubeJS-Mods/KubeJS-Create) | LGPL-3.0 | C | P1 | Inventariado |
| ldlib | LDLib<br>`ldlib-forge-1.20.1-1.0.52.a` | Biblioteca de GUIs modulares, renderização e sincronização usada pelo GregTech. Reimplementar só o que as máquinas exigirem. Lado: ambos | — | [repositório](https://github.com/Low-Drag-MC/LDLib-Architectury) | Divergente: arquivo LICENSE GPL-3.0; Modrinth LGPL-3.0 | C | P1 | Inventariado |
| ftb-quests-forge | FTB Quests (NeoForge)<br>`ftb-quests-forge-2001.4.22` | Livro de missões que conduz a progressão. As missões são dados do pack, mas o mod em si é ARR. Lado: não declarado | architectury-api, ftb-library-forge, ftb-teams-forge | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/ftb-quests-forge) | **ARR** (mods.toml) | C | P2 | Inventariado |
| ae2-uelm | AE2 Unofficial Extended Life Modern<br>`appliedenergistics2-forge-15.5.10-uelm` | Fork do Applied Energistics 2 mantido para 1.20.1: rede ME, armazenamento digital e autofabricação. Lado: não declarado | guideme | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/ae2-uelm) | Upstream AE2: código LGPL-3.0, texturas CC BY-NC-SA 3.0. Licença do fork não verificada | C | P2 | Inventariado. No registro do Horizon, não testado: ae2_horizon 0.8.7-preview.12.1 (jogo 26.4.1) |
| ad-astra | Ad Astra<br>`ad_astra-forge-1.20.1-1.15.21` | Foguetes, planetas, oxigênio, gravidade e estações espaciais. Lado: ambos | botarium, resourceful-config, resourceful-lib | [repositório](https://github.com/terrarium-earth/Ad-Astra) | Terrarium v1: código e `data/` MIT; demais recursos **ARR** | C | P2 | Inventariado |
| firmalife | FirmaLife<br>`Firmalife-1.20.1-2.1.28` | Addon TFC de culinária e agricultura: fornos, queijos, estufas, conservação. Lado: ambos | terrafirmacraft (embutido no Core) | [repositório](https://github.com/eerussianguy/firmalife) | MIT | C | P1 | Inventariado |
| beneath | Beneath<br>`beneath-1.20.1-1.0.6` | Addon TFC que refaz o Nether com rochas, minérios e agricultura próprios. Lado: ambos | terrafirmacraft (embutido no Core) | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/beneath) | MIT | C | P2 | Inventariado |
| arborfirmacraft | ArborFirmaCraft<br>`afc-1.0.24-1.20.1` (CF) / `afc-1.0.23-1.20.1` (MR) | Addon TFC com novas árvores, madeiras e extração de seiva. Lado: ambos | terrafirmacraft (embutido no Core) | [repositório](https://github.com/Therighthon/ArborFirmaCraft) | EUPL-1.2 | C | P1 | Inventariado |
| createaddition | Create Crafts & Additions<br>`createaddition-1.20.1-1.3.3` | Ponte entre rotação do Create e eletricidade: motor, alternador, laminador. Lado: ambos | create | [repositório](https://github.com/mrh0/createaddition) | MIT | C | P1 | Inventariado. No registro do Horizon, não testado: createaddition 0.2.20 (jogo 26.4.1) |
| create-steam-n-rails | Create: Steam 'n' Rails<br>`Steam_Rails-1.7.3+forge-mc1.20.1` | Amplia ferrovias e vapor do Create. Depende das contraptions de trem. Lado: ambos | create | [repositório](https://github.com/Layers-of-Railways/Railway) | LGPL-3.0 | E | P3 | Inventariado |
| vintage-improvenents-ssw-edition | Vintage Improvenents - SSW Edition<br>`vintageimprovements-1.20.1-0.3.7.9` | Máquinas Create extras: prensa de curvar, centrífuga, vácuo, laminador. Lado: não declarado | create | [repositório](https://github.com/SSWTLZZ69/Create-Vintage-Improvements) | MIT (mods.toml) | C | P1 | Inventariado |
| firmaciv | Firma: Civilization (TFC)<br>`FirmaCivilization-1.20.1-1.0.9` | Navegação para TFC: canoas, chalupas, construção de barcos no mundo. Lado: ambos | alekiships, terrafirmacraft (embutido no Core) | [repositório](https://gitlab.com/alekiponi1/FirmaCiv) | MIT | C | P2 | Inventariado |
| alekiships | aleki's Nifty Ships<br>`alekiNiftyShips-FORGE-1.20.1-1.0.14` | Base dos barcos do FirmaCiv: construção no mundo e vela simulada. Lado: ambos | — | [repositório](https://gitlab.com/alekiponi1/alekiships) | MIT | C | P2 | Inventariado |
| roads-and-roofs-tfc | Roads and Roofs TFC<br>`rnr-0.2.7-1.20.1` | Estradas e telhados para TFC. Lado: ambos | patchouli, terrafirmacraft (embutido no Core) | [repositório](https://github.com/Therighthon/RoadsAndRoofsTFC) | MIT | C | P3 | Inventariado |
| tfc-hot-or-not | TFC Hot or Not<br>`TFCHotOrNot-1.20.1-1.0.13` | Itens quentes ferem o jogador e exigem luvas ou pinças. Lado: ambos | terrafirmacraft (embutido no Core) | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/tfc-hot-or-not) | BSD-2-Clause | C | P0 | Inventariado |
| water-flasks | TFC Water Flasks<br>`waterflasks-3.0.10` | Cantis de couro e ferro para a sede do TFC. Lado: ambos | terrafirmacraft (embutido no Core) | [repositório](https://github.com/Gaelmare/WaterFlasks) | GPL-3.0 | C | P1 | Inventariado |
| tfc-casting-with-channels | TFC Casting with Channels!<br>`tfcchannelcasting-0.2.3-beta` | Canais e moldes para fundição direta do cadinho. Lado: não declarado | patchouli, terrafirmacraft (embutido no Core) | [repositório](https://github.com/toml-lang/toml) | **ARR** (mods.toml) | C | P1 | Inventariado |
| gregtech-modern-utilities | GregTech Modern Utilities<br>`gtmutils-2.10.3` | Extras de GregTech: multiblocos, conversores e qualidade de vida. Lado: ambos | gregtechceu-modern | [repositório](https://github.com/NegaNote/GregTech-Modern-Utilities) | LGPL-3.0 | C | P2 | Inventariado |
| deafission | Dea's Fission<br>`deafission-1.20.1-0.17.0` | Reator de fissão multibloco para GregTech. Lado: não declarado | gregtechceu-modern, kubejs | [repositório](https://bitbucket.org/Vazde/minecraft-fission) | **ARR** | C | P2 | Inventariado |
| cc-tweaked | CC: Tweaked<br>`cc-tweaked-1.20.1-forge-1.122.0` | Computadores, turtles e periféricos programáveis em Lua. Lado: ambos | — | [repositório](https://github.com/cc-tweaked/CC-Tweaked/) | Por arquivo (REUSE): MPL-2.0, CCPL e CC0-1.0 | C | P3 | Inventariado. No registro do Horizon, não testado: computercraft 0.2.88 (jogo 26.4.1) |

## Demais componentes

| ID | Nome e versão | Função e lado | Dependências | Fonte | Licença | Classe A–G | Prioridade | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| aaa-particles | AAA Particles<br>`aaa_particles-forge-1.20.1-2.2.3` (MR) / `aaa_particles-forge-1.20.1-2.3.4` (CF) | Carrega efeitos de partículas Effekseer. Lado: ambos | — | [repositório](https://github.com/ChloePrime/AAAParticles) | MIT | E | P3 | Inventariado |
| accurate-tfg-create-machines | Accurate TFG Create Machines<br>`tfg-accurate-create-machines` | Pacote de recursos que muda o visual de máquinas Create e TFG. Lado: não declarado · pacote de recursos | — | [CurseForge](https://www.curseforge.com/minecraft/texture-packs/accurate-tfg-create-machines) | não verificada | B | P3 | Inventariado |
| adaptive-performance-tweaks-core | Adaptive Performance Tweaks: Core<br>`adaptive_performance_tweaks_core_1.20.1-11.6.1` | Biblioteca do conjunto de ajustes de desempenho do servidor. Lado: servidor | —<br>Exigido por 3 | [repositório](https://github.com/MarkusBordihn/BOs-Adaptive-Performance-Tweaks) | MIT | D | – | Inventariado |
| adaptive-performance-tweaks-gamerules | Adaptive Performance Tweaks: Gamerules<br>`adaptive_performance_tweaks_gamerules_1.20.1-11.6.1` | Ajusta gamerules conforme a carga. Lado: servidor | adaptive-performance-tweaks-core | [repositório](https://github.com/MarkusBordihn/BOs-Adaptive-Performance-Tweaks) | MIT | D | – | Inventariado |
| adaptive-performance-tweaks-items | Adaptive Performance Tweaks: Items<br>`adaptive_performance_tweaks_items_1.20.1-11.6.1` | Agrupa e limpa itens caídos. Lado: servidor | adaptive-performance-tweaks-core | [repositório](https://github.com/MarkusBordihn/BOs-Adaptive-Performance-Tweaks) | MIT | D | – | Inventariado |
| adaptive-performance-tweaks-player | Adaptive Performance Tweaks: Player Login Optimization and Protection<br>`adaptive_performance_tweaks_player_1.20.1-11.6.1` (CF) / `adaptive_performance_tweaks_player_1.20.1-11.6.0` (MR) | Protege o jogador ao entrar e ajusta carga por jogador. Lado: servidor | adaptive-performance-tweaks-core | [repositório](https://github.com/MarkusBordihn/BOs-Adaptive-Performance-Tweaks) | MIT | D | – | Inventariado |
| additional-placements | Additional Placements<br>`[1.20.1 Forge] Additional Placements 3.0.1` | Lajes e escadas em posições verticais. Lado: ambos | — | [repositório](https://github.com/FirEmerald/Additional-Placements) | MIT | C | P3 | Inventariado |
| advanced-core-info | Advanced Core Info (ACI)<br>`AdvancedCoreInfo-forge-1.20.1-1.6.0` | Biblioteca do Advanced Loot Info. Lado: não declarado | — | [repositório](https://github.com/yanny7/AdvancedLootInfo) | MIT | D | – | Inventariado |
| advanced-loot-info | Advanced Loot Info (ALI)<br>`AdvancedLootInfo-forge-1.20.1-2.6.0` | Mostra tabelas de loot e trocas no visualizador de receitas. Lado: não declarado | advanced-core-info | [repositório](https://github.com/yanny7/AdvancedLootInfo) | MIT | C | P3 | Inventariado |
| advanced-peripherals | Advanced Peripherals<br>`AdvancedPeripherals-1.20.1-0.7.48r` | Periféricos extras para CC: Tweaked. Lado: ambos | cc-tweaked | [repositório](https://github.com/Seniorendi/AdvancedPeripherals) | Apache-2.0 | C | P3 | Inventariado |
| ae2-import-export-card | AE2 Import Export Card<br>`ae2insertexportcard-1.20.1-1.3.0` | Cartões de importação e exportação para terminais sem fio AE2. Lado: ambos | ae2 (atendido por ae2-uelm) | [repositório](https://github.com/starforcraft/AE2-Insert-Export-Card) | MIT | C | P3 | Inventariado |
| ae2-network-analyser | AE2 Network Analyser<br>`AE2NetworkAnalyzer-1.20-1.0.6-forge` | Ferramenta que inspeciona a rede AE2. Lado: não declarado | ae2 (atendido por ae2-uelm), glodium | [repositório](https://github.com/GlodBlock/ExtendedAE) | LGPL-3.0 (mods.toml) | C | P3 | Inventariado |
| ae2wtlib-uelm | AE2 Wireless Terminals Extended Life Modern<br>`ae2wtlib-15.4.1` | Terminais AE2 sem fio. Lado: não declarado | ae2-uelm | [repositório](https://github.com/Mari023/AE2WirelessTerminalLibrary) | MIT (mods.toml) | C | P3 | Inventariado |
| ai-improvements | AI Improvements<br>`AI-Improvements-1.20-0.5.2` | Otimiza a IA vanilla. Lado: ambos | — | [repositório](https://github.com/BuiltBrokenModding/AI-Improvements) | **ARR** | D | – | Inventariado |
| alltheleaks | AllTheLeaks (Memory Leak Fix)<br>`alltheleaks-1.1.6-1.20.1-forge` | Corrige vazamentos de memória do Forge e de mods. Lado: não declarado | — | [repositório](https://github.com/pietro-lopes/AllTheLeaks) | MIT (mods.toml) | D | – | Inventariado |
| almanac-lib | Almanac Lib<br>`almanac-forge-1.20.1-1.26.11.1` | Biblioteca do Let Me Despawn. Lado: servidor | — | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/almanac-lib) | LGPL-3.0 | D | – | Inventariado |
| ambientsounds | AmbientSounds 6<br>`AmbientSounds_FORGE_v6.3.12_mc1.20.1` | Sons de ambiente por bioma e hora. Lado: cliente | creativecore | [repositório](https://github.com/CreativeMD/AmbientSounds) | LGPL-3.0 | C | P3 | Inventariado. No registro do Horizon, não testado: ambientsounds 0.2.1 (jogo 26.3) |
| architectury-api | Architectury API<br>`architectury-9.2.14-forge` | Abstração Forge/Fabric. Lado: ambos | —<br>Exigido por 16 | [repositório](https://github.com/architectury/architectury) | LGPL-3.0 | D | – | Inventariado |
| armor-quick-swap | Armor Quick Swap<br>`ArmorQuickSwap-v8.0.0-1.20.1-Forge` | Troca de armadura com um clique. Lado: ambos | puzzles-lib | [repositório](https://github.com/Fuzss/armorquickswap) | MPL-2.0 | C | P3 | Inventariado |
| arthropocolypse | [Deprecated] Arthropocolypse<br>`arthropocolypse-1.0.6` | Artrópodes, usados em planetas do pack. Lado: ambos | — | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/arthropocolypse) | MIT | C | P3 | Inventariado |
| astikor-carts-redux | AstikorCarts Redux<br>`astikorcarts-1.20.1-1.1.8` | Carroças e arados puxados por animais. Lado: ambos | — | [repositório](https://github.com/jusipat/astikor-carts-redux) | MIT | C | P2 | Inventariado |
| astikor-carts-tfc | Astikor Carts TFC<br>`TFCAstikorCarts-1.20.1-1.1.8.3` | Carroças do Astikor em madeiras do TFC. Lado: ambos | astikor-carts-redux, terrafirmacraft (embutido no Core) | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/astikor-carts-tfc) | BSD-2-Clause | C | P2 | Inventariado |
| attributefix | AttributeFix<br>`AttributeFix-Forge-1.20.1-21.0.5` | Remove limites dos atributos vanilla. Lado: ambos | — | [repositório](https://github.com/Darkhax-Minecraft/AttributeFix) | LGPL-2.1 | D | – | Inventariado |
| baguettelib | BaguetteLib<br>`baguettelib-1.20.1-Forge-2.0.7` | Biblioteca de eventos de morte e inventário. Lado: servidor | — | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/baguettelib) | MIT | D | – | Inventariado |
| balm | Balm<br>`balm-forge-1.20.1-7.3.44` | Abstração multi-loader. Lado: ambos | —<br>Exigido por 3 | [repositório](https://github.com/TwelveIterations/Balm) | **ARR** | D | – | Inventariado |
| barrels-2012 | Barrels 2012<br>`barrels_2012-2.1` | Barris, bigornas e vasos do TFC levados nas costas. Lado: ambos | curios, terrafirmacraft (embutido no Core) | [repositório](https://github.com/eerussianguy/barrels_2012) | MIT | C | P3 | Inventariado |
| belroft-motor-company-iv-mts | Belroft Transport Empire (IV / MTS) - Boats, cars, vans, motorcycles & accessories! (Belroft Motor Company)<br>`1.16.5-1.20.1-Belroft-Motors-Mk-15-5` | Pacote de veículos para Immersive Vehicles. Lado: não declarado | minecraft-transport-simulator, transport-simulator-official-vehicle-set | [repositório](https://github.com/toml-lang/toml) | **ARR** (mods.toml) | F | P3 | Inventariado |
| better-ping-display | Better Ping Display<br>`BetterPingDisplay-1.20.1-1.1` | Ping numérico na lista de jogadores. Lado: cliente | — | [repositório](https://github.com/vladmarica/better-ping-display) | MIT | D | – | Inventariado. No registro do Horizon, não testado: betterpingdisplay 1.0.2 (jogo 26.4.1) |
| betterp2p | Better P2P<br>`betterp2p-1.6.0-forge` | Gerencia túneis P2P do AE2. Lado: ambos | ae2 (atendido por ae2-uelm), architectury-api, kotlin-for-forge | [repositório](https://github.com/LasmGratel/BetterP2P) | GPL-3.0 | C | P3 | Inventariado |
| block-runner | Block Runner<br>`BlockRunner-v8.0.4-1.20.1-Forge` | Velocidade maior sobre blocos de caminho. Lado: servidor | puzzles-lib | [repositório](https://github.com/Fuzss/blockrunner) | MPL-2.0 | C | P3 | Inventariado. No registro do Horizon, não testado: blockrunner 0.4.0 (jogo 26.3) |
| blur-forge | Blur (Forge)<br>`blur-forge-3.1.1` | Desfoque atrás de menus. Lado: cliente | — | [repositório](https://github.com/dima-dencep/Blur-Forge) | MIT | D | – | Inventariado |
| bookshelf | Bookshelf<br>`Bookshelf-Forge-1.20.1-20.2.15` | Biblioteca de uso geral. Lado: ambos | — | [repositório](https://github.com/Darkhax-Minecraft/Bookshelf) | LGPL-2.1 | D | – | Inventariado |
| botarium | Botarium<br>`botarium-forge-1.20.1-2.3.4` | Abstração de itens, fluidos e energia usada pelo Ad Astra. Lado: ambos | — | [repositório](https://github.com/terrarium-earth/Botarium) | MIT | D | – | Inventariado |
| building-gadgets | Building Gadgets<br>`buildinggadgets2-1.0.8` | Ferramentas de construção em massa. Lado: não declarado | — | [repositório](https://github.com/toml-lang/toml) | MIT (mods.toml) | C | P3 | Inventariado. No registro do Horizon, não testado: buildinggadgets2 0.2.29 (jogo 26.4.1) |
| carpeted-stairs | Carpeted Stairs & Slabs<br>`carpeted-1.20-1.4` | Carpetes sobre escadas e lajes. Lado: ambos | selene | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/carpeted-stairs) | **ARR** | C | P3 | Inventariado |
| carry-on | Carry On<br>`carryon-forge-1.20.1-2.1.2.7` | Carrega blocos com inventário e animais. Lado: ambos | — | [repositório](https://github.com/Tschipp/CarryOn) | LGPL-3.0 | C | P3 | Inventariado. No registro do Horizon, não testado: carryon 0.3.2 (jogo 26.4.1) |
| cc-utf-8-compat | CC UTF-8 Compat<br>`cc_utf8_compat-1.1.1-beta.1` | Texto UTF-8 no CC: Tweaked. Lado: não declarado | — | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/cc-utf-8-compat) | MIT (mods.toml) | C | P3 | Inventariado |
| chalk | Chalk<br>`chalk-1.20.1-1.6.7` | Marcas de giz no mundo. Lado: ambos | — | [repositório](https://github.com/mortuusars/Chalk) | MIT | C | P3 | Inventariado |
| chat-heads | Chat Heads<br>`chat_heads-0.15.7-forge-1.20` | Rosto do autor no chat. Lado: cliente | — | [repositório](https://github.com/dzwdz/chat_heads) | MPL-2.0 | D | – | Inventariado. No registro do Horizon, não testado: chat_heads 0.1.1 (jogo 26.3) |
| cherished-worlds | Cherished Worlds<br>`cherishedworlds-forge-6.1.7+1.20.1` | Favoritos na lista de mundos. Lado: cliente | — | [repositório](https://github.com/illusivesoulworks/cherishedworlds/) | LGPL-3.0 | D | – | Inventariado |
| chunky-pregenerator-forge | Chunky (Forge/NeoForge)<br>`Chunky-1.3.146` | Pré-geração de chunks. O Horizon tem ferramenta própria (docs/pregeneration.md). Lado: ambos | — | [repositório](https://github.com/pop4959/Chunky) | GPL-3.0 | D | – | Inventariado |
| client-tweaks | Client Tweaks<br>`clienttweaks-forge-1.20.1-11.1.12` | Pequenos ajustes de cliente. Lado: cliente | balm | [repositório](https://github.com/TwelveIterations/ClientTweaks) | **ARR** | D | – | Inventariado |
| cloth-config | Cloth Config API (Fabric/Forge/NeoForge)<br>`cloth-config-11.1.165-forge` | Biblioteca de telas de configuração. Lado: ambos | — | [repositório](https://github.com/shedaniel/ClothConfig/) | LGPL-3.0 | D | – | Inventariado |
| colorwheel | Colorwheel<br>`colorwheel-forge-1.3.3+mc1.20.1` (MR) / `colorwheel-forge-1.3.3-mc1.20.1` (CF) | Compatibiliza Flywheel com shaders Iris. Lado: cliente | oculus | [repositório](https://github.com/djefrey/Colorwheel) | LGPL-3.0 | D | – | Inventariado |
| comforts | Comforts (Fabric/Forge/Quilt)<br>`comforts-forge-6.4.0+1.20.1` | Sacos de dormir e redes. Lado: ambos | — | [repositório](https://github.com/illusivesoulworks/comforts) | LGPL-3.0 | C | P3 | Inventariado. No registro do Horizon, não testado: comforts 0.2.15 (jogo 26.4.1) |
| complementary-unbound | Complementary Shaders - Unbound<br>`ComplementaryUnbound_r5.10.1` | Shader pack. Falta testar no formato aceito pelo Horizon. Lado: cliente · shader | — | [repositório](https://github.com/ComplementaryDevelopment/ComplementaryReimagined) | Custom | G | P3 | Inventariado |
| computercraft-greg-flavored | ComputerCraft: Greg Flavored<br>`ComputerCraft Greg Refreshed 1.1 - 1.20.1` | Texturas de computadores no estilo GregTech. Lado: cliente · pacote de recursos | — | [repositório](https://github.com/BirbIrl/ComputerCraft-Greg-Flavored) | MIT | B | P3 | Inventariado |
| configuration | Configuration<br>`configuration-forge-3.1.1+1.20.1` (MR) / `configuration-forge-3.1.1-1.20.1` (CF) | Biblioteca de configuração. Lado: ambos | — | [repositório](https://github.com/Toma1O6/Configuration) | MIT | D | – | Inventariado |
| construction-wand | Construction Wand<br>`constructionwand-1.20.1-2.11` | Varinha que estende superfícies de blocos. Lado: ambos | — | [repositório](https://github.com/Theta-Dev/ConstructionWand) | MIT | C | P3 | Inventariado |
| controlling | Controlling<br>`Controlling-forge-1.20.1-12.0.2` | Busca em atalhos de teclado. Lado: cliente | searchables | [repositório](https://github.com/jaredlll08/Controlling) | MIT | D | – | Inventariado. No registro do Horizon, não testado: controlling 26.3.4-h1 (jogo 26.4.1) |
| copycats | Create: Copycats+<br>`copycats-3.0.10+mc.1.20.1-forge` | Blocos que imitam a aparência de outros. Lado: ambos | create | [repositório](https://github.com/copycats-plus/copycats) | **ARR** | C | P3 | Inventariado |
| corpse | Corpse<br>`corpse-forge-1.20.1-1.0.23` | Corpo com os itens após a morte. Lado: ambos | — | [repositório](https://github.com/henkelmax/corpse) | **ARR** | C | P2 | Inventariado |
| corpse-x-curios-api-compat | Corpse x Curios API Compat<br>`corpsecurioscompat-1.20.1-Forge-4.2.1` | Recoloca itens Curios ao recuperar o corpo. Lado: servidor | baguettelib, corpse, curios | [repositório](https://github.com/Leclowndu93150/Corpse-Gravestone-Curios-Compat) | MIT | C | P3 | Inventariado |
| cosmetic-armor-reworked | Cosmetic Armor Reworked<br>`cosmeticarmorreworked-1.20.1-v1a` | Armadura cosmética sobre a funcional. Lado: não declarado | — | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/cosmetic-armor-reworked) | MMPL-1.0.1 (mods.toml) | C | P3 | Inventariado |
| cosy-critters | Cosy Critters & Creepy Crawlies<br>`cosycritters-0.3.3+1.20.1-forge` | Pássaros e insetos de ambientação no cliente. Lado: cliente | — | [repositório](https://github.com/PigCart/cosy-critters) | MIT | C | P3 | Inventariado |
| crafting-station-improved | Crafting Station Improved<br>`craftingstation-1.20.1-1.4.0` | Bancada que mantém itens e usa baús vizinhos. Lado: não declarado | — | [repositório](https://github.com/toml-lang/toml) | MIT (mods.toml) | C | P2 | Inventariado |
| crafting-tweaks | Crafting Tweaks<br>`craftingtweaks-forge-1.20.1-18.2.9` | Atalhos para girar, equilibrar e limpar a grade. Lado: ambos | balm | [repositório](https://github.com/TwelveIterations/CraftingTweaks) | **ARR** | C | P3 | Inventariado |
| craftpresence | CraftPresence<br>`CraftPresence-2.7.1+1.20.1-forge` | Status no Discord. O Horizon tem crate própria (horizon-discord). Lado: cliente | unilib | [repositório](https://gitlab.com/CDAGaming/CraftPresence) | MIT | D | – | Inventariado |
| crash-assistant | Crash Assistant<br>`CrashAssistant-forge-1.19-1.20.1-1.11.12` | Janela de diagnóstico após falhas do Java. Lado: cliente | — | [repositório](https://github.com/KostromDan/Crash-Assistant) | LicenseRef-KostromDan-MML-1.1.3 | D | – | Inventariado |
| crashexploitfixer | CrashExploitFixer<br>`crashexploitfixer-forge-2.0.0+1.20.4-all-srg` | Fecha falhas do servidor Java. Lado: servidor | — | [repositório](https://github.com/DrexHD/CrashExploitFixer) | GPL-3.0 | D | – | Inventariado |
| create-automotives | Create: Automotives<br>`create-automotives-1.20.1-V2` | Aviões e carros a vapor para Create. Lado: ambos | create, minecraft-transport-simulator | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/create-automotives) | **ARR** | F | P3 | Inventariado |
| create-connected | Create: Connected<br>`create_connected-1.2.4-mc1.20.1-all` | Blocos de qualidade de vida para Create: embreagens, pinos, correntes. Lado: ambos | create | [repositório](https://github.com/hlysine/create_connected) | AGPL-3.0 | C | P2 | Inventariado. No registro do Horizon, não testado: createconnected 0.1.17 (jogo 26.4.1) |
| create-deco | Create Deco<br>`createdeco-2.0.3-1.20.1-forge` | Decoração industrial no estilo Create. Lado: ambos | create | [repositório](https://github.com/talrey/CreateDeco) | MIT | C | P3 | Inventariado. No registro do Horizon, não testado: createdeco 0.1.17 (jogo 26.3) |
| create-fluidlogistic | Create: FluidLogistics<br>`fluidlogistics-1.3.3-mc1.20.1` | Fluidos na logística de pacotes do Create. Lado: ambos | create | [repositório](https://github.com/yision1/CreateFluidLogistic) | BSD-3-Clause | C | P2 | Inventariado |
| create-horse-power | Create Horse Power<br>`createhorsepower-1.20.1-1.1.0` | Animais geram rotação para o Create. Lado: ambos | create, jei (fora do lock) | [repositório](https://github.com/SteamPunkNation/CreateHorsePower) | MIT | C | P1 | Inventariado |
| create-picky-waterwheels | Create Picky Wheels<br>`createpickywheels-forge-1.20.1-6.0.8-6` | Rodas d'água exigem rio, volume e bioma adequados. Lado: não declarado | create | [repositório](https://github.com/zehmaria/createpickywheels) | MIT (mods.toml) | C | P1 | Inventariado |
| create-repair | Create Repair<br>`create_repair-forge-1.20.1-1.3.0-all` | Correções retroativas para o Create 6 em 1.20.1. Lado: ambos | create, curseforge:980731 (não resolvido) | [repositório](https://github.com/VoidLeech/Repair) | MIT | D | – | Inventariado |
| create-steam-powered | Create: Steam Powered<br>`steampowered-1.20.1-3.1.0` | Motores e caldeiras a vapor para Create. Lado: ambos | create | [repositório](https://git.tilera.org/Anvilcraft/SteamPowered) | GPL-3.0 | C | P1 | Inventariado |
| create-stock-bridge | Create Stock Bridge<br>`createstockbridge-1.20-0.2.0` | Liga o estoque do Create à rede AE2. Lado: ambos | ae2 (atendido por ae2-uelm), create | [repositório](https://github.com/tom5454/Create-Stock-Bridge) | MIT | C | P3 | Inventariado |
| create-threaded-trains | Create: Threaded Trains<br>`createthreadedtrains-forge-1.20.1-1.0.0` | Move o cálculo de trens para outra thread. Lado: servidor | create | [repositório](https://github.com/MisterJulsen/Create-Threaded-Trains) | GPL-3.0 | D | – | Inventariado |
| creativecore | CreativeCore<br>`CreativeCore_FORGE_v2.12.42_mc1.20.1` | Biblioteca da CreativeMD. Lado: ambos | —<br>Exigido por 4 | [repositório](https://github.com/CreativeMD/CreativeCore) | LGPL-3.0 | D | – | Inventariado |
| cubes-without-borders | Cubes Without Borders<br>`cwb-5.0.0+1.20.0.forge` | Tela cheia sem borda. Lado: cliente | — | [repositório](https://github.com/Kira-NT/cubes-without-borders) | MIT | D | – | Inventariado |
| cucumber | Cucumber Library<br>`Cucumber-1.20.1-7.0.16` | Biblioteca de uso geral. Lado: ambos | — | [repositório](https://github.com/BlakeBr0/Cucumber) | MIT | D | – | Inventariado |
| curios | Curios API (Forge/NeoForge)<br>`curios-forge-5.14.1+1.20.1` | API de espaços de acessórios. Equivale a trinkets no Horizon. Lado: ambos | —<br>Exigido por 3 | [repositório](https://github.com/TheIllusiveC4/Curios) | LGPL-3.0 | C | P2 | Inventariado. No registro do Horizon, não testado: trinkets 0.4.4 (jogo 26.4.1) |
| cut-through | Cut Through<br>`CutThrough-v8.0.2-1.20.1-Forge` | Golpes atravessam capim e plantas. Lado: cliente | puzzles-lib | [repositório](https://github.com/Fuzss/cutthrough) | MPL-2.0 | C | P3 | Inventariado |
| decay-2012 | Decay 2012<br>`decay_2012-1.20.1-2.0.1` | Apodrecimento de alimentos com itens decompostos e adubo para TFC. Lado: não declarado | — | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/decay-2012) | MIT (mods.toml) | C | P2 | Inventariado |
| default-options | Default Options<br>`defaultoptions-forge-1.20.1-18.0.5` | Distribui opções padrão do cliente. Lado: cliente | balm | [repositório](https://github.com/TwelveIterations/DefaultOptions) | **ARR** | D | – | Inventariado |
| desert-behemoths-sandworms-fix | Desert Behemoths Sandworms - Fix<br>`sandworm_mod-1.2.0` | Vermes de areia gigantes, usados em Marte. Lado: não declarado | geckolib | [repositório](https://github.com/jmecn/desert-behemoths-sandworms) | GPL-3.0 | C | P3 | Inventariado |
| detected-setblock-be-gone | Detected setBlock Be Gone<br>`dsbg-1.0-1.20.1` | Silencia avisos de geração do Java. Lado: ambos | — | [repositório](https://github.com/CapezOnMyBack/DSBG) | CC-BY-ND-4.0 | D | – | Inventariado |
| digger-helmet | Digger Helmet<br>`diggerhelmet-1.20.1-1.0.0.28` (MR) / `diggerhelmet-1.20.1-1.0.0.33` (CF) | Capacete de minerador com luz. Lado: ambos | curios, geckolib, terrafirmacraft (embutido no Core) | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/digger-helmet) | MIT | C | P3 | Inventariado |
| domum-ornamentum | Domum Ornamentum<br>`domum_ornamentum-1.20.1-1.0.304-snapshot-universal` | Blocos ornamentais combináveis em dezenas de materiais. Lado: não declarado | — | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/domum-ornamentum) | Divergente: arquivo LICENSE GPL-3.0; JAR LGPLv3 | C | P3 | Inventariado |
| drippy-loading-screen | Drippy Loading Screen<br>`drippyloadingscreen_forge_3.2.0_MC_1.20.1` | Tela de carregamento personalizada. Lado: cliente | fancymenu, konkrete, melody | [repositório](https://github.com/Keksuccino/Drippy-Loading-Screen) | DSMSLv3 | D | – | Inventariado |
| dynamiclights-reforged | Sodium/Embeddium Dynamic Lights<br>`sodium_dynamic_lights-2.0.0+1.20.1-forge` (MR) / `sodium_dynamic_lights-2.0.0-1.20.1-forge` (CF) | Luz dinâmica de itens na mão. Lado: cliente | curseforge:1104882 (fora do lock), sodium-options-api, txnilib (fora do lock) | [repositório](https://github.com/txnimc/SodiumDynamicLights) | MIT | D | – | Inventariado. No registro do Horizon, não testado: dynamic_light 0.1.1 (jogo 26.3) |
| embeddium | Embeddium<br>`embeddium-0.3.31+mc1.20.1` | Renderizador otimizado (Sodium para Forge). Lado: cliente | — | [repositório](https://github.com/FiniteReality/embeddium) | LGPL-3.0 | D | – | Inventariado |
| emi | EMI<br>`emi-1.1.24+1.20.1+forge` | Visualizador de itens e receitas. O Horizon tem jei_recipes e portes do JEI, mas faltam as receitas do pack. Lado: ambos | — | [repositório](https://github.com/emilyploszaj/emi/) | MIT | C | P2 | Inventariado. No registro do Horizon, não testado: jei_horizon 0.5.0 (jogo 26.4.1); jei_hzn 0.10.12 (jogo 26.3) |
| enderman-overhaul | Enderman Overhaul<br>`endermanoverhaul-forge-1.20.1-1.0.4` | Variantes de enderman com arte própria. Lado: ambos | geckolib, resourceful-config, resourceful-lib | [repositório](https://github.com/bonsaistudi0s/Enderman-Overhaul) | **ARR** | F | P3 | Inventariado |
| enhancedvisuals | EnhancedVisuals<br>`EnhancedVisuals_FORGE_v1.8.35_mc1.20.1` | Efeitos visuais de dano e ambiente. Lado: ambos | creativecore | [repositório](https://github.com/CreativeMD/EnhancedVisuals) | LGPL-2.1 | C | P3 | Inventariado. No registro do Horizon, não testado: enhancedvisuals 1.0.4 (jogo 26.3) |
| entityculling | Entity Culling Fabric/Forge<br>`entityculling-forge-1.12.3-mc1.20.1` | Descarte de entidades fora da vista. Lado: cliente | — | [repositório](https://github.com/tr7zw/EntityCulling) | tr7zw-Protective-License | D | – | Inventariado |
| etched | Etched<br>`etched-3.0.4` | Discos de música graváveis. Lado: ambos | — | [repositório](https://github.com/jacksonhardaway/etched) | GPL-3.0 | C | P3 | Inventariado |
| euphoria-patches | Euphoria Patches<br>`EuphoriaPatcher-1.11.7-r5.10.1-forge` | Complemento do shader Complementary. Lado: cliente | — | [repositório](https://github.com/EuphoriaPatches/EuphoriaPatcher) | MPL-2.0 | G | P3 | Inventariado |
| every-compat | Every Compat (Wood Good)<br>`everycomp-1.20-2.9.30-forge` | Gera variantes de madeira entre mods em tempo de execução. Lado: ambos | selene | [repositório](https://github.com/MehVahdJukaar/WoodGood) | **ARR** | C | P3 | Inventariado |
| ex-pattern-provider | ExtendedAE<br>`ExtendedAE-1.20-1.4.22-forge` | ExtendedAE: provedores, barramentos e máquinas estendidas. Lado: não declarado | ae2 (atendido por ae2-uelm), glodium, guideme | [repositório](https://github.com/GlodBlock/ExtendedAE) | LGPL-3.0 (mods.toml) | C | P3 | Inventariado |
| expanded-ae | Expanded AE<br>`expandedae-1.4.3` (CF) / `expandedae-1.2.2` (MR) | Funções extras para AE2. Lado: ambos | ae2 (atendido por ae2-uelm), curseforge:459929 (não resolvido) | [repositório](https://github.com/ko-lja/expandedae) | LGPL-3.0 | C | P3 | Inventariado |
| exposure | Exposure<br>`exposure-forge-1.20.1-1.9.24` | Câmera fotográfica com revelação de filme. Lado: ambos | — | [repositório](https://github.com/mortuusars/Exposure) | MIT | C | P3 | Inventariado |
| extreme-sound-muffler | Extreme sound muffler - (Neo)Forge<br>`ExtremeSoundMuffler-3.51-forge-1.20.1` | Abafa sons escolhidos. Lado: cliente | — | [repositório](https://github.com/LeoBeliik/ExtremeSoundMuffler) | LGPL-3.0 | D | – | Inventariado. No registro do Horizon, não testado: extremesoundmuffler 4.6.0-horizon.5 (jogo 26.4.1) |
| fancymenu | FancyMenu<br>`fancymenu_forge_3.11.1_MC_1.20.1` | Menus personalizados. Lado: cliente | konkrete, melody | [repositório](https://github.com/Keksuccino/FancyMenu) | DSMSLv3.1 | D | – | Inventariado |
| fast-ip-ping | Fast IP Ping<br>`fast-ip-ping-v1.0.13-mc1.20.4-forge` | Evita DNS reverso ao conectar. Lado: cliente | — | [repositório](https://github.com/Fallen-Breath/fast-ip-ping) | LGPL-3.0 | D | – | Inventariado |
| fastsuite | FastSuite<br>`FastSuite-1.20.1-5.1.2` | Busca de receitas otimizada. Lado: não declarado | placebo | [repositório](https://github.com/Shadows-of-Fire/FastSuite) | Divergente: Modrinth **ARR**; JAR MIT | D | – | Inventariado |
| fastworkbench | FastWorkbench<br>`FastWorkbench-1.20.1-8.0.4` | Bancada otimizada. Lado: não declarado | placebo | [repositório](https://github.com/Shadows-of-Fire/FastWorkbench) | Divergente: Modrinth **ARR**; JAR MIT | D | – | Inventariado |
| ferritecore | FerriteCore ((Neo)Forge)<br>`ferritecore-6.0.1-forge` | Reduz memória de estados e modelos. Lado: ambos | — | [repositório](https://github.com/malte0811/FerriteCore) | MIT | D | – | Inventariado |
| firmacivplus | FirmaCivPlus<br>`firmacivplus-1.0.1-1.20.1` | Integra FirmaCiv com outros addons TFC. Lado: ambos | firmaciv | [repositório](https://github.com/Nebby1999/FirmaCivPlus) | MIT | C | P3 | Inventariado |
| flickerfix | FlickerFix<br>`flickerfix-1.20.1-4.0.1` | Remove a oscilação da visão noturna. Lado: cliente | — | [repositório](https://github.com/jeremiahwinsley/flickerfix) | MIT | D | – | Inventariado |
| fowlplay | Fowl Play<br>`fowlplay-1.2.4+1.20.1-forge` (MR) / `fowlplay-1.2.4-1.20.1-forge` (CF) | Aves com comportamento e sons. Lado: ambos | architectury-api, smartbrainlib, yacl | [repositório](https://github.com/aqariio/Fowl-Play) | MIT | C | P3 | Inventariado |
| fps-reducer | FPS Reducer<br>`FpsReducer2-forge-1.20.1-2.5.1` | Reduz FPS em inatividade. Lado: cliente | — | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/fps-reducer) | **ARR** | D | – | Inventariado |
| framedblocks | FramedBlocks<br>`FramedBlocks-9.4.3` | Blocos com moldura que recebem camuflagem. Lado: ambos | — | [repositório](https://github.com/XFactHD/FramedBlocks) | LGPL-3.0 | C | P3 | Inventariado. No registro do Horizon, não testado: framedblocks 0.2.43 (jogo 26.3) |
| ftb-backups-2 | FTB Backups 2<br>`ftbbackups2-forge-1.20-1.0.23` | Backups do mundo. Função de operação do servidor. Lado: ambos | architectury-api, polylib | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/ftb-backups-2) | **ARR** (mods.toml) | D | – | Inventariado |
| ftb-chunks-forge | FTB Chunks (NeoForge)<br>`ftb-chunks-forge-2001.3.9` | Posse e proteção de chunks com mapa. Lado: não declarado | architectury-api, ftb-library-forge, ftb-teams-forge | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/ftb-chunks-forge) | **ARR** (mods.toml) | C | P3 | Inventariado |
| ftb-essentials | FTB Essentials (Forge & Fabric)<br>`ftb-essentials-forge-2001.2.4` | Comandos de servidor: home, tpa, kits. Lado: não declarado | ftb-library-forge | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/ftb-essentials) | **ARR** (mods.toml) | C | P3 | Inventariado |
| ftb-filter-system | FTB Filter System<br>`ftb-filter-system-forge-20.0.1` | Filtros de itens configuráveis usados nas missões. Lado: não declarado | architectury-api | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/ftb-filter-system) | **ARR** (mods.toml) | C | P3 | Inventariado |
| ftb-library-forge | FTB Library (NeoForge)<br>`ftb-library-forge-2001.2.13` | Biblioteca dos mods FTB. Lado: não declarado | architectury-api<br>Exigido por 6 | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/ftb-library-forge) | **ARR** (mods.toml) | D | – | Inventariado |
| ftb-ranks-forge | FTB Ranks (Forge)<br>`ftb-ranks-forge-2001.1.7` | Cargos e permissões. O registro tem alternativa oficial (permissions). Lado: não declarado | architectury-api, ftb-library-forge | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/ftb-ranks-forge) | **ARR** (mods.toml) | D | – | Inventariado |
| ftb-teams-forge | FTB Teams (NeoForge)<br>`ftb-teams-forge-2001.3.2` | Equipes, base do progresso compartilhado das missões. Lado: não declarado | architectury-api, ftb-library-forge | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/ftb-teams-forge) | **ARR** (mods.toml) | C | P2 | Inventariado |
| ftb-xmod-compat | FTB XMod Compat<br>`ftb-xmod-compat-forge-2.1.3` | Integrações entre mods FTB, KubeJS e JEI. Lado: não declarado | architectury-api, ftb-library-forge | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/ftb-xmod-compat) | **ARR** (mods.toml) | C | P3 | Inventariado |
| ftbxaerocompat | FTB Chunks x Xaero's Compat<br>`ftbxaerocompat-forge-1.4.0-1.20.1` | Mostra chunks do FTB no mapa Xaero. Lado: não declarado | ftb-chunks-forge, xaeros-world-map | [repositório](https://github.com/SathLabs/FTB-Xaero-Compat) | LGPL-3.0 (mods.toml) | D | – | Inventariado |
| fullstack-watchdog | FullStack Watchdog<br>`fullstackwatchdog-1.0.1+1.19.2-forge` | Diagnóstico de travamento do servidor Java. Lado: servidor | — | [repositório](https://github.com/TelepathicGrunt/FullStackWatchdog) | MIT | D | – | Inventariado |
| fzzy-config | Fzzy Config<br>`fzzy_config-0.7.7+1.20.1+forge` | Biblioteca de configuração. Lado: ambos | kotlin-for-forge | [repositório](https://github.com/fzzyhmstrs/fconfig) | TDL-M | D | – | Inventariado |
| geckolib | GeckoLib<br>`geckolib-forge-1.20.1-4.8.6` | Animação de modelos. Atender conforme a necessidade de cada mob. Lado: ambos | —<br>Exigido por 5 | [repositório](https://github.com/bernie-g/geckolib) | MIT | D | – | Inventariado |
| glodium | Glodium<br>`Glodium-1.20-1.5-forge` | Biblioteca do ExtendedAE. Lado: ambos | — | [repositório](https://github.com/GlodBlock/Glodium) | MIT | D | – | Inventariado |
| goprone | GoProne<br>`GoProne-forge-1.20.1-3.1.1` | Atalho para deitar. Lado: não declarado | — | [repositório](https://github.com/toml-lang/toml) | **ARR** (mods.toml) | C | P3 | Inventariado |
| grappling-hook-mod-reforged | Grappling Hook - Reforged<br>`grapplingHookMod-Reforged-1.2` | Gancho de escalada com motor e upgrades. Lado: não declarado | — | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/grappling-hook-mod-reforged) | GPL-3.0 (mods.toml) | C | P3 | Inventariado |
| gregpacks | GregPacks - GTCEu Modern Backpacks<br>`gregpacks-0.2.3` | Mochilas modulares do pack, com sucessão planejada das Sophisticated Backpacks. Lado: não declarado | — | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/gregpacks) | LGPL-3.0 (mods.toml) | C | P2 | Inventariado |
| gregtech-cables | GregTech Cables<br>`gtcables-1.0.2` | Cabos suspensos para GregTech. Lado: não declarado | gregtechceu-modern | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/gregtech-cables) | MIT (mods.toml) | C | P3 | Inventariado |
| gregtech-molecule-drawings | GregTech Molecule Drawings<br>`gtmoldraw-3.4.0` | Desenha moléculas nas dicas de itens químicos. Lado: não declarado | gregtechceu-modern | [repositório](https://github.com/invalid/pleasechangeme) | LGPL-3.0 (mods.toml) | C | P3 | Inventariado |
| gtceu-terminals | Gregtech Terminals<br>`gregtechterminals-6.9.6` | Terminais que constroem e atualizam multiblocos GregTech. Lado: ambos | gregtechceu-modern | [repositório](https://github.com/BgameXL/GTCEu-Terminals.git) | MIT | C | P2 | Inventariado |
| guideme | GuideME<br>`guideme-20.1.15` | Leitor de guias do AE2. Atender por um leitor de guias comum. Lado: ambos | — | [repositório](https://github.com/AppliedEnergistics/GuideME/) | Multiple-OSS-Licenses | D | – | Inventariado |
| hang-glider | Hang Glider [Forge & Fabric]<br>`HangGlider-v8.0.1-1.20.1-Forge` | Asa-delta. Lado: ambos | puzzles-lib | [repositório](https://github.com/Fuzss/hangglider) | MIT | C | P3 | Inventariado. No registro do Horizon, não testado: gliders 0.1.4 (jogo 26.3) |
| horses-can-swim | Horses can Swim<br>`horsescanswim-1.0.1` | Cavalos nadam montados. Lado: ambos | — | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/horses-can-swim) | CC-BY-NC-SA-4.0 | C | P3 | Inventariado |
| hypertubes | Create: Hypertubes<br>`create_hypertube-0.6.1-FORGE` | Tubos de transporte de jogadores. Lado: ambos | create | [repositório](https://github.com/PedroRok/CreateHypertubes) | Apache-2.0 | C | P3 | Inventariado. No registro do Horizon, não testado: create_hypertube 0.2.20 (jogo 26.4.1) |
| i-3-tfc-hardcore-resource-pack | I <3 Hardcore TFC<br>`HardcoreHeartsTFC` | Corações de hardcore para o HUD do TFC. Lado: não declarado · pacote de recursos | ihearttfc | [CurseForge](https://www.curseforge.com/minecraft/texture-packs/i-3-tfc-hardcore-resource-pack) | não verificada | B | P3 | Inventariado |
| icon-xaeros | Icon Xaero's<br>`Icon Xaero's 1.23` (MR) / `Icon-Xaero-s-1.23` (CF) | Ícones para o mapa Xaero. Lado: cliente · pacote de recursos | xaeros-minimap | [CurseForge](https://www.curseforge.com/minecraft/texture-packs/icon-xaeros) | **ARR** | D | – | Inventariado |
| ihearttfc | I ❤ TFC (I Heart TFC)<br>`ihearttfc-1.20.1-1.0.2` | Substitui o HUD de vida, fome e sede do TFC. Lado: cliente | terrafirmacraft (embutido no Core) | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/ihearttfc) | MIT | C | P3 | Inventariado |
| immediatelyfast | ImmediatelyFast<br>`ImmediatelyFast-Forge-1.5.5+1.20.4` | Otimiza renderização imediata. Lado: cliente | — | [repositório](https://github.com/RaphiMC/ImmediatelyFast) | LGPL-3.0 | D | – | Inventariado |
| immersive-aircraft | Immersive Aircraft<br>`immersive_aircraft-1.5.0+1.20.1-forge` | Aeronaves rústicas. O pack está trocando por Immersive Vehicles. Lado: ambos | — | [repositório](https://github.com/Luke100000/ImmersiveAircraft) | GPL-3.0 | C | P3 | Inventariado |
| immersive-optimization | Immersive Optimization<br>`immersive_optimization-forge-1.20.1-0.3.0` | Agenda ticks de entidades. Lado: servidor | — | [repositório](https://github.com/Luke100000/ImmersiveOptimization) | GPL-3.0 | D | – | Inventariado |
| inventory-hud-forge | Inventory HUD+<br>`inventoryhud.forge.1.20.1-3.4.26` | Inventário e armadura no HUD. Lado: cliente | — | [repositório](https://github.com/toml-lang/toml) | **ARR** (mods.toml) | D | – | Inventariado. No registro do Horizon, não testado: inventory_hud_next 1.0.0 (jogo 26.4.1) |
| inventory-profiles-next | Inventory Profiles Next<br>`InventoryProfilesNext-forge-1.20-1.10.20` | Ordenação e bloqueio de espaços. Lado: cliente | kotlin-for-forge, libipn | [repositório](https://codeberg.org/Inventory-Profiles-Next-Mod/IPN) | AGPL-3.0 | D | – | Inventariado. No registro do Horizon, não testado: inventoryprofilesnext 2.3.8-h2 (jogo 26.4.1) |
| iris-search | Iris & Oculus Search<br>`IrisSearch-1.9.0-forge` | Busca nas opções de shader. Lado: cliente | oculus | [repositório](https://github.com/SpacEagle17/IrisSearch) | LGPL-3.0 | D | – | Inventariado |
| iris-shader-folder | Iris/Oculus Shader Folder<br>`iris_shader_folder-1.4.5-forge` | Organiza a pasta de shaders. Lado: cliente | oculus | [repositório](https://github.com/SpacEagle17/IrisShaderFolder) | MIT | D | – | Inventariado |
| itemphysic-guns | ItemPhysic Guns<br>`itemphysicguns-1.0.3-7686b43` | Corrige armas 3D com ItemPhysic. Lado: cliente | — | [repositório](https://github.com/lavafrai/itemphysicguns) | GPL-3.0 | D | – | Inventariado |
| itemphysic-lite | ItemPhysic Lite<br>`ItemPhysicLite_FORGE_v1.6.13_mc1.20.1` | Itens caídos deitam no chão. Lado: cliente | creativecore | [repositório](https://github.com/CreativeMD/ItemPhysicLite) | LGPL-2.1 | D | – | Inventariado |
| jade | Jade 🔍<br>`Jade-1.20.1-Forge-11.13.3` | Informações do bloco ou entidade sob a mira. Lado: ambos | — | [repositório](https://github.com/Snownee/Jade) | CC-BY-NC-SA-4.0 | C | P2 | Inventariado. No registro do Horizon, não testado: jade_port 26.3.5-h2 (jogo 26.4.1); jade_horizon 0.1.4 (jogo 26.3) |
| jade-addons | Jade Addons (Neo/Forge)<br>`JadeAddons-1.20.1-Forge-5.5.1` | Suporte do Jade a outros mods. Lado: ambos | jade | [repositório](https://github.com/Snownee/JadeAddons) | **ARR** | C | P3 | Inventariado |
| jellies | Jellies<br>`Jellies-1.20.1-0.1.8` | Águas-vivas para os oceanos do pack. Lado: ambos | — | [repositório](https://github.com/TerraFirmaGreg-Team/Jellies-Modern) | LGPL-3.0 | C | P3 | Inventariado |
| joy-of-painting | Joy of Painting<br>`xercapaint-1.20.1-2.0.0` | Pintura em telas com paleta. Lado: ambos | — | [repositório](https://github.com/ercanserteli/xercamods) | GPL-3.0 | C | P3 | Inventariado |
| konkrete | Konkrete [Forge/NeoForge]<br>`konkrete_forge_1.8.0_MC_1.20-1.20.1` | Biblioteca do FancyMenu. Lado: cliente | — | [repositório](https://github.com/Keksuccino/Konkrete) | Apache-2.0 | D | – | Inventariado |
| kotlin-for-forge | Kotlin for Forge<br>`kotlinforforge-4.12.0-all` (MR) / `kotlinforforge-4.13.0-all` (CF) | Suporte à linguagem Kotlin. Lado: ambos | —<br>Exigido por 6 | [repositório](https://github.com/thedarkcolour/KotlinForForge) | LGPL-2.1 | D | – | Inventariado |
| krypton-fnp | Krypton Reno<br>`Krypton Reno-forge-1.20.1-26.1.1-1.20.1` | Otimiza a rede. Lado: ambos | — | [repositório](https://github.com/404Setup/KryptonReno) | LGPL-3.0 | D | – | Inventariado |
| let-me-despawn | Let Me Despawn<br>`letmedespawn-forge-1.20.1-1.26.11.1` | Permite sumir mobs que pegaram itens. Lado: servidor | almanac-lib | [repositório](https://github.com/frikinjay/let-me-despawn) | LGPL-3.0 | D | – | Inventariado. No registro do Horizon, não testado: let_me_despawn 0.1.1 (jogo 26.3) |
| libipn | libIPN<br>`libIPN-forge-1.20-4.0.2` | Biblioteca do Inventory Profiles Next. Lado: cliente | kotlin-for-forge | [repositório](https://github.com/blackd/libIPN) | AGPL-3.0 | D | – | Inventariado |
| lithostitched | Lithostitched<br>`lithostitched-forge-1.20.1-1.4.12` | Modificadores de worldgen por dados. O importador do Horizon tem módulo com esse nome (lithostitched.rs). Lado: servidor | — | [repositório](https://github.com/Apollounknowndev/lithostitched/) | MIT | B | P1 | Inventariado |
| lmft | Load My F***ing Tags<br>`lmft-1.0.4+1.20.1-forge` | Evita que uma entrada ruim invalide a tag inteira. Lado: servidor | — | [repositório](https://github.com/Dragon-Seeker/LoadMyFuckingTags) | CC0-1.0 | D | – | Inventariado |
| lodestone | Lodestone<br>`lodestone-1.20.1-1.6.4.1` | Biblioteca de efeitos visuais. Lado: ambos | — | [repositório](https://github.com/LodestarMC/Lodestone) | LGPL-3.0 | D | – | Inventariado |
| lootjs | LootJS: KubeJS Addon<br>`lootjs-forge-1.20.1-2.13.1` | API de alteração de loot por script. As regras do pack precisam virar dados. Lado: ambos | — | [repositório](https://github.com/AlmostReliable/lootjs) | LGPL-3.0 | C | P1 | Inventariado |
| lootr | Lootr (Forge & NeoForge)<br>`lootr-forge-1.20-0.7.35.94` | Loot individual por jogador. Lado: ambos | — | [repositório](https://github.com/noobanidus/lootr) | **ARR** | C | P3 | Inventariado. No registro do Horizon, não testado: lootr 0.4.7 (jogo 26.3) |
| macaws-for-terrafirmacraft | All-In-One, Macaw's Mods for TerraFirmaCraft<br>`mcw_tfc_aio-0.2.30-1.20.1` | Portas, pontes, telhados e móveis Macaw em madeiras e rochas do TFC. Lado: não declarado | terrafirmacraft (embutido no Core) | [repositório](https://github.com/toml-lang/toml) | MIT (mods.toml) | B | P3 | Inventariado |
| magnesium-extras | Sodium/Embeddium Extras<br>`sodium_extras-2.0.0+1.20.1-forge` (MR) / `sodium_extras-2.0.0-1.20.1-forge` (CF) | Opções extras do Sodium/Embeddium. Lado: cliente | curseforge:1104882 (fora do lock), sodium-options-api, txnilib (fora do lock) | [repositório](https://github.com/txnimc/SodiumExtras) | LGPL-3.0 | D | – | Inventariado |
| man-of-many-planes | Man of Many Planes<br>`man_of_many_planes-0.2.1+1.20.1-forge` | Aeronaves extras para Immersive Aircraft. Lado: ambos | immersive-aircraft | [repositório](https://github.com/Luke100000/Man-of-Many-Planes) | CC-BY-NC-SA-4.0 | C | P3 | Inventariado |
| matter-manipulator-reborn | Matter Manipulator Reborn<br>`matter_manipulator-0.1.3-1.20.1` | Construção e cópia de estruturas ligadas ao AE2. Lado: não declarado | — | [repositório](https://github.com/ko-lja/Matter-Manipulator-Reborn) | LGPL-3.0 | C | P3 | Inventariado |
| measurements | Measurements<br>`Measurements-forge-1.20.1-2.0.1` | Trena para medir distâncias. Lado: ambos | — | [repositório](https://github.com/Mrbysco/Measurements) | MIT | C | P3 | Inventariado. No registro do Horizon, não testado: measurements 0.2.9 (jogo 26.3) |
| mega-cells | MEGA Cells<br>`megacells-forge-2.4.6-1.20.1` | Células e unidades de fabricação maiores para AE2. Lado: ambos | ae2 (atendido por ae2-uelm), cloth-config | [repositório](https://github.com/62832/MEGACells) | Código LGPL-3.0; assets CC BY-NC-SA 3.0 | C | P3 | Inventariado |
| melody | Melody<br>`melody_forge_1.0.3_MC_1.20.1-1.20.4` | Música de fundo para FancyMenu. Lado: cliente | — | [repositório](https://github.com/Keksuccino/Melody) | MIT | D | – | Inventariado |
| merequester | ME Requester<br>`merequester-forge-1.20.1-1.2.1` | Mantém estoques por encomenda na rede AE2. Lado: ambos | ae2 (atendido por ae2-uelm) | [repositório](https://github.com/AlmostReliable/merequester) | LGPL-3.0 | C | P3 | Inventariado |
| minecraft-transport-simulator | Immersive Vehicles (MTS)<br>`Immersive Vehicles-1.20.1-24.0.0` (MR) / `Immersive-Vehicles-1.20.1-25.0.0` (CF) | Immersive Vehicles: motor de veículos com física e pacotes próprios. Lado: ambos | —<br>Exigido por 3 | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/minecraft-transport-simulator) | **ARR** | F | P3 | Inventariado |
| mixin-in-heaven | Mixin In Heaven<br>`mixininheaven-mc1.17.1-1.20-v0.0.1-hotfix` | Corrige memória dos Mixins. Lado: não declarado | — | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/mixin-in-heaven) | MIT (mods.toml) | D | – | Inventariado |
| modern-create-steam-powered | Modern Create: Steam Powered<br>`modern_steam_powered_1_20_1` | Texturas do Create Steam Powered. Lado: não declarado · pacote de recursos | — | [CurseForge](https://www.curseforge.com/minecraft/texture-packs/modern-create-steam-powered) | não verificada | B | P3 | Inventariado |
| modernfix | ModernFix<br>`modernfix-forge-5.27.51+mc1.20.1` | Otimização geral e correções do Java. Lado: ambos | — | [repositório](https://github.com/embeddedt/ModernFix) | LGPL-3.0 | D | – | Inventariado |
| modernmarkings | ModernMarkings<br>`ags_modernmarkings-0.4.4-1.20.1` (MR) / `ags_modernmarkings-0.4.5-1.20.1` (CF) | Marcações industriais de piso. Lado: ambos | — | [repositório](https://github.com/Aminoglycoside148/modernmarkings_1.20.x) | MIT | B | P3 | Inventariado |
| more-red | More Red<br>`morered-1.20.1-4.0.0.4` | Fios de redstone, portas lógicas e cabos em feixe. Lado: ambos | — | [repositório](https://github.com/Commoble/morered) | MIT | C | P2 | Inventariado. No registro do Horizon, não testado: morered 0.2.15 (jogo 26.4.1) |
| more-red-x-cc-tweaked-compat | More Red x CC:Tweaked Compat<br>`MoreRed-CCT-Compat-1.20.1-1.0.0` | Liga cabos do More Red a computadores. Lado: ambos | cc-tweaked, more-red | [repositório](https://github.com/YuRaNnNzZZ/More-Red-CCT-Compat) | MIT (mods.toml) | C | P3 | Inventariado |
| mouse-tweaks | Mouse Tweaks<br>`MouseTweaks-forge-mc1.20.1-2.25.1` | Arrastar itens com o mouse. Lado: cliente | — | [repositório](https://github.com/YaLTeR/MouseTweaks) | BSD-3-Clause | D | – | Inventariado. No registro do Horizon, não testado: mouse_tweaks 2.31.1 (jogo 26.3) |
| my-server-is-compatible | My Server Is Compatible<br>`MyServerIsCompatible-1.20-1.0` | Oculta o aviso de servidor incompatível do Forge. Lado: cliente | — | [repositório](https://github.com/Focamacho/MyServerIsCompatible) | MIT | D | – | Inventariado |
| nan-health-fixer | NaN Health Fixer<br>`nanhealthfixer-1.20.1-0.0.1` | Corrige vida com valor inválido. Lado: servidor | — | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/nan-health-fixer) | MIT (mods.toml) | D | – | Inventariado |
| new-animals-for-terrafirmacraft | New Animals for TerraFirmaCraft<br>`TerraFirmaCraft_New_Animals` | Texturas de animais do TFC. Lado: não declarado · pacote de recursos | — | [CurseForge](https://www.curseforge.com/minecraft/texture-packs/new-animals-for-terrafirmacraft) | não verificada | B | P3 | Inventariado |
| not-enough-animations | Not Enough Animations<br>`notenoughanimations-forge-1.12.8-mc1.20.1` | Animações de primeira pessoa em terceira pessoa. Lado: cliente | — | [repositório](https://github.com/tr7zw/NotEnoughAnimations) | tr7zw-Protective-License | D | – | Inventariado |
| notenoughrecipebook | Not Enough Recipe Book [NERB]<br>`Not Enough Recipe Book-FORGE-0.4.1+1.20.1` | Remove o livro de receitas vanilla. Lado: ambos | architectury-api, shatterbyte-lib | [repositório](https://github.com/SSKirillSS/nerb) | **ARR** | D | – | Inventariado |
| oculus | Oculus<br>`oculus-mc1.20.1-1.8.0` | Carregador de shaders (Iris para Forge). Lado: cliente | embeddium<br>Exigido por 3 | [repositório](https://github.com/Asek3/Oculus) | LGPL-3.0 | D | – | Inventariado |
| packet-fixer | Packet Fixer<br>`packetfixer-3.3.2-1.18-1.20.4-merged` | Amplia limites de pacotes e NBT. Lado: ambos | — | [repositório](https://github.com/TonimatasDEV/PacketFixer) | MIT | D | – | Inventariado |
| pandalib | PandaLib<br>`pandalib-forge-0.4.2-1.20` | Biblioteca do Panda's Falling Trees. Lado: ambos | architectury-api | [repositório](https://github.com/ThePandaOliver/PandaLib) | LGPL-3.0 | D | – | Inventariado |
| pandas-falling-trees | Panda's Falling Tree's<br>`fallingtrees-forge-0.12.7-1.20` | Animação de queda de árvores. Lado: ambos | architectury-api, pandalib | [repositório](https://github.com/ThePandaOliver/Pandas-Falling-Trees) | GPL-3.0 | C | P3 | Inventariado. No registro do Horizon, não testado: fallingtrees 0.4.2 (jogo 26.4.1) |
| particle-core | Particle Core<br>`particle_core-0.3.3+1.20.1+forge` | Otimiza partículas. Lado: cliente | fzzy-config, kotlin-for-forge | [repositório](https://github.com/fzzyhmstrs/pc) | MIT | D | – | Inventariado |
| particular-reforged | Particular ✨ Reforged<br>`particular-1.20.1-Forge-1.6.2` | Partículas de ambiente. Lado: ambos | — | [repositório](https://github.com/Leclowndu93150/Particular) | LGPL-3.0 | C | P3 | Inventariado |
| patchouli | Patchouli<br>`Patchouli-1.20.1-85-FORGE` | Livros-guia por dados. Base do Field Guide do TFC. Lado: ambos | — | [repositório](https://github.com/VazkiiMods/Patchouli/) | CC-BY-NC-SA-3.0 | C | P2 | Inventariado |
| phoenixs-chromatic-colors | Phoenix's Chromatic Codes<br>`chromatic_codes-0.16.7` | Códigos de cor e efeitos de texto. Lado: não declarado | — | [repositório](https://github.com/invalid/pleasechangeme) | LGPL-3.0 (mods.toml) | C | P3 | Inventariado |
| pick-up-notifier | Pick Up Notifier [Forge & Fabric]<br>`PickUpNotifier-v8.0.0-1.20.1-Forge` | Avisos de itens coletados. Lado: cliente | puzzles-lib | [repositório](https://github.com/Fuzss/pickupnotifier) | MPL-2.0 | D | – | Inventariado. No registro do Horizon, não testado: pickupnotifier_port 0.1.1 (jogo 26.3) |
| placebo | Placebo<br>`Placebo-1.20.1-8.6.3` | Biblioteca de Shadows of Fire. Lado: não declarado | — | [repositório](https://github.com/Shadows-of-Fire/Placebo) | MIT | D | – | Inventariado |
| player-real-zero-gravity | Player: real zero gravity<br>`space_gravity-1.0.1` | Gravidade zero com rotação livre do jogador. Lado: ambos | — | [repositório](https://github.com/Chelovechic/player-real-space_gravity) | GPL-3.0 | E | P3 | Inventariado |
| playerrevive | PlayerRevive<br>`PlayerRevive_FORGE_v2.0.31_mc1.20.1` | Reanima jogadores caídos. Lado: ambos | creativecore | [repositório](https://github.com/CreativeMD/PlayerRevive) | LGPL-2.1 | C | P3 | Inventariado |
| polylib | PolyLib<br>`polylib-forge-2000.0.3-build.143` | Biblioteca da CreeperHost. Lado: ambos | — | [repositório](https://github.com/CreeperHost/PolyLib) | BSD-4-Clause | D | – | Inventariado |
| ponder-kjs | Ponder for KubeJS<br>`ponderjs-1.20.1-2.1.0` | Cenas Ponder do Create criadas por script. Lado: cliente | kubejs | [repositório](https://github.com/AlmostReliable/ponderjs) | MIT | C | P3 | Inventariado |
| primitive-creatures | Primitive creatures<br>`primitive_creatures_2.7forge1.20.1` | Criaturas primitivas inspiradas no TFC antigo. Lado: ambos | geckolib | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/primitive-creatures) | BSD-2-Clause | C | P3 | Inventariado |
| probejs | ProbeJS<br>`probejs-6.0.1-forge` | Autocompletar para quem escreve scripts. Não é exportado no pack. Lado: cliente | kubejs | [repositório](https://github.com/Prunoideae/ProbeJS) | Divergente: Modrinth LGPL-2.1; JAR GPL-3.0 | D | – | Inventariado |
| puzzles-lib | Puzzles Lib<br>`PuzzlesLib-v8.1.36-1.20.1-Forge` | Abstração multi-loader. Lado: ambos | —<br>Exigido por 5 | [repositório](https://github.com/Fuzss/puzzleslib) | MPL-2.0 | D | – | Inventariado |
| radium-reforged | Radium Reforged<br>`radium-mc1.20.1-0.12.4+git.26c9d8e` | Otimiza a simulação (Lithium para Forge). Lado: não declarado | — | [repositório](https://github.com/Reforged-Hub/radium-upstream) | LGPL-3.0 (mods.toml) | D | – | Inventariado |
| realm-rpg-fallen-adventurers | Realm RPG: Fallen Adventurers<br>`realmrpg_skeletons-1.1.0-forge-1.20.1` | Esqueletos com tesouros espalhados pelo mundo. Lado: ambos | — | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/realm-rpg-fallen-adventurers) | **ARR** | F | P3 | Inventariado |
| reliable-emi | Reliable EMI (REMI)<br>`remi-forge-1.20.1-4.9.3` | Ajustes do EMI. Lado: cliente | emi, yacl | [repositório](https://github.com/evanbones/emi-plus-plus) | MIT | D | – | Inventariado |
| reliable-recipes | Reliable Recipes<br>`reliable_recipes-3.9.1+1.20.1-forge` (MR) / `reliable_recipes-3.9.1-1.20.1-forge` (CF) | Altera receitas e tags por JSON. As regras do pack precisam ser aplicadas na conversão. Lado: ambos | — | [repositório](https://github.com/evanbones/Reliable-Recipes) | MIT | C | P1 | Inventariado |
| reliable-remover | Reliable Remover<br>`reliable_remover-3.10.1+1.20.1-forge` (MR) / `reliable_remover-3.10.1-1.20.1-forge` (CF) | Remove itens por JSON. As regras do pack precisam ser aplicadas na conversão. Lado: ambos | reliable-recipes | [repositório](https://github.com/evanbones/Reliable-Remover/) | MIT | C | P1 | Inventariado |
| resourceful-config | Resourceful Config<br>`resourcefulconfig-forge-1.20.1-2.1.3` | Biblioteca de configuração. Lado: ambos | — | [repositório](https://github.com/Team-Resourceful/Resourceful-Config) | MIT | D | – | Inventariado |
| resourceful-lib | Resourceful Lib<br>`resourcefullib-forge-1.20.1-2.1.29` | Biblioteca da Team Resourceful. Lado: ambos | — | [repositório](https://github.com/Team-Resourceful/ResourcefulLib) | MIT | D | – | Inventariado |
| rhino | Rhino<br>`rhino-forge-2001.2.3-build.10` | Interpretador JavaScript do KubeJS. Lado: ambos | — | [repositório](https://github.com/KubeJS-Mods/Rhino) | MPL-2.0 | D | – | Inventariado |
| sacks-n-such | Sacks 'N Such<br>`Sacks 'N Such-1.20.1-1.2.8` | Sacos e mochilas primitivas para TFC. Lado: ambos | modrinth:UHJfcchT (fora do lock), terrafirmacraft (embutido no Core) | [repositório](https://github.com/Traister101/Sacks-and-Such) | MIT | C | P2 | Inventariado |
| saturn | Saturn<br>`saturn-mc1.20.1-0.1.3` | Otimiza memória. Lado: ambos | — | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/saturn) | LGPL-3.0 | D | – | Inventariado |
| searchables | Searchables<br>`Searchables-forge-1.20.1-1.0.3` | Biblioteca de busca. Lado: cliente | — | [repositório](https://github.com/jaredlll08/searchables) | MIT | D | – | Inventariado |
| seasonhud | SeasonHud<br>`seasonhud-forge-1.20.1-2.0.12` | Mostra a estação do ano no HUD. Lado: cliente | — | [repositório](https://github.com/IanMods/SeasonHUD) | MIT | C | P3 | Inventariado |
| selene | Moonlight Lib<br>`moonlight-1.20-2.16.39-forge` | Moonlight: biblioteca de dados dinâmicos. Lado: ambos | — | [repositório](https://github.com/MehVahdJukaar/Moonlight/tree/multi-loader) | LGPL-with-additional-dependency-clause | D | – | Inventariado |
| shatterbyte-lib | ShatterLib \| OctoLib<br>`OctoLib-FORGE-0.5.0.2-1.20.1` (CF) / `OctoLib-FORGE-0.5.0.2+1.20.1` (MR) | Biblioteca da OctoStudios. Lado: ambos | architectury-api | [repositório](https://github.com/Octo-Studios/octo-lib) | **ARR** | D | – | Inventariado |
| showcaser | Showcaser<br>`showcaser-forge-1.7.4` | Compartilha itens e receitas no chat. Lado: ambos | architectury-api | [repositório](https://github.com/Lolens/showcaser) | LGPL-3.0 | D | – | Inventariado |
| simple-voice-chat | Simple Voice Chat<br>`voicechat-forge-1.20.1-2.6.28` | Voz por proximidade. Lado: ambos | — | [repositório](https://github.com/henkelmax/simple-voice-chat) | **ARR** | D | – | Inventariado. No registro do Horizon, não testado: voice_chat 1.1.2 (jogo 26.3) |
| simply-light | Simply Light<br>`simplylight-1.20.1-1.4.6-build.50` | Lâmpadas e painéis simples. Lado: não declarado | — | [repositório](https://github.com/Flanks255/simplylight) | MIT (mods.toml) | B | P3 | Inventariado. No registro do Horizon, não testado: simplylight 0.2.3 (jogo 26.3) |
| simply-stacked-dimensions | Simply Stacked Dimensions<br>`simplystacked-1.20-1.2` | Passagem entre dimensões por altura, definida em dados. Lado: não declarado | — | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/simply-stacked-dimensions) | MIT (mods.toml) | C | P2 | Inventariado |
| smartbrainlib | SmartBrainLib (Forge/Fabric/Quilt)<br>`SmartBrainLib-forge-1.20.1-1.15` | Biblioteca de IA de mobs. Lado: servidor | — | [repositório](https://github.com/Tslat/SmartBrainLib) | MPL-2.0 | D | – | Inventariado |
| smooth-boot-reloaded | Smooth Boot (Reloaded)<br>`smoothboot(reloaded)-mc1.20.1-0.0.4` | Escalonamento de threads na inicialização. Lado: ambos | — | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/smooth-boot-reloaded) | MIT | D | – | Inventariado |
| sodium-options-api | Sodium/Embeddium Options API<br>`sodium_options_api-2.0.0+1.20.1-forge` (MR) / `sodium_options_api-2.0.0-1.20.1-forge` (CF) | API de opções do Sodium. Lado: cliente | embeddium | [repositório](https://github.com/txnimc/SodiumOptionsAPI) | LGPL-3.0 | D | – | Inventariado |
| sophisticated-backpacks | Sophisticated Backpacks<br>`sophisticatedbackpacks-1.20.1-3.26.27.2293` | Mochilas com upgrades. O pack planeja trocar por GregPacks. Lado: ambos | sophisticated-core | [repositório](https://github.com/P3pp3rF1y/SophisticatedBackpacks) | **ARR** | F | P3 | Inventariado. No registro do Horizon, não testado: sophisticatedcore 0.5.2 (jogo 26.4.1) |
| sophisticated-core | Sophisticated Core<br>`sophisticatedcore-1.20.1-1.5.47.2523` | Biblioteca das mochilas Sophisticated. Lado: ambos | — | [repositório](https://github.com/P3pp3rF1y/SophisticatedCore) | **ARR** | D | – | Inventariado |
| soulbinding | Soulbinding<br>`SoulBinding1.20.1(Forge)vs1.0.2` | Itens que não se perdem na morte. Lado: não declarado | — | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/soulbinding) | **ARR** (mods.toml) | C | P3 | Inventariado |
| sound-physics-remastered | Sound Physics Remastered<br>`sound-physics-remastered-forge-1.20.1-1.5.1` | Reverberação e oclusão de som. Lado: cliente | — | [repositório](https://github.com/henkelmax/sound-physics-remastered) | GPL-3.0 | D | – | Inventariado. No registro do Horizon, não testado: sound_physics_remastered 1.0.0 (jogo 26.3) |
| species | Species<br>`species-3.5` | Mobs fictícios com funções próprias. Lado: ambos | — | [repositório](https://github.com/Peculiar-Room/Species) | **ARR** | F | P3 | Inventariado |
| splice | Splice<br>`Splice-Modern-0.3.3` | Une arquivos de idioma fragmentados do pack. Lado: não declarado | — | [repositório](https://github.com/TerraFirmaGreg-Team/Splice) | Divergente: Modrinth LGPL-3.0; JAR MIT | D | – | Inventariado |
| strut-your-stuff | Strut Your Stuff (Library)<br>`struts-1.1.1+mc1.20.1` | Vigas entre dois pontos, com biblioteca para outros mods. Lado: ambos | — | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/strut-your-stuff) | MIT | C | P3 | Inventariado |
| supermartijn642s-config-lib | SuperMartijn642's Config Lib<br>`supermartijn642configlib-1.1.8-forge-mc1.20` | Biblioteca de configuração. Lado: ambos | — | [repositório](https://github.com/SuperMartijn642/SuperMartijn642sConfigLib) | **ARR** | D | – | Inventariado |
| tacz-ammo-query | TaCZ Ammo Query<br>`taczammoquery-1.20.1-1.0.0` | Mostra no JEI as armas de cada munição. Lado: não declarado | timeless-and-classics-zero | [repositório](https://github.com/toml-lang/toml) | MIT (mods.toml) | C | P3 | Inventariado |
| tacz-applied-ammo-box | [TaCZ] Applied Ammo Box<br>`applied_ammo_box-1.20.1-1.2.4` | Caixas de munição ligadas à rede AE2. Lado: ambos | ae2 (atendido por ae2-uelm), timeless-and-classics-zero | [repositório](https://github.com/nanaios-modding/Applied-Ammo-Box) | GPL-3.0 | C | P3 | Inventariado |
| tacz-js | TaCZ JS<br>`taczjs-forge-1.4.2+mc1.20.1` | Integra TaCZ ao KubeJS. Lado: não declarado | kubejs, timeless-and-classics-zero | [repositório](https://github.com/gizmo-ds/taczjs-mod) | GPL-3.0 | C | P3 | Inventariado |
| tacz-sbw-playerrevive-gun-mod-compitability | [TaCZ/SBW] PlayerRevive gun mod compitability<br>`playerrevive_compat-1.0.4-daf51f2` | Compatibiliza PlayerRevive com mods de armas. Lado: não declarado | playerrevive | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/tacz-sbw-playerrevive-gun-mod-compitability) | GPL-3.0 (mods.toml) | D | – | Inventariado |
| tacz-tweaks | TaCZ Tweaks<br>`tacz-tweaks-2.14.2-all` | Ajustes de jogabilidade para TaCZ. Lado: ambos | kotlin-for-forge, timeless-and-classics-zero, yacl | [repositório](https://github.com/MUKSC/TaCZTweaks) | GPL-3.0 | C | P3 | Inventariado |
| terrafirmacraft-vexxed-visuals | Vexxed Visuals: TerraFirmaCraft<br>`Vexxed_Visuals_TFC_v1.2.7.1` | Texturas do TFC mais próximas do vanilla atual. Lado: cliente · pacote de recursos | — | [CurseForge](https://www.curseforge.com/minecraft/texture-packs/terrafirmacraft-vexxed-visuals) | EUPL-1.2 | B | P3 | Inventariado |
| terrafirmagreg-shaders | TerraFirmaGreg-Shaders<br>`TerraFirmaGreg-Shaders-Complementary-3.1.6` | Variante do shader Complementary mantida pelo pack. Lado: cliente · shader | — | [repositório](https://github.com/TerraFirmaGreg-Team/Shaders-Complementary) | LGPL-3.0 | G | P3 | Inventariado |
| tfc-aged-alcohol | TFC Aged Alcohol<br>`TFCAgedAlcohol-1.20.1-2.3` | Bebidas envelhecidas com efeitos para TFC. Lado: não declarado | terrafirmacraft (embutido no Core) | [repositório](https://github.com/HermitOwO/TFC-Aged-Alcohol) | LGPL-3.0 | C | P3 | Inventariado |
| tfc-ambiental-refreshed | TFC Ambiental Refreshed<br>`TFC_Ambiental_Refreshed_1.18-1.21.1` | Texturas do TFC Ambiental. Lado: cliente · pacote de recursos | — | [CurseForge](https://www.curseforge.com/minecraft/texture-packs/tfc-ambiental-refreshed) | **ARR** | F | P3 | Inventariado |
| tfc-anvil-helper-patched | TFC Anvil Helper Patched<br>`Perfected Anvil Helper` | Guia visual na interface da bigorna do TFC. Lado: não declarado · pacote de recursos | — | [repositório](https://github.com/SokvisalMong/PerfectAnvilFix) | CC-BY-4.0 | B | P2 | Inventariado |
| tfc-better-blast-furnace | TFC Better Blast Furnace<br>`TFCBetterBlastFurnace-1.20.1-1.0.2` | Isolamento compacto do alto-forno do TFC. Lado: ambos | terrafirmacraft (embutido no Core) | [repositório](https://github.com/yorkeJohn/TFC-Better-Blast-Furnace) | Apache-2.0 | C | P1 | Inventariado |
| tfc-canes | TFC Canes<br>`tfccanes-2.1.2` | Bengalas para TFC. Lado: ambos | terrafirmacraft (embutido no Core) | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/tfc-canes) | MIT | C | P3 | Inventariado |
| tfc-grooming-station | TFC Grooming Station<br>`tfcgroomer-1.20.1-0.2.4` (CF) / `tfcgroomer-1.20.1-0.2.3` (MR) | Estações que domesticam animais do TFC. Lado: ambos | terrafirmacraft (embutido no Core) | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/tfc-grooming-station) | **ARR** | C | P3 | Inventariado |
| tfc-lunch-box | TFC Lunch Box<br>`tfclunchbox-1.20.1-1.0.0.29` | Lancheira que conserva alimentos do TFC. Lado: ambos | terrafirmacraft (embutido no Core) | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/tfc-lunch-box) | MIT | C | P2 | Inventariado |
| tfc-punishment-for-death | TFC Punishment for Death<br>`TFC_punishment_for_death-1.20.1-1.0.0.16` | Penalidades de fome e sede após a morte. Lado: ambos | terrafirmacraft (embutido no Core) | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/tfc-punishment-for-death) | MIT | C | P2 | Inventariado |
| tfc-ruined-world | TFC ruined world<br>`tfcstructuremodc-0.0.4` | Estruturas em ruínas para o mundo do TFC. Lado: não declarado | — | [repositório](https://github.com/toml-lang/toml) | **ARR** (mods.toml) | B | P3 | Inventariado |
| tfc-ruins | TFC Ruins - Structures for TerraFirmaCraft<br>`tfc_ruins-1.0.1-forge-1.20.1` | Pequenas ruínas geradas no mundo do TFC. Lado: servidor | terrafirmacraft (embutido no Core) | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/tfc-ruins) | **ARR** | B | P3 | Inventariado |
| tfc-scraping-knives | Tfc Scraping Knives<br>`tfcscraping-1.0.2` | Facas raspadoras para o couro do TFC. Lado: não declarado | terrafirmacraft (embutido no Core) | [repositório](https://github.com/redstoneguy10ls/tfc-scrapingknifes) | MIT | C | P2 | Inventariado |
| tfc-support-indicator | TFC Support Indicator<br>`tfc_support_indicator-1.0.7+mc1.20.1` | Mostra no Jade se o bloco tem sustentação. Lado: cliente | jade, terrafirmacraft (embutido no Core) | [repositório](https://github.com/Floweynt/tfc-support-indicator) | GPL-3.0 | C | P3 | Inventariado |
| tfc-tumbleweed | TFC Tumbleweed<br>`TFCTumbleweed-1.20.1-1.2.2` | Integra Tumbleweed ao TFC. Lado: ambos | terrafirmacraft (embutido no Core), tumbleweed | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/tfc-tumbleweed) | BSD-2-Clause | C | P3 | Inventariado |
| tfc-vessel-tooltip | TFC Vessel Tooltip<br>`TFCVesselTooltip-1.20.1-1.1` | Prévia da liga dentro do vaso do TFC. Lado: cliente | terrafirmacraft (embutido no Core) | [repositório](https://github.com/HermitOwO/TFC-Vessel-Tooltip/) | MIT | C | P1 | Inventariado |
| tfc-weld-button | TFC Weld Button<br>`TFCWeldButton-1.20.1-1.1` | Botão de solda na bigorna do TFC. Lado: ambos | terrafirmacraft (embutido no Core) | [repositório](https://github.com/HermitOwO/TFC-Weld-Button) | MIT | C | P1 | Inventariado |
| tfcgenviewer | TFCGenViewer<br>`tfcgenviewer-1.20.1-1.5.1` | Prévia do mundo TFC antes da criação. Lado: ambos | terrafirmacraft (embutido no Core) | [repositório](https://github.com/Notenoughmail/TFCGenViewer) | MIT | C | P3 | Inventariado |
| timeless-and-classics-zero | [TaCZ] Timeless and Classics Zero Guns<br>`tacz-1.20.1-1.1.8-hotfix2` | Armas de fogo com anexos e pacotes de armas. Lado: ambos | —<br>Exigido por 4 | [repositório](https://github.com/MCModderAnchor/TACZ) | GPL-3.0 | C | P3 | Inventariado. No registro do Horizon, não testado: tacz 0.1.0 (jogo 26.3) |
| timeoutfixes | TimeoutFixes<br>`timeout_fixes-1.20.1-1.0.0` | Amplia tempos limite de rede. Lado: não declarado | — | [repositório](https://github.com/toml-lang/toml) | **ARR** (mods.toml) | D | – | Inventariado |
| tmrv | TooManyRecipeViewers (TMRV)<br>`toomanyrecipeviewers-0.8.1+mc.20.1` | Roda plugins JEI dentro do EMI. Lado: cliente | emi | [repositório](https://github.com/Nolij/TooManyRecipeViewers) | OSL-3.0 | D | – | Inventariado |
| too-fast | Too Fast<br>`toofast-1.20-0.4.3.5` | Remove o aviso "moved too quickly". Lado: servidor | — | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/too-fast) | **ARR** | D | – | Inventariado. No registro do Horizon, não testado: imfast 0.2.3 (jogo 26.3) |
| tool-belt | Tool Belt<br>`ToolBelt-1.20.1-1.20.03` | Cinto de ferramentas. Lado: não declarado | — | [repositório](https://github.com/gigaherz/ToolBelt) | BSD-3-Clause (mods.toml) | C | P3 | Inventariado. No registro do Horizon, não testado: toolbelt 0.2.16 (jogo 26.4.1) |
| transport-simulator-official-vehicle-set | Immersive Vehicles (MTS/IV) - Official Content Pack - [OCP] - Planes, Cars, Helicopters & More!<br>`MTS-Official-Pack-1.20.1-V30` | Pacote oficial de veículos para Immersive Vehicles. Lado: não declarado | minecraft-transport-simulator | [repositório](https://github.com/toml-lang/toml) | **ARR** (mods.toml) | F | P3 | Inventariado |
| tumbleweed | Tumbleweed<br>`Tumbleweed-forge-1.20.1-0.5.5` | Plantas rolantes do deserto. Lado: não declarado | — | [repositório](https://github.com/konwboj/Tumbleweed) | LGPL-3.0 | C | P3 | Inventariado |
| u-team-core | U Team Core<br>`u_team_core-forge-1.20.1-5.1.4.382` | Biblioteca da U-Team. Lado: ambos | — | [repositório](https://github.com/MC-U-Team/U-Team-Core) | Apache-2.0 | D | – | Inventariado |
| unilib | UniLib<br>`UniLib-1.2.1+1.20.1-forge` | Biblioteca do CraftPresence. Lado: cliente | — | [repositório](https://gitlab.com/CDAGaming/UniLib/) | MIT | D | – | Inventariado |
| vintage-kubejs | Vintage KubeJS<br>`vintage_kubejs-1.20.1-1.0.0rc-2` | Expõe ao KubeJS as receitas do Vintage Improvements. Lado: ambos | create, kubejs, kubejs-create | [repositório](https://github.com/Negodya1/Vintage-KubeJS) | MIT | C | P1 | Inventariado |
| wakes-reforged | Wakes Reforged<br>`wakes-1.20.1-Forge-1.4.1` | Esteiras visuais na água. Lado: ambos | — | [repositório](https://github.com/Leclowndu93150/Wakes) | GPL-3.0 | C | P3 | Inventariado |
| wans-ancient-beasts | Wan's Ancient Beasts<br>`wab-1.20.1-1.4.2` (MR) / `wan_ancient_beasts-forge_1.20.1_1.4.3` (CF) | Animais pré-históricos. Lado: ambos | geckolib | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/wans-ancient-beasts) | **ARR** | F | P3 | Inventariado |
| xaeros-minimap | Xaero's Minimap<br>`xaerominimap-forge-1.20.1-26.6.0` | Minimapa. O registro tem alternativa oficial (minimap). Lado: ambos | — | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/xaeros-minimap) | **ARR** | D | – | Inventariado |
| xaeros-world-map | Xaero's World Map<br>`xaeroworldmap-forge-1.20.1-1.47.0` | Mapa do mundo. Lado: ambos | — | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/xaeros-world-map) | **ARR** | D | – | Inventariado. No registro do Horizon, não testado: world_atlas 0.4.1 (jogo 26.3) |
| yacl | YetAnotherConfigLib<br>`yet_another_config_lib_v3-3.6.6+1.20.1-forge` | Biblioteca de configuração. Lado: ambos | —<br>Exigido por 3 | [repositório](https://github.com/isXander/YetAnotherConfigLib) | LGPL-3.0 | D | – | Inventariado |
| yeetusexperimentus | Yeetus Experimentus<br>`YeetusExperimentus-Forge-2.3.1-build.6+mc1.20.1` | Oculta o aviso de mundo experimental. Lado: não declarado | — | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/yeetusexperimentus) | **ARR** (mods.toml) | D | – | Inventariado |

## Conteúdo próprio do pack

Contagens **estáticas de texto** sobre os arquivos da tag 0.13.21. Nenhum script foi executado. Um laço pode gerar centenas de receitas a partir de uma única chamada, então estes números não equivalem ao total de receitas no jogo.

### Scripts KubeJS

| Tipo | Arquivos | Linhas | Linhas de código | Arquivos no dev | Linhas no dev |
| --- | --- | --- | --- | --- | --- |
| startup_scripts | 131 | 14.777 | 11.741 | 132 | 14.824 |
| server_scripts | 362 | 73.849 | 58.334 | 363 | 73.970 |
| client_scripts | 8 | 1.675 | 1.393 | 9 | 1.845 |
| **Total** | 501 | 90.301 | 71.468 | 504 | 90.639 |

"Linhas de código" exclui linhas vazias e comentários. O dev é o commit `61f5a47400`.

### Chamadas de receita nos scripts de servidor

Foram contadas 3.606 chamadas `event.recipes.*` e 2.716 chamadas genéricas.

| Origem | Chamadas | Tipos distintos | Tipos mais frequentes |
| --- | --- | --- | --- |
| `event.recipes.gtceu` | 2.547 | 76 | assembler 758, shaped 199, chemical_reactor 164, chemical_bath 161, mixer 131, packer 88 |
| `event.recipes.tfc` | 578 | 28 | barrel_sealed 62, heating 61, landslide 48, advanced_shapeless_crafting 44, knapping 41, anvil 38 |
| atalhos sem namespace (`event.recipes.createX`) | 130 | 8 | createDeploying 57, createItemApplication 27, createSequencedAssembly 19, createMilling 13, createMechanicalCrafting 8, createFilling 2 |
| `event.recipes.greate` | 88 | 4 | pressing 54, compacting 16, splashing 10, mixing 8 |
| `event.recipes.vintageimprovements` | 86 | 8 | vacuumizing 31, curving 16, coiling 12, polishing 9, pressurizing 8, centrifugation 5 |
| `event.recipes.firmalife` | 73 | 6 | mixing_bowl 29, vat 26, stomping 8, drying 5, oven 4, smoking 1 |
| `event.recipes.create` | 54 | 7 | mechanical_crafting 16, deploying 15, sandpaper_polishing 11, filling 5, sequenced_assembly 4, mixing 2 |
| `event.recipes.deafission` | 21 | 6 | fission_reactor_fuel 7, fission_reactor_coolant 6, fission_reactor_processing 4, hb_import 2, fission_reactor_coolant_smr 1, hb_export 1 |
| `event.recipes.afc` | 20 | 1 | tree_tapping 20 |
| `event.recipes.kubejs` | 4 | 2 | shaped 2, shapeless 2 |
| `event.recipes.minecraft` | 4 | 1 | crafting_shapeless 4 |
| `event.recipes.tfg` | 1 | 1 | gas_burner_fuel 1 |

| Chamada genérica | Quantidade |
| --- | --- |
| `event.remove` | 1.068 |
| `event.shaped` | 826 |
| `event.shapeless` | 432 |
| `event.stonecutting` | 139 |
| `event.custom` | 122 |
| `event.replaceInput` | 86 |
| `event.smelting` | 37 |
| `event.replaceOutput` | 6 |

Há ainda 4.141 chamadas `event.add`, das quais 4.112 em arquivos com "tag" no nome.

### Eventos e registros

- **Eventos com mais ouvintes:** `ItemEvents.foodEaten` 11, `ServerEvents.tags` 9, `GTCEuStartupEvents.registry` 8, `BlockEvents.rightClicked` 6, `StartupEvents.registry` 5, `TFCEvents.createChunkDataProvider` 5, `StartupEvents.modifyCreativeTab` 4, `FTBQuestsEvents.completed` 3, `BlockEvents.broken` 2, `PlayerEvents.tick` 2, `BlockEvents.modification` 1, `BlockEvents.placed` 1, `EntityEvents.spawned` 1, `FTBFilterSystemEvents.customFilter` 1. São 39 tipos e 84 chamadas.
- **`event.create` nos scripts de inicialização:** 842 chamadas. Por pasta: tfg 824, gtceu 13, create 4, ae2 1.

### Scripts por pasta

| Pasta | Servidor: arquivos | Servidor: linhas | Servidor: receitas | Inicialização: arquivos | Inicialização: linhas |
| --- | --- | --- | --- | --- | --- |
| tfg | 158 | 36.320 | 2.214 | 86 | 11.389 |
| immersive_vehicles | 9 | 3.912 | 291 | 0 | 0 |
| tfc | 8 | 2.702 | 133 | 2 | 539 |
| gregtech | 8 | 3.010 | 201 | 0 | 0 |
| create | 2 | 2.592 | 267 | 3 | 64 |
| ae2 | 3 | 2.403 | 219 | 3 | 219 |
| tacz | 8 | 1.310 | 96 | 1 | 457 |
| minecraft | 6 | 1.373 | 106 | 2 | 221 |
| greate | 5 | 1.363 | 146 | 3 | 190 |
| railways | 4 | 1.360 | 219 | 1 | 21 |
| firmalife | 3 | 1.122 | 99 | 2 | 65 |
| gtceu | 0 | 0 | 0 | 5 | 938 |
| ad_astra | 4 | 781 | 65 | 2 | 139 |
| gregpacks | 3 | 714 | 73 | 0 | 0 |
| extended_ae2 | 1 | 704 | 43 | 0 | 0 |
| mega_cells | 1 | 693 | 52 | 0 | 0 |
| rnr | 2 | 661 | 65 | 1 | 9 |
| framed_blocks | 2 | 659 | 49 | 0 | 0 |
| grapplemod | 1 | 654 | 4 | 0 | 0 |
| vintage_improvements | 2 | 635 | 47 | 1 | 12 |
| createdeco | 3 | 604 | 62 | 1 | 32 |
| domum_ornamentum | 2 | 545 | 27 | 1 | 21 |
| afc | 3 | 439 | 32 | 1 | 82 |
| immersive_aircraft | 1 | 471 | 37 | 0 | 0 |
| (raiz) | 1 | 333 | 0 | 1 | 99 |
| wan_ancient_beasts | 4 | 405 | 15 | 1 | 16 |
| tfctextile | 1 | 378 | 41 | 1 | 14 |
| create_sound_of_steam | 1 | 375 | 33 | 0 | 0 |
| sacksnstuff | 2 | 361 | 32 | 0 | 0 |
| species | 4 | 314 | 27 | 1 | 21 |
| computer_craft | 3 | 311 | 25 | 1 | 21 |
| primitive_creatures | 3 | 328 | 5 | 0 | 0 |
| macaws_for_tfc | 2 | 256 | 6 | 1 | 8 |
| exposure | 2 | 249 | 25 | 0 | 0 |
| create_fluidlogistics | 2 | 229 | 27 | 0 | 0 |
| tfcambiental | 2 | 207 | 22 | 0 | 0 |
| create_additions | 4 | 203 | 10 | 0 | 0 |
| beneath | 3 | 174 | 8 | 2 | 24 |
| create_copycats | 2 | 191 | 24 | 0 | 0 |
| create_steam_powered | 2 | 186 | 16 | 0 | 0 |
| water_flasks | 2 | 180 | 20 | 0 | 0 |
| more_red | 2 | 176 | 15 | 0 | 0 |
| simplylight | 1 | 171 | 17 | 0 | 0 |
| create_extra_gauges | 1 | 161 | 14 | 0 | 0 |
| modern_markings | 2 | 160 | 4 | 0 | 0 |
| jellies | 3 | 157 | 16 | 0 | 0 |
| diggerhelmet | 2 | 156 | 9 | 0 | 0 |
| every_compat | 2 | 147 | 10 | 0 | 0 |
| alekiships | 1 | 143 | 15 | 0 | 0 |
| create_connected | 2 | 120 | 10 | 1 | 17 |
| gtcables | 2 | 136 | 15 | 0 | 0 |
| advancedperipherals | 1 | 135 | 14 | 0 | 0 |
| firmaciv | 2 | 125 | 14 | 1 | 9 |
| realmrpg_skeletons | 1 | 126 | 0 | 0 | 0 |
| chalk | 2 | 125 | 13 | 0 | 0 |
| fowl_play | 1 | 121 | 0 | 0 | 0 |
| chimes | 2 | 113 | 7 | 0 | 0 |
| joy_of_painting | 2 | 111 | 4 | 0 | 0 |
| create_hypertube | 1 | 101 | 13 | 0 | 0 |
| tfchotornot | 2 | 87 | 1 | 1 | 12 |
| ae2wtlib | 1 | 89 | 5 | 0 | 0 |
| constructionwand | 2 | 85 | 6 | 0 | 0 |
| cosy_critters | 1 | 85 | 0 | 0 | 0 |
| ftb_quests | 4 | 82 | 0 | 0 | 0 |
| etched | 1 | 79 | 13 | 0 | 0 |
| create_railways_navigator | 1 | 76 | 4 | 0 | 0 |
| tfclunchbox | 3 | 75 | 2 | 0 | 0 |
| buildinggadgets2 | 1 | 73 | 8 | 0 | 0 |
| arthropocolypse | 2 | 57 | 0 | 1 | 12 |
| framedblocks | 0 | 0 | 0 | 1 | 66 |
| comforts | 1 | 58 | 8 | 0 | 0 |
| me_requester | 1 | 56 | 3 | 0 | 0 |
| minecolonies | 1 | 54 | 3 | 0 | 0 |
| gtceu_terminal | 1 | 51 | 3 | 0 | 0 |
| hangglider | 1 | 51 | 4 | 0 | 0 |
| mattter_manipulator | 1 | 49 | 3 | 0 | 0 |
| cccbridge | 1 | 46 | 4 | 0 | 0 |
| endermanoverhaul | 2 | 46 | 4 | 0 | 0 |
| create_horse_power | 1 | 43 | 3 | 0 | 0 |
| asticor_carts | 1 | 36 | 2 | 0 | 0 |
| ae2iec | 1 | 35 | 2 | 0 | 0 |
| soulbound | 2 | 35 | 1 | 0 | 0 |
| tfcbetterbf | 2 | 35 | 4 | 0 | 0 |
| crafting_station | 1 | 8 | 0 | 1 | 23 |
| gtmoderntuilities | 1 | 28 | 0 | 0 | 0 |
| sacksnsuch | 0 | 0 | 0 | 1 | 23 |
| create_stock_bridge | 2 | 22 | 1 | 0 | 0 |
| tfc_grooming_station | 1 | 21 | 1 | 0 | 0 |
| tfcchannelcasting | 1 | 21 | 0 | 0 | 0 |
| ae2na | 1 | 19 | 1 | 0 | 0 |
| create_picky_wheels | 1 | 18 | 0 | 0 | 0 |
| expanded_ae2 | 2 | 18 | 0 | 0 | 0 |
| measurements | 1 | 18 | 1 | 0 | 0 |
| tfc_scraping | 2 | 18 | 0 | 0 | 0 |
| mtsofficialpack | 1 | 17 | 0 | 0 | 0 |
| blockrunner | 1 | 16 | 0 | 0 | 0 |
| sandworm | 1 | 16 | 1 | 0 | 0 |
| via_romana | 1 | 15 | 1 | 0 | 0 |
| soulbind | 0 | 0 | 0 | 1 | 14 |
| deafission | 1 | 10 | 0 | 0 | 0 |
| lootr | 1 | 10 | 0 | 0 | 0 |

"Receitas" soma `event.recipes.*` e as criações genéricas, sem remoções nem substituições. As pastas `cccbridge`, `chimes`, `create_extra_gauges`, `create_railways_navigator`, `create_sound_of_steam`, `minecolonies`, `via_romana` citam mods sem projeto de mesmo nome no lock. Falta verificar se esses scripts têm efeito.

### Dados e recursos

- **`kubejs/data`:** 2.899 arquivos, sendo 2.383 JSON. Extensões: `.json` 2.383, `.nbt` 514, `.zip` 2. Namespaces: tfg 2.066, tfc 247, minecraft 226, realmrpg_skeletons 93, firmalife 36, species 35. Tipos: worldgen 1.552, structures 514, loot_tables 458, trim_material 94, forge 60, tfc 56, fake_loot 39, tfg 32.
- **`kubejs/assets`:** 11.995 arquivos. Extensões: `.json` 6.684, `.png` 4.937, `.mcmeta` 362, `.nbt` 3, `.psd` 3, `.obj` 2. Namespaces: tfg 5.053, tfc 1.300, gtceu 1.045, betterend 979, firmalife 658, xaerominimap 354.
- **`.pakku/client-overrides`:** 66 arquivos, com os pacotes de recursos Vexxed-TFG e `midnight_but_it_works.zip`.

### Missões (FTB Quests)

18 capítulos em 5 grupos, com **1.145 missões**, 1.855 tarefas, 16 recompensas e 1.338 ligações de dependência. Há ainda 171 atalhos que repetem missões em outros capítulos. Tipos de tarefa: item 1.669, checkmark 154, observation 20, dimension 8, kill 2, biome 1, gamestage 1.

| Capítulo | Missões | Tarefas | Recompensas |
| --- | --- | --- | --- |
| questsmetallurgy | 114 | 196 | 1 |
| tips__tools | 103 | 192 | 0 |
| ev__extreme_voltage | 101 | 192 | 3 |
| lv__low_voltage | 91 | 125 | 1 |
| mv__medium_voltage | 84 | 148 | 0 |
| questsstoneage | 79 | 133 | 4 |
| chemical_elements | 78 | 88 | 0 |
| hv__high_voltage | 78 | 141 | 1 |
| applied_energistics_2 | 69 | 108 | 2 |
| tips__combat | 60 | 101 | 0 |
| cc | 55 | 61 | 0 |
| tips__transportation | 55 | 96 | 0 |
| gregtech_energy | 53 | 94 | 0 |
| questssteam_age | 53 | 96 | 0 |
| ore_processing | 43 | 61 | 0 |
| progression | 18 | 14 | 0 |
| queststfg | 8 | 6 | 4 |
| iv__insane_voltage | 3 | 3 | 0 |

### Configurações que mudam o comportamento

A pasta `config/` tem 559 arquivos e `defaultconfigs/` tem 54.

**GregTech** (`config/gtceu.yaml`): 27 de 144 opções com padrão declarado no próprio arquivo foram alteradas.

| Opção | Padrão | Pack |
| --- | --- | --- |
| `recipes.generateLowQualityGems` | `false` | `true` |
| `recipes.harderRods` | `true` | `false` |
| `recipes.harderBrickRecipes` | `false` | `true` |
| `recipes.nerfWoodCrafting` | `false` | `true` |
| `recipes.hardWoodRecipes` | `false` | `true` |
| `recipes.hardRedstoneRecipes` | `false` | `true` |
| `recipes.hardToolArmorRecipes` | `false` | `true` |
| `recipes.hardDyeRecipes` | `false` | `true` |
| `recipes.removeVanillaBlockRecipes` | `false` | `true` |
| `worldgen.rubberTreeSpawnChance` | `0.5` | `0.0` |
| `worldgen.increaseDungeonLoot` | `true` | `false` |
| `worldgen.addLoot` | `true` | `false` |
| `worldgen.oreVeins.oreIndicators` | `true` | `false` |
| `machines.shouldWeatherOrTerrainExplosion` | `false` | `true` |
| `machines.steelSteamMultiblocks` | `false` | `true` |
| `machines.replaceMinedBlocksWith` | `minecraft:cobblestone` | `tfc:rock/hardened/rhyolite` |
| `machines.enableWorldAccelerators` | `true` | `false` |
| `machines.doBedrockOres` | `false` | `true` |
| `machines.orderedAssemblyLineFluids` | `true` | `false` |
| `client.armorHud.hudLocation` | `1` | `2` |
| `client.armorHud.hudOffsetX` | `0` | `60` |
| `client.armorHud.hudOffsetY` | `0` | `3` |
| `tools.nanoSaber.zombieSpawnWithSabers` | `true` | `false` |
| `compat.energy.enableFEConverters` | `false` | `true` |
| `compat.ae2.meHatchEnergyUsage` | `4.0AE/t` | `1.0` |
| `compat.minimap.surfaceRockProspectRange` | `24` | `1` |
| `compat.minimap.direction` | `"VERTICAL"` | `HORIZONTAL` |

**TerraFirmaCraft** (`defaultconfigs/tfc-server.toml`): 21 de 166 opções comparáveis diferem do padrão em `ServerConfig.java` do Core 0.9.38. O arquivo tem 308 chaves de nome único; as demais não puderam ser comparadas automaticamente.

| Opção | Padrão | Pack |
| --- | --- | --- |
| `general.enableNetherPortals` | `false` | `true` |
| `blocks.candle.candleTicks` | `264000` | `744000` |
| `blocks.crucible.crucibleCapacity` | `4000` | `4608` |
| `blocks.composter.composterTicks` | `288000` | `144000` |
| `blocks.pumpkin.enablePumpkinCarving` | `true` | `false` |
| `blocks.mud.enableDirtToMudCreation` | `true` | `false` |
| `items.smallVessel.smallVesselCapacity` | `3000` | `3024` |
| `items.molds.moldPickaxeHeadCapacity` | `100` | `144` |
| `items.molds.moldPropickHeadCapacity` | `100` | `144` |
| `items.molds.moldAxeHeadCapacity` | `100` | `144` |
| `items.molds.moldShovelHeadCapacity` | `100` | `144` |
| `items.molds.moldHoeHeadCapacity` | `100` | `144` |
| `items.molds.moldChiselHeadCapacity` | `100` | `144` |
| `items.molds.moldHammerHeadCapacity` | `100` | `144` |
| `items.molds.moldSawBladeCapacity` | `100` | `144` |
| `items.molds.moldJavelinHeadCapacity` | `100` | `144` |
| `items.molds.moldSwordBladeCapacity` | `200` | `288` |
| `items.molds.moldMaceHeadCapacity` | `200` | `288` |
| `items.molds.moldKnifeBladeCapacity` | `100` | `144` |
| `mechanics.heat.itemCoolingModifier` | `0.8` | `0.5` |
| `mechanics.fluids.enableBucketsPlacingSources1` | `false` | `true` |

O servidor dedicado recebe outra cópia desse arquivo, em `.pakku/server-overrides`. Ela muda dois valores: `enableNetherPortals = false` e `foodDecayModifier = 0.5`, contra `true` e `1.0` no cliente. Também afetam a adaptação `config/tfc-common.toml` (mês de 8 dias, início no dia 40, mundo `tfc:overworld`), `config/greate-recipes.yaml`, `config/reliable_remover` e `config/reliable_recipes`.

## Diferenças entre a versão 0.13.21 e o dev

Comparação de árvores Git entre a tag e `61f5a474002f8b1d797d8b82d40a705049233054` (dev, 25/12/2026).

- **Mods:** nenhuma diferença. `pakku-lock.json` e `pakku.json` têm o mesmo hash nos dois commits.
- **Arquivos:** 16.177 na tag e 16.325 no dev. 575 diferem: 427 modificados, 148 novos.
- **Concentração:** 555 estão em `kubejs/assets`, sobretudo traduções. Só 18 afetam scripts, dados ou configurações.

| Situação | Arquivo |
| --- | --- |
| Novo | `config/reliable_recipes/mcw_tfc_aio.json` |
| Novo | `config/reliable_remover/mcw_tfc_aio.json` |
| Modificado | `defaultconfigs/createhorsepower-server.toml` |
| Novo | `kubejs/client_scripts/ponder/fan.js` |
| Modificado | `kubejs/client_scripts/ponder/tags.js` |
| Modificado | `kubejs/server_scripts/gregpacks/tags.js` |
| Modificado | `kubejs/server_scripts/gregtech/data.js` |
| Modificado | `kubejs/server_scripts/tfc/recipes.js` |
| Modificado | `kubejs/server_scripts/tfg/data.js` |
| Modificado | `kubejs/server_scripts/tfg/events.js` |
| Modificado | `kubejs/server_scripts/tfg/machines/tags.facades.js` |
| Modificado | `kubejs/server_scripts/tfg/recipes.js` |
| Novo | `kubejs/server_scripts/tfg/roofs/recipes.roofs.js` |
| Modificado | `kubejs/server_scripts/tfg/tags.js` |
| Modificado | `kubejs/startup_scripts/macaws_for_tfc/creative_tab.js` |
| Modificado | `kubejs/startup_scripts/tfg/blocks.js` |
| Modificado | `kubejs/startup_scripts/tfg/primitive/blocks.vases.js` |
| Novo | `kubejs/startup_scripts/tfg/roofs/blocks.roofs.js` |
