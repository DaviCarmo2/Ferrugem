# Compatibilidade

Auditoria do Horizon como plataforma para o port nativo, feita em 2026-12-25 e concluída na madrugada de 2026-12-26.

> **Isto é evidência de documentação e de código-fonte, não prova de execução.** Nada foi compilado, instalado ou aberto no jogo durante esta auditoria. "Suportado" quer dizer que a API existe e está documentada no SDK fixado, não que o comportamento foi observado. Provas reais ficam em [Provas de execução](#provas-de-execução).

## Versões examinadas

| Fonte | Commit | Data | Uso |
| --- | --- | --- | --- |
| **SDK fixado** (`.cache/sdk/0342a42…`) | `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` | 2026-12-25 | Referência da API. `sdk.json`: jogo 26.4.1, API de conteúdo 0.2, Rust 1.99.1, mixins `4b21053b491513f3991272cca1898e39889de06c` |
| Motor (`.cache/src/horizon`) | `307ab3b81efe3cbcee2bae4a2666e3468db53287` | 2026-12-26 | Documentação, importador e implementação. **Mais novo que o SDK** |
| Registro (`.cache/src/horizon-mods`) | `3ad4d4f99e0225ae7255bd55eaf0437aed748ee8` | 2026-12-26 | Ports existentes |
| Template (`.cache/src/horizon-mod-template`) | `19fcbfbfff552f57011a293d041a35089d8c6635` | 2026-12-22 | Esqueleto de mod. **Fixado em 26.3 / `c666da0c…`**, mais antigo que o SDK |

## Método

- Leitura da documentação em `docs/` e das declarações em `crates/`, com busca por nome de API.
- `diff` entre as fontes do SDK 0342a42 e as mesmas crates no motor 307ab3b. O checkout do motor é raso (um commit), então a comparação foi feita arquivo a arquivo, não por histórico.
- As APIs centrais da tabela foram localizadas também no SDK, quase sempre na mesma linha.
- Estados usados: **suportado**, **parcialmente suportado**, **não suportado**, **a investigar**, **depende de extensão do Horizon**.

Abreviações: `V/` = `crates/horizon-mod-vocab/src/`; `L/` = `docs/modding/src/` (o livro de modding, só no checkout do motor). Os caminhos são relativos à raiz do motor; `V/` existe igual em `.cache/sdk/0342a42…/api/crates/horizon-mod-vocab/src/`.

### O que é mais novo que o SDK

Só existe no motor 307ab3b, portanto **não usar** com o SDK fixado:

- hooks `drawn_text`, `local_player_moved`, `nausea_distortion_pre`, `powder_snow_walkable`, `render_entity_flames_pre` e `whisper_recipient`;
- configurações de mod do tipo texto e lista de texto (`setting_text`, `setting_text_list`), `http_get_with_limit`, `sprite_triangles`/`GuiTexturedVertex`, `player_hold_up`, `set_sign_editor_lines`, `local_advancement_ids`, `PanelEvent::KeyOverFluid`;
- `ITEM_STORAGE` cobrindo `item_container` declarado e bundles por tipo.

Nenhum item é necessário aos dois MVPs. O livro descreve a versão do motor, então uma página pode citar algo ausente no SDK: em caso de erro de compilação, a fonte do SDK decide.

## Tabela de capacidades

| Capacidade | Estado | API/evidência | O que falta testar em execução |
| --- | --- | --- | --- |
| 1. Registro de blocos e itens | **Suportado** | Hooks `blocks` (`V/hooks/blocks.rs:31`) e `items` (`V/hooks/items.rs:14`) com `Block::new(id, template)` e `Item::new(id, template)` (`V/content/content_declarations.rs:421`, `:431`), ou JSON em `data/<id>/horizon/block` e `item` (`L/how-to/content-mods.md:57`, `:181`). Todo bloco ou item copia um **modelo vanilla**. Só na inicialização. Teto de 2^20 estados (`docs/modpacks.md:281`) | Carregar um bloco e um item próprios e vê-los no mundo com nome e textura |
| 2. Interação (usar, quebrar, colocar) | **Suportado** | `BlockPart::use_item_on` (`V/hooks/block_use_item_on.rs:8`), `use_without_item` (`V/hooks/block_use_without_item.rs:6`), `ItemPart::use_on` e `use_item` (`V/hooks/use_item.rs:24`, `:63`), `break_block` cancelável (`V/hooks/break_block.rs:17`), `entity_place` (`V/hooks/entity_place.rs:5`), `set_placed_by` (`L/concepts/parts/block-parts.md:17`). Ligação por `block_part` (`V/parts/blocks.rs:55`) e `item_part` (`V/parts/items.rs:105`) | Clicar com o item no bloco e observar efeito e consumo |
| 3. Entidades | **Parcialmente suportado** | JSON `entity_type/` copia um tipo vanilla e cobre arremessáveis (`L/how-to/content-mods.md:905`). `declare_general_entity` registra tipos gerais (`docs/design/mod-api/general-entity-types.md`, "stage 2"), mas a linha geral **não é um `Mob`** e não ganha surgimento natural. `entity_part` e metas de IA só em mods nativos (`V/parts/entities.rs:249`, `L/concepts/parts/entity-parts-and-mob-goals.md:3`) | Criar um animal próprio com IA, reprodução e salvamento. Relevante para a fauna do TFC, não para os MVPs |
| 4. Entidades de bloco e processamento por tick | **Suportado** | `block_entity_type(...).blocks(...).build()` (`V/parts/block_entities.rs:354`), `block_entity_part` (`:364`), adesão por `block_entity_ticks` (`V/hooks/block_entity_ticks.rs:9`), `block_entity_tick` (`V/hooks/block_entity_tick.rs:24`). Alternativas: `tick_block` (`V/hooks/tick_block.rs:11`) com `schedule_block_tick` (`V/world/types.rs:2012`), `random_tick`, `server_tick`, `schedule_task` (`V/host/mod_state.rs:67`) | Processo com duração fixa: medir ticks reais, conferir chunk descarregado e recarregado |
| 5. Eventos e hooks | **Suportado** | Cerca de 940 arquivos em `V/hooks/`. Tipos: observar, cancelar, substituir, coletar (`L/concepts/hooks-and-the-host.md:11`); prioridade em `:65`. Sem hook adequado: `[[native.mixin]]`, só nativo e preso ao build exato | Ordem entre dois ouvintes nossos e um cancelamento |
| 6. Geração de mundo, biomas, estruturas, dimensões | **Suportado**; veio próprio provado no jogo. Rochas e biomas do TFC **a investigar** | `register_feature_type` (`V/parts/features.rs:28`), `register_structure_type` (`V/parts/structures.rs:31`), `register_dimension` (`V/parts/dimensions.rs:62`), `register_chunk_generator` (`:73`), `register_density_function_type` (`:122`), `declare_biome_region` (`V/parts/biome_regions.rs:47`). Regiões gravadas no mundo na criação: mudá-las não afeta mundos existentes | Gerar chunks com camadas rochosas e veios próprios; medir tempo por chunk; testar mundo existente |
| 7. Inventários, menus e telas | **Suportado** | Tipo de menu em JSON (`L/how-to/content-mods.md:1149`), `menu_part` (`V/parts/menus.rs:175`), `menu_screen` devolvendo `Screen` (`V/hooks/menu_screen.rs:11`, `V/client/screen.rs:58`), `menu_button`, `open_menu` e `open_mod_menu`, `set_data_slot(s)` (até 256 valores `i32`; `L/how-to/world/machine-menu-data.md:22`). Teto de 256 espaços por menu. Os dados do menu são **transitórios**: começam vazios ao carregar | Abrir a tela, mover pilhas, ver a barra de progresso e reabrir após recarregar |
| 8. Renderização, modelos, animações, shaders | **Parcialmente suportado** | Modelos JSON vanilla; `block_entity_submit` (`V/hooks/block_entity_submit.rs:25`), renderizadores próprios (`L/how-to/client/entity-renderers.md`), modelos especiais de item, pipelines com shader próprio (`L/how-to/client/render-pipelines.md:8`). Pacotes de shader: API 0.2 em prévia (`docs/api/shaders.md`). Animações GeckoLib não são importadas | Desenhar metal líquido no molde e uma parte girando |
| 9. Fluidos, tanques e capacidades | **Suportado** | JSON `fluid/` com bloco no mundo e balde, `fluid_part` (`V/parts/fluids.rs:18`), `FLUIDS` (`V/block/fluid_capability.rs:249`), `block_fluids` com `ModFluidTanks` (`V/parts/default_capabilities.rs:41`, `V/item/containers.rs:236`), `fluid_util::interact_with_fluid_handler` (`L/concepts/capabilities/block-fluids.md`). **Tanques salvos recusam fluidos com componentes**, logo a temperatura do metal não pode viajar no próprio fluido. Terreno distante (LOD) omite fluidos de mod | Encher, esvaziar, salvar e reabrir um tanque com fluido nosso |
| 10. Energia | **Suportado** para armazenar e transferir; tensão e cabos **não suportados** pelo motor | `ENERGY` e `EnergyHandler` (`V/item/energy_capability.rs:29`, `:12`), `move_energy` (`:82`), versões de 64 bits, `block_energy` com `ModEnergyBuffer` (`V/parts/default_capabilities.rs:43`, `V/item/containers.rs:276`). É uma quantidade única: não há tensão, amperagem, perda nem rede de cabos. Capacidade fixada no registro | Gerador, cabo e máquina trocando energia com saldo exato |
| 11. Comunicação entre mods | **Suportado** | `[dependencies]` com semver e funções públicas do outro mod (`L/concepts/dependencies.md`), `CapabilityKey` própria (`L/concepts/capabilities/own-capability.md`). Entre nativo e wasm, só por conteúdo e capacidades; funções e estáticos não cruzam | Dois módulos nossos trocando uma capacidade própria |
| 12. Persistência | **Suportado** | `AttachmentType<T>` com codec em nível, chunk, entidade de bloco, entidade e jogador (`crates/horizon-mod-runtime/src/attachments.rs`, `L/concepts/attachments.md`), `BlockEntityPartState` (`V/block/part_state.rs:40`), NBT da entidade de bloco (`event.entity.nbt`). Troca de versão ou falta do mod: pergunta com cópia de segurança no cliente e recusa no servidor dedicado (`L/reference/saved-world-mod-mismatch.md`). Migração do **nosso** formato: o hook `mod_mismatch` avisa, mas a conversão é código nosso | Salvar, fechar o processo, reabrir e comparar; abrir com versão nova do mod |
| 13. Multijogador e sincronização | **Suportado** | Cargas tipadas `play_to_server_typed` e `play_to_client_typed` por `payload_handlers` (`V/payload/registrar.rs:198`, `L/how-to/client/networking.md`), anexos com `sync: true`, `block_entity_update_tag`. O aperto de mão exige os mesmos mods nos dois lados. Estado de `BlockEntityPartState` ainda **não chega ao cliente**. Servidor dedicado exige exportação separada (`L/how-to/native-mods/12-standalone-server-export.md`) | Dois clientes na mesma máquina de teste; exportar o servidor |
| 14. Threads e assincronia | **Parcialmente suportado** | `Hooks` exige `Send + Sync` e `&self` (`L/concepts/hooks-and-the-host.md:166`). Geração de mundo e malha rodam em threads de trabalho, sem acesso de escrita ao mundo. Um mod nativo pode criar threads próprias, mas só mexe no mundo dentro de um hook. Wasm não tem threads (`L/how-to/wasm-mods.md:289`) | Cálculo de rede fora da thread do servidor, com resultado aplicado no tick |
| 15. Mods nativos em Rust | **Suportado**, classificado como **experimental** | `[native] game/horizon/mixins` no manifesto. Compilados na máquina do jogador contra o build exato, sem isolamento, com consentimento `--trust-native-code` (`L/how-to/native-mods/09-trust.md`, `04-what-the-launcher-does.md`). No Windows, o SDK 0342a42 só oferece `x86_64-pc-windows-gnu`, cliente e servidor (`sdk.json`, `assets`) | Compilar e carregar um mod vazio. Confirmar a cadeia `windows-gnu`; uma instalação só `msvc` pode não ligar |
| 16. Mods WebAssembly | **Parcialmente suportado** | Mesmo código com `cargo horizon-mod build --wasm`, isolado (`L/how-to/wasm-mods.md`). Limites: orçamento de CPU por hook, 1 GiB por padrão e até 4096 MiB, sem threads, sem mixins, sem `entity_part`, módulo de até 64 MiB (`L/reference/manifest.md:134`), um erro fatal desliga o grupo | Comparar custo por tick do mesmo processo em nativo e wasm |
| 17. Importação de modpack | **Parcialmente suportado**; para este pack, **não suportado** como caminho principal | Ver [Importador](#importador) | Rodar o relatório sobre o pack real, se valer o custo |
| 18. Conteúdo por dados | **Suportado** no formato 26.4; dados de 1.20.1 **parcialmente suportados** | Tipos de receita próprios: `register_recipe_type` (`V/parts/crafting_recipes.rs:187`), `register_raw_recipe_serializer` (`V/parts/recipe_serializers.rs:67`), leitura com `recipes_of_type` (`V/host/recipes.rs:29`). Tags, saque, modificadores globais e condições em `L/how-to/items/`. Serializador não registrado em namespace de mod instalado recusa **toda** a carga de receitas (`L/crafting-recipe-kinds.md`). Não há conversor 1.20.1 → 26.4 | Receita própria com ingrediente, tempo e temperatura; `/reload` |
| 19. Multiblocos e cinética | **Suportado** para reconhecer padrões e girar; montagem móvel **depende de extensão do Horizon** | `Pattern` com camadas, legenda e papéis (`V/multiblock.rs:266`), somente leitura. Cinética: `KineticGraph` (`V/kinetic.rs:374`), com ligações `link` e `unlink` recém-chegadas ao SDK. **Lacuna declarada:** não há como montar blocos em uma estrutura móvel (`docs/design/mod-api/create-mekanism-capabilities.md`, "Verified gap"; proposta em `moving-structures.md`). O port `create_rs` anuncia contraptions próprias, com limitações | Formar e desfazer um multibloco; medir o custo da verificação |
| 20. Desempenho com 10 mil máquinas | **A investigar** | Cada máquina recebe uma chamada por tick com cópia dos dados. `BlockEntityTickReply::Unchanged` evita a regravação (`V/block/types.rs:26`). Chamadas em lote são **só proposta** (`docs/design/mod-api/block-entity-batching.md`). Laços `[[native.loop]]` presos ao build (`L/concepts/native-route/3-loops.md`). `parallel_tick` e `[regions]` desligados por padrão (`docs/hosting.md:1098`). Medição com `/modprofile`, só nativo | Bancada com 1 mil e 10 mil máquinas: média e p99 por tick |
| 21. Estabilidade da API | **Parcialmente suportado** | `docs/api/stability.md:91`: conteúdo em prévia (`api = "0.2"`, janela mínima de 30 dias); mods nativos **experimentais**, sem janela e com quebra em qualquer build. O próprio SDK 0342a42 se declara `breaking` frente ao anterior, com 75 mudanças de superfície. Guia de migração 26.3 → 26.4.1 em `L/how-to/native-mods/16-migrating-to-26.4.1.md` | `cargo horizon-mod fits --build <commit>` e `update` ao trocar de SDK |

## Importador

Fontes: `docs/modpacks.md`, `crates/horizon-port-pack/src/`.

**O que aceita.** `.mrpack`, zip ou instância do CurseForge, instância Prism/MultiMC e packwiz (`docs/modpacks.md:545`). Lê `neoforge`, `forge`, `fabric` e `quilt` (`import.rs:73`), então não é exclusivo de Fabric. Arquivos disponíveis só no CurseForge precisam vir de uma pasta do usuário.

| Conteúdo | Resultado |
| --- | --- |
| Código Java dos JARs | **Nunca é executado nem convertido.** Entidades de bloco, menus, entidades, comportamento, Mixins e tipos de receita se perdem |
| Blocos, itens, texturas, modelos, idiomas | Copiados de mods classificados como conteúdo; o comportamento passa a ser o de um modelo vanilla escolhido por semelhança |
| Receitas de máquina simples | Podem virar `data/<id>/horizon/machine/` (`machine.rs:1`): itens, tempo e energia. **Sem fluidos nem temperatura** (`horizon-mod-package/src/content.rs:1499`, `:1523`) |
| Scripts KubeJS | **Não traduzidos** (`docs/modpacks.md:605`); só contados como pasta (`import.rs:225`) |
| Dados de 1.21.1 | Atualizados para o formato de 26.3 (`carry.rs`) |
| Dados de **1.20 ou anterior** | Só as pastas são renomeadas. Receitas com resultado em `item` em vez de `id` são ignoradas, NBT não é convertido, o mod nunca passa de "partial" e `check` responde "Doesn't run" (`carry.rs:16`, `:72`; `docs/modpacks.md:966`) |

**Relatório.** `coverage.json` e `coverage.md` trazem uma linha por mod: classe, camada, licença, motivo técnico, explicação simples e estado `ported`, `partial`, `not yet` ou `not needed` (`report.rs:16`). "Ported" significa que blocos e itens vieram e passaram na checagem, **não** que o código do mod funciona. Também saem `inventory.json`, `fetch.json` e `carry-report.json`.

**Referência medida pelo próprio projeto** (All the Mods 10, NeoForge 1.21.1, 496 arquivos): 1 portado, 7 parciais, 367 pendentes, 121 desnecessários na primeira medição (`docs/modpacks.md:945`). Aquele pack está uma versão à frente do nosso.

**Conclusão.** Para um pack Forge 1.20.1 baseado em KubeJS, TFC e GregTech, o importador serve de inventário e relatório de licenças, não de port. O caminho é código Rust nativo com dados convertidos por ferramenta nossa. Para recursos visuais, `use-jar` e `[[jar]]` leem o JAR que o usuário já tem, sem redistribuir arquivos (`L/how-to/content-mods.md:134`).

## Bloqueios

**Nenhum bloqueio de API foi encontrado para os dois MVPs.** Ambos cabem na API nativa, sem mixins. Isso ainda precisa ser confirmado em execução.

### (a) Cadeia do cobre

| Etapa | Bloqueia? | O que usar | O que é nosso |
| --- | --- | --- | --- |
| Lascar pedra | Não | `ItemPart::use_item`, `open_mod_menu`, `menu_button`, `menu_screen` | Grade 5×5, padrões e receita |
| Fogueira e fogão a lenha | Não | Entidade de bloco com tick; `campfire_start` | Combustível e curva de temperatura |
| Cerâmica e forno primitivo | Não | `Pattern` para a estrutura; estado persistido com horário de início | Regras do forno e recuperação após recarregar |
| Derreter com temperatura | Não | `component_types` para calor no item (`V/hooks/component_types.rs`) | Todo o modelo de calor: o motor não tem um |
| Verter no molde | Não | `ItemPart` com componente ou `block_fluids` | Metal, quantidade e temperatura guardados fora do fluido, por causa da restrição da linha 9 |
| Ferramenta de cobre e persistência | Não | `Item::new` sobre modelo vanilla; `AttachmentType` com codec | Qualidade e atributos |

Exemplos mais próximos, em `.cache/src/horizon-mods/mods/`:

- `tconstruct.toml` (MIT, <https://github.com/sofia-gros/horizon-mods>): fundição, derretimento e moldagem. Feito para 26.3 e dependente de `pluto_lib`.
- `farmersdelight.toml` (MIT, <https://github.com/lavoide/horizon-ports/tree/main/farmersdelight>): fogão, panela, tempo de preparo e menu, com versão para 26.4.1.
- `realistic_survival.toml` (GPL-3.0 e CC-BY-SA): clima, temperatura e deterioração de comida. Só como referência; a licença condiciona o reuso.

### (b) Máquina elétrica, gerador e cabo com tela

| Parte | Bloqueia? | O que usar | O que é nosso |
| --- | --- | --- | --- |
| Gerador e máquina | Não | `block_energy`, `block_container`, `block_entity_tick` | Receita, consumo e eficiência |
| Cabo | Não | `ENERGY` com `move_energy` dentro de `host.transaction` | Grafo da rede, tensão, amperagem e perda |
| Tela | Não | Menu em JSON, `menu_screen`, `set_data_slot` | Leiaute; reenviar valores ao carregar |

Exemplos mais próximos:

- `techreborn.toml` (MIT, <https://github.com/AdLf0208/techreborn>): gerador, cabo de cobre e forno elétrico com menu. É quase a demonstração (b), feito para 26.3.
- `gtceu.toml` (LGPL-3.0, <https://github.com/AdLf0208/gregtech_ceu_modern>): caldeira com temperatura, turbina a vapor de 32 EU/t e macerador LV. Sem telas, cabos ou multiblocos.
- `ae2_horizon.toml` (LGPL-3.0 e CC-BY-NC-SA): wasm, declarado como testado no nightly `0342a42`.

Nenhum port de TerraFirmaCraft foi encontrado no registro.

### Riscos que podem virar bloqueio

1. **Quebra entre nightlies.** A API nativa não promete compatibilidade. Fixar 0342a42 e trocar de SDK apenas em etapa própria.
2. **Cadeia de compilação no Windows.** O SDK é só `windows-gnu`; o Rust 1.99.1 correspondente precisa estar disponível.
3. **Memória da máquina.** A auditoria encontrou cerca de 1 GB livre. O pacote `engine` do cliente tem 212 MB compactados; o custo de compilar e jogar não foi medido.
4. **Mundo sem o mod perde os blocos.** Há aviso e cópia de segurança, mas identificadores devem ser estáveis desde o primeiro mundo de teste.
5. **Escala.** Sem chamadas em lote, 10 mil máquinas ativas são uma incógnita. Prever adormecimento e cálculo por tempo decorrido.
6. **Estados de bloco.** Materiais do GregTech multiplicados por tipos de rocha do TFC consomem o teto de 2^20. Preferir componentes e entidades de bloco a um bloco por combinação.
7. **Licenças.** Os ports do registro têm licenças variadas; conferir a do repositório de origem antes de copiar código. Ver [LICENSES.md](LICENSES.md).

## Roteiro mínimo da API

Bloco e item com uso próprio, persistência e processo por tick:

1. Manifesto `horizon-mod.toml`: `api = "0.2"`, `side = "both"`, `capabilities = ["registries"]` e `[native]` com `game = "26.4.1"`, `horizon = "0342a42bd8279d6d5ba4b06ef6f3271b797f5667"`, `mixins = "4b21053b491513f3991272cca1898e39889de06c"`. O template vem com valores de 26.3: atualizar os três.
2. `#[mod_api::horizon_mod] impl Hooks`: em `blocks`, adicionar `Block::new`; em `items`, `Item::new`.
3. Em `Hooks::register`: `r.block_key`, `r.block_part`, `r.item_key`, `r.item_part`, `r.block_entity_type("forno").blocks(&["forno"]).build()` e `r.block_entity_part_with_state(&tipo, Forno)`.
4. `#[mod_api::horizon_part] impl BlockPart`: `use_item_on` para a interação.
5. `impl BlockEntityPart`: `block_entity` cria os dados, `block_entity_ticks` define `event.ticks = true`, `block_entity_tick` avança o processo.
6. `impl BlockEntityPartState` com `AttachmentType` que tenha `codec`; alterar com `edit_state`. Sem codec, o valor dura só a sessão.
7. Não usar `schedule_task` para progresso que precise sobreviver: a fila nunca é salva (`L/how-to/world/delayed-tasks.md:52`).

Modelos: `L/concepts/parts/block-entity-types.md:5` e `:41`, `L/concepts/attachments.md`, `.cache/src/horizon-mod-template/src/lib.rs`.

## Provas de execução

Executadas a partir de 26/12/2026 no Windows 11, i5-8500T, 7,8 GB de memória, com o jogo e o SDK `0342a42`. Até a build `native-0342a42-90c6b89891cd`, de 28/12/2026, o id do mod era `tfg`, e as linhas abaixo o citam assim. Hoje é `frg`.

| Prova | Comando | Resultado observado |
| --- | --- | --- |
| Cadeia de compilação no Windows | `native-build mods/tfg --instance tfg-dev --trust-native-code` | Compila em 17 s. A primeira vez levou 62 s, com 98 MB de download |
| Carregar o mod nativo | `horizon-client --headless` | "content from 2 mod(s)", mundo aberto |
| Linha 1, registrar bloco e item | `tools/ingame/fire-pit.mjs` | `tfg:fire_pit` entregue ao inventário e colocado no mundo |
| Linha 2, clicar com item no bloco | idem | Guarda 3 toras, consome 3 do inventário, acende, isqueiro perde 1 de durabilidade |
| Linha 4, processo por tick | idem | 133 °C em 133 ticks, igual à simulação |
| Linha 12, persistência | idem, fechando e reabrindo o processo | Acesa, 2 toras, 208 °C antes e 286 °C depois de reabrir |
| Devolver itens ao quebrar | idem | 2 toras não queimadas voltam ao inventário |

As 13 verificações passaram na build `native-0342a42-9479ae4ad877` e de novo na `native-0342a42-186efebfce95`.

### Cobre

Build `native-0342a42-186efebfce95`, `tools/ingame/copper.mjs`, 21 de 21 verificações.

| Prova | Resultado observado |
| --- | --- |
| Componentes próprios no item (`component_types`) | Metal e calor do molde idênticos depois de fechar e reabrir o processo: 144 mB, medidos a 660,74 °C |
| Item guardado dentro de block entity | O vaso entra na forja, aquece e volta com o metal ao retirar e ao quebrar o bloco |
| Fusão no tick da referência | Com o mundo congelado: 1079 °C e 9 minérios após 4720 ticks; 1082 °C e 144 mB após 4724. Previsto: 4722 |
| Uso contínuo de item (`use_duration`, `on_use_tick`) | 61 mB vertidos em cerca de 3 s; vaso e molde somam 144 mB antes e depois |
| Fole | A forja passa de 1350 para 1550 °C em 100 ticks |

### Lascamento e forno de cova

Build `native-0342a42-3fe93c303bff`, `tools/ingame/knapping.mjs` (11 de 11) e `tools/ingame/pit-kiln.mjs` (16 de 16). Cobre e fogueira repetiram 21 e 13 na mesma build.

| Prova | Resultado observado |
| --- | --- |
| `ItemPart` em item do jogo base | A argila vanilla abre a tela; com menos de 5, não |
| Menu próprio sem bloco (`open_mod_menu`, `menu_part`) | Tela desenhada pelo mod, conferida em imagem de 1280×720 |
| Clique em pixels até o servidor (`menu_screen_click`, `menu_button_click`) | Quatro cantos removidos mostram o vaso; o vão central mostra dois moldes |
| Entrega única (`menu_clicked`, `menu_closed`) | Clique, shift-clique e fechar a tela entregam uma vez e gastam 5 argilas |
| Bloco colocado por item sem bloco próprio (`use_on`) | A peça crua pousada cria `tfg:pit_kiln` |
| Processo guiado pelo relógio do mundo | Crua no tick 7106, pronta no 7107, aceso no 7999, apagado no 8000, com o mundo fechado e reaberto no meio |
| Leitura e escrita em blocos vizinhos | Acende só com cova fechada; tábua não serve de parede; parede removida apaga o fogo |
| Saque do jogo base alterado (`neoforge:add_table`) | Capim com enxada dá 1 palha; com a mão, nenhuma |

### Cobre no mundo e montagem

Build `native-0342a42-ab5204372b1f`, `tools/ingame/setup.mjs` (18 de 18) e `tools/ingame/worldgen.mjs` (2 de 2). Os outros quatro roteiros passaram na mesma build.

| Prova | Resultado observado |
| --- | --- |
| Geração própria (`worldgen/feature`, `placed_feature`, `neoforge/biome_modifier`) | 0, 0, 13, 0, 1 e 7 pedaços em seis regiões a 512 blocos uma da outra. Os 21 estavam sobre grama |
| Receitas em JSON | Dois gravetos em diagonal dão o acendedor; seis tábuas e três couros, o fole |
| Leitura e remoção de itens largados (`entities_in`, `item_entity`, `discard`) | Três gravetos, uma tora e cinco palhas somem e a fogueira nasce acesa |
| Durabilidade de item próprio | 8, 7, 6 e 5 usos depois de cada gesto |
| Propriedade de bloco em camadas | Pilha de 1 a 8, com saque igual ao número de camadas |
| Estrutura conferida no mundo | A forja recusa tábua como parede e apaga ao ser tampada |
| Apoio de bloco | Fogueira, pilha e forno caem sem chão e soltam o conteúdo |

### Ferramentas de cobre e caminho inteiro

Build `native-0342a42-41a38ea89bd3`, `tools/ingame/tools.mjs` (11 de 11) e `tools/ingame/journey.mjs` (22 de 22). Os outros seis roteiros passaram na mesma build.

| Prova | Resultado observado |
| --- | --- |
| Ferramenta própria a partir da vanilla (`template` e componentes) | 660 usos; colhe minério de diamante; pedra em 8 ticks e tora em 15, como na conta da referência |
| Clique direito herdado do modelo | O machado descasca, a pá faz caminho e a enxada ara, com 1 uso cada |
| Receita do jogo base desligada por tag vazia | Três lingotes de cobre não dão picareta; três de ferro davam, até a fatia do ferro forjado desligar também a deles |
| Textura própria em `assets/tfg/textures/item` | Ícones conferidos em imagem do inventário |
| Jogo em terreno gerado | Do inventário vazio à picareta de cobre, com madeira, pedra, argila, capim e cobre recolhidos do mundo |
| Item que mantém o calor entre aparelhos | O vaso sai do forno em brasa, recusa minério, esfria e só então o aceita |
| Ferramenta salva | 659 usos antes e depois de fechar e reabrir o processo |

### Pedra lascada e carvoaria

Build `native-0342a42-2b19f8285fa7`, `tools/ingame/stone.mjs` (20 de 20), `tools/ingame/log-pile.mjs` (18 de 18), `tools/ingame/worldgen.mjs` (6 de 6) e `tools/ingame/journey.mjs` (25 de 25). Os outros seis roteiros passaram na mesma build.

| Prova | Resultado observado |
| --- | --- |
| Estado sorteado na geração (`minecraft:weighted`) | Blocos com uma, duas e três pedras; 339, 248, 140, 72, 197 e 395 deles em seis regiões, e gravetos em cinco das seis |
| Gerar depois da vegetação e antes da neve (`vegetal_decoration`) | Na região do teste do começo ao fim, 31 das 43 peças soltas lidas tinham neve encostada |
| Uma tela para dois materiais | Dois menus com as mesmas partes; a pedra é gasta no primeiro golpe, a argila só na entrega |
| Colheita mudada por tag (`block_part_tag`, `can_harvest_block`) | Tora some sem machado, em 200 ticks; com machado de pedra, sai em 19, fora os 5 de espera entre blocos |
| Ferramenta sem par no jogo base | O martelo colhe pedra e ferro e não colhe diamante; a faca tira palha do capim |
| Item do jogo base com gesto novo (`item_part` em `minecraft:oak_log`) | Agachado, a tora empilha; de pé, continua virando bloco |
| Checagem de corpo no lugar (`is_unobstructed`) | A pilha não nasce dentro do jogador |
| Processo de 18 000 ticks com o mundo fechado no meio | 50% ao reabrir, acesa faltando 1000 ticks, carvão na hora |
| Vários blocos trocados no mesmo tick | 32 toras em coluna viram 8 e 4 camadas, de baixo para cima |
| Receitas do jogo base desligadas por tags vazias | Picareta de madeira, picareta de pedra e fornalha não saem da bancada |

### Bigorna e peças quentes

Build `native-0342a42-84535570bab1`, `tools/ingame/anvil.mjs` (26 de 26) e `tools/ingame/hot-metal.mjs` (8 de 8). Os outros dez roteiros passaram na mesma build.

| Prova | Resultado observado |
| --- | --- |
| Contêiner do motor em bloco próprio (`block_container`) | Quatro espaços com regra por item, um lingote por espaço, conteúdo devolvido ao quebrar |
| Tela com botões, dicas e ícones próprios (`screen_draw`, `screen_click`, sprites em `gui/sprites`) | Conferida em imagem; cada clique chega ao servidor |
| Números sincronizados pelo menu (`data`) | Trabalho, alvo, golpes e aviso mudam na tela a cada golpe |
| Sorteio do jogo base pela semente (`level.seed`) | Alvos 79 e 105 na semente 7, iguais aos calculados fora do mod |
| Componente em item do jogo base | O lingote guarda calor e trabalho, e volta a empilhar ao esfriar |
| Estado salvo com a peça na bigorna | Trabalho, plano, calor e desgaste do martelo iguais após reabrir o processo |
| Sobra de receita com desgaste (`crafting_remainder`) | O martelo volta da grade com 1 uso a menos |
| Receita que copia componentes (`crafting_transmute`) | Bônus e calor passam da cabeça para a picareta |
| Velocidade de quebra mudada (`player_break_speed`) | Pedra em 5 ticks com bônus perfeito, contra 8 sem ele. Uma vez 6, com a máquina ocupada |
| Desgaste cancelado (`damage_item`) | Com bônus perfeito, 6 usos gastos em 16 blocos; 8 e 5 nas rodadas anteriores |
| Linhas próprias na dica do item (`tooltip`) | Temperatura e bônus, conferidos em imagem |
| Peças que derretem na forja | Três lingotes e uma chapa somam 576 mB no vaso; o lingote derrete antes da chapa |

### Bronze de bismuto

Build `native-0342a42-f412e9a51149`, `tools/ingame/alloy.mjs` (11 de 11), `tools/ingame/bronze.mjs` (15 de 15) e `tools/ingame/worldgen.mjs` (8 de 8).

| Prova | Resultado observado |
| --- | --- |
| Lista aninhada em componente de item (`tfg:vessel`) | Três metais no mesmo vaso, com o nome certo em cada fusão: ticks 1777, 2493 e 4676, iguais aos calculados fora do mod |
| Bioma restrito por tag própria (`neoforge:add_features`) | Bismutinita em 2 de 6 regiões visitadas; esfalerita, sem limite de bioma, em 3 |
| Tecla de agachar lida no uso do item (`is_shift_key_down`) | O vaso frio devolve a última pilha de minério |
| Número a mais no menu | Cortado sem aviso até `data_slots` ser corrigido no JSON do menu |

### Ferro forjado

Build `native-0342a42-3b88cb06026d`, `tools/ingame/bloomery.mjs` (31 de 31), `tools/ingame/iron.mjs` (18 de 18) e `tools/ingame/worldgen.mjs` (11 de 11).

| Prova | Resultado observado |
| --- | --- |
| Estrutura de vários blocos conferida pelo tick de um só | Três andares, 40 itens e quatro lupas; uma parede tirada apaga e solta a carga |
| Bloco que se desfaz pelo aviso de vizinho (`update_shape`) | O portão cai e volta como item sem a parede do lado |
| Quebra que não tira o bloco (`on_destroyed_by_player`) | Cada quebra solta uma lupa, gasta 1 uso e deixa o resto no lugar |
| Dano a quem está em cima (`entities_in`, `hurt`) | De 20 para 18,5 de vida em 1 segundo sobre a coluna acesa |
| Item largado com impulso (`spawn_item_with_motion`) | A lupa sai pelo portão, em vez de voltar ao miolo |
| Queima pela hora do mundo | Quatro lupas depois de 15 000 ticks, com o mundo reaberto no meio; uma queima vencida termina na conferida seguinte, com a lupa já esfriando |
| Lista de escolhas refeita nos dois lados | As quatro cabeças de ferro na grade da bigorna, conferidas em imagem |

### Aço

Build `native-0342a42-71eef1bf5c6e`, `tools/ingame/blast-furnace.mjs` (27 de 27) e `tools/ingame/steel.mjs` (18 de 18).

| Prova | Resultado observado |
| --- | --- |
| Um aparelho entrega líquido a outro, bloco a bloco | O alto-forno derrete seis ferros e pinga 1 mB por tick no cadinho: um lingote no molde e 720 mB no cadinho |
| Calor que passa de um bloco a outro | O cadinho chega a 2015 °C sem forja embaixo e esfria quando o gusa acaba |
| Item que se gasta dentro de um bloco | A ventaneira perde um uso por segundo de ar soprado |
| Espaço da tela que só aceita uma etiqueta de itens | A ventaneira entra; o coque, não |
| Ferramenta de nível próprio | A picareta de aço colhe obsidiana em 93 ticks, como a conta da referência |
| Nome de som que não é bloco, em `sounds` | O jogo fecha ao abrir. O compilador do mod aceita sem aviso |

### Barril e forno de coque

Build `native-0342a42-71eef1bf5c6e`, `tools/ingame/barrel.mjs` (18 de 18) e `tools/ingame/coke-oven.mjs` (18 de 18).

| Prova | Resultado observado |
| --- | --- |
| Um tanque que o balde enche e esvazia | O barril aberto aceita os dois; fechado, o balde não tira nada |
| Fluido próprio declarado só com arquivos | Água de cal e creosoto nascem com balde e bloco, sem código |
| Bloco que guarda itens, líquido e relógio dentro do próprio item | 80 argamassas e 500 mB voltam iguais ao pôr o barril de novo e ao reabrir o mundo |
| Pilha com componentes salva em um bloco | Uma serra gasta entra e sai com o mesmo desgaste |
| Contêiner com mais espaços do que a tela mostra | O jogo solta também os escondidos: as 80 argamassas caem |
| Tempo contado pelo relógio do mundo | Argamassa pronta 8003 ticks depois de fechar, para 8000 da referência |
| Estrutura de 27 blocos conferida pelo controlador | Fecha com o último tijolo, abre sem ele, e perde o que assava |
| Processo com duração exata | O coque aparece no tick 900, e não no 899 |

### Veios e aço negro

Build `native-0342a42-63e0a10af2ff`, `tools/ingame/veins.mjs` (19 de 19) e `tools/ingame/black-steel.mjs` (26 de 26).

| Prova | Resultado observado |
| --- | --- |
| Tipo de geração próprio (`register_feature_type`), chamado de várias linhas de execução | Os veios estão onde a conta os prevê. Garnierita: 151 e 49 blocos, para 161 e 48 esperados. Ouro: 157, 245, 425 e 133, para 190, 289, 467 e 169; o que falta era terra ou água |
| Veio partido entre pedaços de mapa, cada um desenhando a sua parte | Os blocos conferidos caem dentro da forma calculada fora do jogo |
| Etiqueta de biomas própria que junta outras etiquetas | Estanho e prata na montanha; nenhum em seis lugares planos onde a conta os poria |
| Nível de colheita pelas etiquetas do jogo base | A picareta de cobre tira garnierita, a de pedra não |
| Solda de dois metais diferentes | Aço fraco e ferro-gusa, em qualquer ordem |

### Aço vermelho e carcaça

Build `native-0342a42-29f70556ac82`, `tools/ingame/red-steel.mjs` (23 de 23) e `tools/ingame/machine-hull.mjs` (20 de 20).

| Prova | Resultado observado |
| --- | --- |
| Receita do jogo base trocada por arquivo | **Recusada pelo `native-build`**: um mod só põe arquivos no próprio espaço de nomes |
| Resultado da bancada apagado pelo mod (`PrepareItemCraftResultEvent`) | Quatro tijolos sem argamassa não dão nada; com ela, saem quatro blocos |
| Vários blocos com a mesma parte e dados diferentes | Três fios, cada um com a sua perda, ligados na mesma linha |
| Bloco que liga aos vizinhos com outra espessura | O cabo, de 4 pixels, encontra o fio, de 3 |

### Borracha e primeira carcaça feita no jogo

Build `native-0342a42-90c6b89891cd`: `latex.mjs` (22 de 22), `press.mjs` (30 de 30), `rubber-bench.mjs` (4 de 4) e `first-hull.mjs` (12 de 12), em `tools/ingame`. `steam-machines.mjs` (14 de 14) foi na `native-0342a42-fb468eed8c78`.

| Prova | Resultado observado |
| --- | --- |
| Peças que giram juntas sem gravar nada no mundo | A manivela marca na memória quem girou neste tick; prensa e braço leem a marca |
| Block entity que segue os vizinhos no próprio tick | A leitura dos próprios dados volta vazia. A posição dele tem que ser tratada à parte |
| Modelo que anima por textura (`.png.mcmeta`) | Roda, eixo e manivela trocam para um quadro animado enquanto giram |
| Item com desgaste como montagem em andamento | O jogo salva e mostra em barra o que falta aplicar |
| Clique que depende da face | Nas pontas do eixo, o clique passa para o item; nas outras, o braço troca o que segura |
| Montagem que passa de um aparelho a outro | O desgaste da peça diz ao braço e à prensa de quem é o próximo passo |
| Aparelho sobre aparelho | A panela fica sobre a fogueira e a bacia sobre a forja, e o de baixo continua a trabalhar |
| Tronco natural | Uma tora posta à mão não dá látex: conta a árvore que sobe até folhas não persistentes |

### Circuito, turbina, guia e oficina

Build `native-0342a42-5a01ae19c8d6`: `workshop.mjs` (12 de 12), `paper.mjs` (19 de 19), `circuit.mjs` (18 de 18), `glass.mjs` (10 de 10), `turbine.mjs` (15 de 15), `guide.mjs` (4 de 4), `factory.mjs` (11 de 11), `rubber-line.mjs` (13 de 13), `crushing.mjs` (9 de 9), `book.mjs` (9 de 9) e `portuguese.mjs` (2 de 2), em `tools/ingame`.

| Prova | Resultado observado |
| --- | --- |
| Líquido que passa de bloco a bloco por uma bomba do mod (`HostTransaction`) | 16 mB por tick na manivela, sem perder nem criar líquido |
| Líquido que passa sozinho entre máquinas encostadas | O extrator, o reator e o solidificador só recebem o que o filtro do tanque aceita |
| Tirar minério do jogo base da geração (`neoforge:remove_features`) | Some de todo bioma listado. A caverna de gelo tem `feature` própria e precisa ser listada à parte |
| Entregar itens a um vizinho qualquer (capacidade `ITEMS`, com `insert_any` em uma transação) | Baú do jogo base, máquina do mod e funil recebem pela mesma chamada |
| Recusar item que chega de fora (`BlockEntityPart::can_place_item`) | Vale para o funil e para outra máquina, e não para a mão na tela |
| Propriedade de bloco do tipo `enum`, com sete valores | O modelo em partes mostra o bocal no lado certo, e o valor volta ao reabrir o mundo |
| Ponto do clique na face (`click.hit.point`) | A chave de boca distingue meio, borda e canto |
| Item largado no mundo que muda (`on_entity_item_update`) | O triturado que toca a água vira lavado, com a pilha inteira |
| Líquido próprio com balde | O balde recusa menos de 1000 mB; cheio, esvazia o bocal e o enche de novo |
| Bloco que seca pelo relógio do mundo e pela chuva | A esteira ao ar livre recomeça com a chuva; a coberta, não |
| Clique que depende do ponto mirado na face | A folha sobre a tora tem 16 pontos, e cada clique raspa o seu |
| Item que não é metal na bigorna | O espaço do menu precisa aceitá-lo pelo nome; a primeira versão recusava |
| Receita fácil do jogo base (vidraça, papel) | Só dá para recusar o resultado na bancada, como a do bloco de tijolos |
| Conquistas próprias do mod (`data/frg/advancement`) | A árvore abre com o mundo, cada passo se cumpre ao ter o item, e a tela mostra ícone, título e texto |
| Tela só do mod, sem menu do servidor (`mod_screen_open_over_menu`) | Abre por cima de um baú ou de uma máquina. Por cima do inventário do jogador a API recusa: é preciso fechá-lo antes |
| Receitas de bancada lidas no lado do jogador (`recipes_of_type`) | Vêm com as etiquetas já abertas em itens. São as do jogo base e as dos mods. As de um pacote de dados do mundo não aparecem, segundo a API |
| Botão a mais em uma tela do jogo (`screen_widgets`) | Aparece em cima do inventário, e o clique chega ao mod |
| Tela desenhada por tabela, com um ou nove espaços | Dois menus em arquivo; o mesmo código serve às três máquinas |
| Mundo salvo com um id de mod que não existe mais | O jogo para na tela inicial e pergunta antes de abrir. Seguir apaga os blocos daquele mod |

### Alto-forno elétrico e veios fundos

Build `native-0342a42-6c7d6889164b`: `blast.mjs` (18 de 18) e `veins.mjs` (49 de 49), em `tools/ingame`.

| Prova | Resultado observado |
| --- | --- |
| Estrutura de vários blocos conferida por um deles | O controlador olha 35 lugares a cada 20 ticks e a tela diz qual está errado |
| Um aparelho que lê e grava os dados de outros no próprio tick | A energia sai das duas portas, e o item entra por uma e sai por outra |
| Bloco do mod com a tela de baú do jogo (`ModContainer` com `minecraft:generic_9x6`) | 54 espaços sem tela própria. Quebrado, o conteúdo cai sozinho |
| Geração com altura do mundo e sinal em caverna | A forma calculada fora do jogo bate com os blocos achados nele |

**O que estas provas não cobrem:** som e luz; aparência do fole; dano de ataque das ferramentas; servidor dedicado, que exige aceitar o EULA; multijogador; fole junto da fogueira; chuva no mundo; desempenho; chunk descarregado por muito tempo.
