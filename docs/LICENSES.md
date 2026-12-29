# Licenças e procedência

Leitura técnica das licenças, feita em 2026-12-25 e 2026-12-26 sobre o TerraFirmaGreg Modern 0.13.21. **Não é parecer jurídico.** O que vale para o projeto publicado está em [NOTICE.md](../NOTICE.md).

## Alertas

1. **Create:** o código é MIT, mas todo o diretório `assets/` tem todos os direitos reservados (ARR). Texturas, modelos e sons não podem ser redistribuídos.
2. **Ad Astra:** código e `data/` são MIT. Texturas, modelos e sons são ARR.
3. **FTB (Quests, Library, Teams, Chunks e outros):** ARR, inclusive o código, que é apenas visível. As missões do pack são arquivos do repositório do modpack e seguem a licença dele.
4. **Applied Energistics 2:** código LGPL-3.0, mas texturas e modelos são CC BY-NC-SA 3.0, sem uso comercial. A licença do fork UELM, usado no pack, não foi localizada.
5. **BetterEnd dentro do pack:** `kubejs/assets/betterend` tem 979 arquivos copiados desse mod, dos quais 364 são PNG. O pack os trata como MIT. Um deles, `lang/de_de.json`, já era CC BY-NC-SA 4.0 na época da cópia. Em novembro de 2026 o autor publicou termos que reservam direitos sobre os demais e proíbem extraí-los. A situação das cópias antigas é incerta: **não use esses arquivos sem autorização**.
6. **LDLib:** o arquivo LICENSE é GPL-3.0, mas o Modrinth informa LGPL-3.0. Não copie código dela. O restante do projeto poderia ter de adotar a GPL.
7. **Licença do próprio pack:** o arquivo LICENSE é LGPL-3.0, mas `kubejs/assets/betterend/credits.txt` afirma que o TFG é MIT. Vale o LICENSE até os autores esclarecerem.

## Plataforma e pack

| Componente e versão | Tipo de recurso | Fonte e licença | Uso previsto | Obrigações | Evidência e data |
| --- | --- | --- | --- | --- | --- |
| Horizon, commit `307ab3b` | Motor e crates, inclusive `horizon-mod-api` | LGPL-3.0-or-later. Código anterior à mudança segue disponível em MIT | Dependência de compilação e execução do mod nativo | O mod pode ter licença própria, compatível com a LGPL. Ao distribuir o binário, manter avisos e permitir trocar ou religar a parte LGPL. Mudanças no motor saem em LGPL | [LICENSE](https://github.com/horizon-rust/horizon/blob/307ab3b81efe3cbcee2bae4a2666e3468db53287/LICENSE), `Cargo.toml` e `LICENSES/`, 2026-12-25 |
| horizon-mod-template, commit `19fcbfb` | Modelo de projeto | MIT | Ponto de partida do mod | Manter o aviso de copyright | [LICENSE](https://github.com/horizon-rust/horizon-mod-template/blob/19fcbfbfff552f57011a293d041a35089d8c6635/LICENSE), 2026-12-25 |
| horizon-mods, commit `3ad4d4f` | Política do registro | Aceita licenças que permitam compartilhar, inclusive copyleft | Eventual publicação | Porte exige licença original compatível ou autorização escrita, crédito e `ported_from`. Dados da Mojang são proibidos | [MOD-POLICY.md](https://github.com/horizon-rust/horizon-mods/blob/3ad4d4f99e0225ae7255bd55eaf0437aed748ee8/MOD-POLICY.md), 2026-12-25 |
| Modpack-Modern 0.13.21 | Scripts KubeJS, dados, configurações e missões | LGPL-3.0 | Converter receitas, tags, worldgen e missões | Derivados em LGPL-3.0, com fonte e créditos | [LICENSE](https://github.com/TerraFirmaGreg-Team/Modpack-Modern/blob/0.13.21/LICENSE), 2026-12-25 |
| Modpack-Modern 0.13.21 | Texturas e modelos em `kubejs/assets` | Sem licença separada para o conjunto. Há material de terceiros, como BetterEnd | Usar só arquivos de origem confirmada | Conferir a origem arquivo por arquivo | [credits.txt](https://github.com/TerraFirmaGreg-Team/Modpack-Modern/blob/0.13.21/kubejs/assets/betterend/credits.txt) e árvore da tag, 2026-12-26 |
| BetterEnd, cópia no pack | Texturas, modelos e idiomas | Na cópia (07/2025): MIT, com 3 arquivos CC BY-NC-SA 4.0. Hoje: direitos reservados sobre os recursos | Nenhum | Pedir autorização ou criar arte própria | [2022](https://github.com/quiqueck/BetterEnd/blob/9db2ebb424/LICENSE.ASSETS) e [atual](https://github.com/quiqueck/BetterEnd/blob/master/LICENSE.ASSETS), 2026-12-26 |
| Pasta `tacz/` do pack | 3 pacotes de armas em ZIP | Um arquivo CC BY 4.0 na pasta. A licença de cada ZIP não foi verificada | Nenhum no momento | Verificar cada pacote antes de usar | [LICENSE.txt](https://github.com/TerraFirmaGreg-Team/Modpack-Modern/blob/0.13.21/tacz/LICENSE.txt), 2026-12-26 |

## Mods do núcleo

| Componente e versão | Tipo de recurso | Fonte e licença | Uso previsto | Obrigações | Evidência e data |
| --- | --- | --- | --- | --- | --- |
| TerraFirmaGreg Core 0.9.38 | Código e recursos próprios | LGPL-3.0 | Referência e porte em Rust | Porte em LGPL-3.0, com fonte e créditos | [LICENSE](https://github.com/TerraFirmaGreg-Team/Core-Modern/blob/0.9.38/LICENSE), 2026-12-25 |
| TerraFirmaCraft 3.2.28 (fork no Core) | Código e dados | EUPL-1.2. Os arquivos Java mantêm esse cabeçalho dentro do repositório LGPL | Referência e porte em Rust | Porte em EUPL-1.2 ou licença da lista de compatibilidade, que inclui a LGPL-3.0. Manter avisos e indicar mudanças | [LICENSE.txt](https://github.com/TerraFirmaCraft/TerraFirmaCraft/blob/1.20.x/LICENSE.txt) e cabeçalhos do Core 0.9.38, 2026-12-25 |
| TerraFirmaCraft 3.2.28 (fork no Core) | Texturas, modelos, sons e música | Repositório EUPL-1.2. Sons em CC0, exceto `rock_slide_long_3` (CC BY 4.0). Música de Mike "Menoch" Pelaez, sem licença separada | Texturas e modelos, com crédito. Música só após confirmação | Creditar autores e o som CC BY | [README](https://github.com/TerraFirmaCraft/TerraFirmaCraft/blob/1.20.x/README.md), 2026-12-25 |
| GregTech CEu Modern 7.5.3 | Código e dados | LGPL-3.0 | Referência e porte em Rust | Porte em LGPL-3.0, com fonte e avisos | [LICENSE](https://github.com/GregTechCEu/GregTech-Modern/blob/v7.5.3-1.20.1/LICENSE), 2026-12-25 |
| GregTech CEu Modern 7.5.3 | Texturas | Origem mista: GregTech Refreshed (MIT no Modrinth), ZedTech, GTNH, IMPACT, TecTech, GT++ e Crops++. Sem licença separada no repositório | Usar com crédito, após conferir a origem | Creditar cada fonte. Substituir o que não puder ser confirmado | [README, Credited Works](https://github.com/GregTechCEu/GregTech-Modern/blob/v7.5.3-1.20.1/README.md), 2026-12-25 |
| Create 6.0.8 | Código e dados fora de `assets/` | MIT | Referência e porte em Rust | Manter o aviso de copyright | [LICENSE.md](https://github.com/Creators-of-Create/Create/blob/mc1.20.1/dev/LICENSE.md), 2026-12-25 |
| Create 6.0.8 | `assets/` | **ARR** | Nenhuma redistribuição | Criar arte própria ou ler do JAR obtido pelo jogador | Mesmo arquivo, 2026-12-25 |
| Greate 0.0.81 | Código e recursos | MIT | Referência e porte | Manter o aviso. Conferir texturas derivadas do Create | [LICENSE](https://github.com/GreateBeyondTheHorizon/Greate/blob/HEAD/LICENSE), 2026-12-25 |
| Create: Vintage Improvements, ramo `1.20.1` | Código | MIT em `gradle.properties` e no `mods.toml`. O `LICENSE.txt` do repositório é só o texto do kit do Forge (LGPL-2.1), que não fala do mod | Referência e porte da câmara de vácuo | Dar o crédito a Negodya1 e manter o aviso MIT. Nenhuma arte usada | [gradle.properties](https://github.com/SSWTLZZ69/Create-Vintage-Improvements/blob/1.20.1/gradle.properties), 2026-12-28 |
| KubeJS 2001.6.5-build.24 | Código | LGPL-3.0 | Referência do formato dos scripts | Nenhuma se nada for copiado. Porte de código em LGPL-3.0 | [LICENSE.txt](https://github.com/KubeJS-Mods/KubeJS/blob/2001/LICENSE.txt), 2026-12-25 |
| KubeJS TFC 1.3.6 | Código | MIT | Referência dos tipos de receita | Manter o aviso se copiar | [LICENSE](https://github.com/Notenoughmail/KubeJS-TFC/blob/HEAD/LICENSE), 2026-12-25 |
| KubeJS Create 2001.3.0-build.8 | Código | LGPL-3.0 | Referência dos tipos de receita | Porte de código em LGPL-3.0 | [LICENSE](https://github.com/KubeJS-Mods/KubeJS-Create/blob/HEAD/LICENSE) e Modrinth, 2026-12-25 |
| LDLib 1.0.52.a | Código | **Divergente:** LICENSE GPL-3.0, Modrinth LGPL-3.0 | Nenhuma cópia. Interface própria | Tratar como GPL-3.0 até os autores esclarecerem | [LICENSE](https://github.com/Low-Drag-MC/LDLib-Architectury/blob/1.20.1/LICENSE), 2026-12-25 |
| FTB Quests 2001.4.22, FTB Library 2001.2.13, FTB Teams 2001.3.2 | Código e recursos | **ARR** | Só reimplementação independente do comportamento | Não copiar código, texto nem arte | [README do Quests](https://github.com/FTBTeam/FTB-Quests/blob/HEAD/README.md), [LICENSE da Library](https://github.com/FTBTeam/FTB-Library/blob/main/LICENSE.md) e `mods.toml`, 2026-12-25 |
| AE2 UELM 15.5.10 | Código | Upstream LGPL-3.0, API MIT. Licença do fork não verificada | Referência no upstream | Porte em LGPL-3.0. Localizar o repositório do fork antes de usar o código dele | [README do upstream](https://github.com/AppliedEnergistics/Applied-Energistics-2/blob/forge/1.20.1/README.md), 2026-12-25 |
| AE2 UELM 15.5.10 | Texturas e modelos | CC BY-NC-SA 3.0 | Evitar | Só uso não comercial, com crédito e mesma licença. Restringe o projeto inteiro se misturado | Mesmo README, 2026-12-25 |
| Ad Astra 1.15.21 | Código, `data/`, shaders e configurações | MIT (Terrarium License v1) | Referência e porte | Manter o aviso | [LICENSE](https://github.com/terrarium-earth/Ad-Astra/blob/1.20.x/LICENSE), 2026-12-25 |
| Ad Astra 1.15.21 | Texturas, modelos e sons | **ARR** | Nenhuma redistribuição | Criar arte própria ou ler do JAR obtido pelo jogador | Mesmo arquivo, 2026-12-25 |
| Firmalife 2.1.28 | Código e recursos | MIT | Referência e porte | Manter o aviso. Partes derivadas do TFC podem seguir a EUPL | [LICENSE](https://github.com/eerussianguy/firmalife/blob/1.20.x/LICENSE), 2026-12-25 |
| Beneath 1.0.6 | Código e recursos | MIT. O README avisa que a licença do TFC pode se aplicar | Referência e porte | Igual ao Firmalife | [LICENSE](https://github.com/eerussianguy/beneath/blob/1.20.x/LICENSE), 2026-12-25 |
| ArborFirmaCraft 1.0.24 | Código e recursos | EUPL-1.2 | Referência e porte | Igual ao TerraFirmaCraft | [LICENSE](https://github.com/Therighthon/ArborFirmaCraft/blob/HEAD/LICENSE), 2026-12-25 |
| Create Crafts & Additions 1.3.3 | Código | MIT | Referência e porte | Manter o aviso | [LICENSE](https://github.com/mrh0/createaddition/blob/HEAD/LICENSE), 2026-12-25 |
| Steam 'n' Rails 1.7.3 | Código | LGPL-3.0 | Referência | Porte em LGPL-3.0 | [LICENSE](https://github.com/Layers-of-Railways/Railway/blob/HEAD/LICENSE), 2026-12-25 |
| Patchouli 85 | Código e recursos | CC BY-NC-SA 3.0 | Só o formato dos livros. Leitor próprio | Não copiar código nem arte | [LICENSE](https://github.com/VazkiiMods/Patchouli/blob/HEAD/LICENSE), 2026-12-25 |
| CC: Tweaked 1.122.0 | Código e recursos | Por arquivo: MPL-2.0, CCPL e CC0 | Opcional | Conferir o cabeçalho de cada arquivo | [README](https://github.com/cc-tweaked/CC-Tweaked/blob/HEAD/README.md) e Modrinth, 2026-12-25 |
| TaCZ 1.1.8-hotfix2 | Código | GPL-3.0. O porte no registro do Horizon cita CC BY-NC-ND para a arte | Nenhum no momento | Copiar código levaria o módulo para a GPL-3.0 | [LICENSE](https://github.com/MCModderAnchor/TACZ/blob/HEAD/LICENSE), 2026-12-25 |

Links com `HEAD` ou nome de ramo podem mudar. Antes de copiar qualquer trecho, confira a licença no commit usado.

## Consequências para o projeto

- **Portar código é obra derivada.** Traduzir Java para Rust não elimina a licença original. Registre em cada módulo a origem, o commit e a licença.
- **O veio é o trecho mais próximo do original.** `mods/frg/src/sim/vein.rs` foi escrito do zero, mas repete as constantes, a ordem do sorteio e a conta da forma de `VeinFeature`, `ClusterVeinFeature` e `Metaballs3D` do TerraFirmaCraft (EUPL-1.2), porque delas depende cair no mesmo lugar.
- **Licença do projeto:** LGPL-3.0, só a versão 3, com os arquivos derivados do TerraFirmaCraft em EUPL-1.2. Davi decidiu em 28/12/2026. O "só a versão 3" acompanha o pack e o GregTech, que não oferecem versões posteriores.
- **Contribuições ao Horizon são mais restritas.** O motor não aceita código GPL, AGPL ou ARR. A EUPL não aparece entre os exemplos aceitos no `CONTRIBUTING.md`.
- **Regra do Horizon sobre portes:** `docs/modpacks.md` diz que o código de um mod nunca é lido nem descompilado no processo de porte do próprio Horizon. A política do registro não repete essa exigência. Se o plano for enviar algo ao motor, pergunte antes aos mantenedores.
- **Componentes ARR:** o comportamento pode ser recriado de forma independente, sem copiar código, texto ou arte. Usar o JAR obtido pelo jogador como fonte local de recursos evita a redistribuição.
- **Dados da Mojang** não podem entrar no repositório.

## Publicação

Em 28/12/2026 Davi autorizou a publicação no perfil pessoal, com o nome TerraFirmaGreg-Rust-Edition. Desde 29/12/2026 o repositório se chama Ferrugem: <https://github.com/DaviCarmo2/Ferrugem>.

- **Por que pode ser aberto:** o pack e o GregTech são LGPL-3.0, e o TerraFirmaCraft é EUPL-1.2, cuja lista de licenças compatíveis inclui a LGPL-3.0. Em troca, o projeto leva essas licenças, dá os créditos e diz o que mudou.
- **O que cumpre cada exigência:** `LICENSE`, a pasta `LICENSES/`, `NOTICE.md`, as três primeiras linhas de cada arquivo derivado e o campo `license` do mod, que o jogo mostra na lista de mods.
- **Minecraft:** as [regras de uso](https://www.minecraft.net/en-us/usage-guidelines), lidas em 28/12/2026, permitem distribuir um mod, mas não o jogo modificado. Pedem um aviso visível de que não é oficial, dizer quem responde pelo projeto e não usar o nome Minecraft como título. O aviso está no README, no `NOTICE.md` e na descrição do repositório.
- **Conferido antes do primeiro envio:** as 264 texturas são redesenhadas por `tools/make-textures.mjs`, e nenhuma é igual às 4 863 das fontes. Nenhum modelo de peça tem a geometria dos originais, fora 18 caixas simples, de altura única. Não há senha, JAR, som, arquivo da Mojang nem caminho pessoal, em nenhum commit.
- **Não publicar:** a build pronta e a pasta `.runtime/`, que contém arquivos do jogo.

**Nome:** a equipe do TerraFirmaGreg foi avisada por e-mail em 28/12/2026 e respondeu no mesmo dia: não usar o nome TerraFirmaGreg. O mod passou a se chamar Ferrugem. O nome dela continua só nos créditos, para dizer de onde vêm as regras. O endereço do repositório ainda traz o nome antigo, até Davi autorizar a mudança no GitHub.

**Regra da equipe sobre IA:** o [guia de contribuição](https://wiki.terrafirmagreg.team/modern/en_us/developer/contributing), lido em 28/12/2026, proíbe código e arte feitos por IA nas contribuições ao pack, ao Core e às traduções. Este projeto não é uma contribuição a eles, e a licença não proíbe IA. Mas nada daqui deve ser oferecido aos repositórios deles, e todo contato precisa dizer que o código foi escrito por uma IA.

## Demais projetos do lock

Resumo gerado por `tools/inventory/build-inventory.mjs` a partir do Modrinth e dos metadados dos JARs. A letra entre parênteses é a classe em [MOD_INVENTORY.md](MOD_INVENTORY.md), que traz a licença de cada componente.

<!-- inicio:gerado -->
**50 de 286 projetos são ARR:** ai-improvements (D), balm (D), belroft-motor-company-iv-mts (F), carpeted-stairs (C), client-tweaks (D), copycats (C), corpse (C), crafting-tweaks (C), create-automotives (F), deafission (C), default-options (D), enderman-overhaul (F), every-compat (C), fps-reducer (D), ftb-backups-2 (D), ftb-chunks-forge (C), ftb-essentials (C), ftb-filter-system (C), ftb-library-forge (D), ftb-quests-forge (C), ftb-ranks-forge (D), ftb-teams-forge (C), ftb-xmod-compat (C), goprone (C), icon-xaeros (D), inventory-hud-forge (D), jade-addons (C), lootr (C), minecraft-transport-simulator (F), notenoughrecipebook (D), realm-rpg-fallen-adventurers (F), shatterbyte-lib (D), simple-voice-chat (D), sophisticated-backpacks (F), sophisticated-core (D), soulbinding (C), species (F), supermartijn642s-config-lib (D), tfc-ambiental-refreshed (F), tfc-casting-with-channels (C), tfc-grooming-station (C), tfc-ruined-world (B), tfc-ruins (B), timeoutfixes (D), too-fast (D), transport-simulator-official-vehicle-set (F), wans-ancient-beasts (F), xaeros-minimap (D), xaeros-world-map (D), yeetusexperimentus (D).

**Licença não comercial ou sem derivados (5):** detected-setblock-be-gone (CC-BY-ND-4.0), horses-can-swim (CC-BY-NC-SA-4.0), jade (CC-BY-NC-SA-4.0), man-of-many-planes (CC-BY-NC-SA-4.0), patchouli (CC-BY-NC-SA-3.0).

**Copyleft forte (29):** betterp2p (GPL-3.0), chunky-pregenerator-forge (GPL-3.0), crashexploitfixer (GPL-3.0), create-connected (AGPL-3.0), create-steam-powered (GPL-3.0), create-threaded-trains (GPL-3.0), desert-behemoths-sandworms-fix (GPL-3.0), domum-ornamentum (Divergente: arquivo LICENSE GPL-3.0; JAR LGPLv3), etched (GPL-3.0), grappling-hook-mod-reforged (GPL-3.0 (mods.toml)), immersive-aircraft (GPL-3.0), immersive-optimization (GPL-3.0), inventory-profiles-next (AGPL-3.0), itemphysic-guns (GPL-3.0), joy-of-painting (GPL-3.0), ldlib (Divergente: arquivo LICENSE GPL-3.0; Modrinth LGPL-3.0), libipn (AGPL-3.0), pandas-falling-trees (GPL-3.0), player-real-zero-gravity (GPL-3.0), sound-physics-remastered (GPL-3.0), tacz-applied-ammo-box (GPL-3.0), tacz-js (GPL-3.0), tacz-sbw-playerrevive-gun-mod-compitability (GPL-3.0 (mods.toml)), tacz-tweaks (GPL-3.0), tfc-support-indicator (GPL-3.0), timeless-and-classics-zero (GPL-3.0), tmrv (OSL-3.0), wakes-reforged (GPL-3.0), water-flasks (GPL-3.0).

**Fontes divergentes (4):** fastsuite (Modrinth **ARR**; JAR MIT), fastworkbench (Modrinth **ARR**; JAR MIT), probejs (Modrinth LGPL-2.1; JAR GPL-3.0), splice (Modrinth LGPL-3.0; JAR MIT).

**Licença própria ou múltipla (10):** cc-tweaked (Por arquivo (REUSE): MPL-2.0, CCPL e CC0-1.0), complementary-unbound (Custom), cosmetic-armor-reworked (MMPL-1.0.1 (mods.toml)), crash-assistant (LicenseRef-KostromDan-MML-1.1.3), drippy-loading-screen (DSMSLv3), entityculling (tr7zw-Protective-License), fancymenu (DSMSLv3.1), fzzy-config (TDL-M), guideme (Multiple-OSS-Licenses), not-enough-animations (tr7zw-Protective-License).

**Não verificada (4):** accurate-tfg-create-machines, i-3-tfc-hardcore-resource-pack, modern-create-steam-powered, new-animals-for-terrafirmacraft.
<!-- fim:gerado -->

## Limites desta auditoria

- Fora do núcleo, a licença da maioria dos projetos vem da loja ou do JAR, sem leitura do arquivo LICENSE no repositório.
- Lojas e JARs raramente separam código de arte. Trate toda arte de terceiros como não verificada até conferir.
- Dos projetos sem registro no Modrinth, os metadados foram lidos por HTTP Range, sem baixar o JAR inteiro nem executá-lo. Dois foram pulados porque o autor desativou a distribuição por terceiros (`deafission` e `desert-behemoths-sandworms-fix`).
