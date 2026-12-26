# TerraFirmaGreg Rust

Adaptação nativa do TerraFirmaGreg Modern para o Horizon, em Rust. Estágio inicial: há um mod nativo em que o jogador acha cobre solto no mundo, faz vaso e molde de argila, queima os dois no forno de cova, monta a fogueira e a forja e chega ao lingote. Cada parte foi confirmada no jogo por teste automatizado; o caminho inteiro, de uma vez, ainda não. Falta a ferramenta de cobre.

## Compilar e testar

Tudo fica em `.runtime/` e `.cache/`, fora do Git. Na raiz do projeto, no Git Bash:

```bash
source tools/env.sh
cargo test -p tfg-sim                                             # regras, sem o jogo
(cd mods/tfg && CARGO_TARGET_DIR=../../target/mod cargo test --lib)   # mod contra o SDK
horizon native-build mods/tfg --instance tfg-dev --trust-native-code  # gera a build
B=.runtime/launcher/versions/native-0342a42-XXXX
node tools/ingame/worldgen.mjs $B   # joga: achar cobre no mundo gerado
node tools/ingame/setup.mjs $B      # joga: montar fogueira, forja e fole
node tools/ingame/knapping.mjs $B   # joga: lascar argila na tela, colher palha
node tools/ingame/pit-kiln.mjs $B   # joga: queimar a cerâmica
node tools/ingame/copper.mjs $B     # joga: do minério ao lingote
node tools/ingame/fire-pit.mjs $B   # joga: fogueira
```

O `native-build` informa o nome da build no fim. A primeira abertura de cada build leva até 90 segundos; as seguintes, bem menos. Os roteiros de montagem e de lascamento desenham a tela sem abrir janela e precisam de placa de vídeo. Com pouca memória, acrescente `CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0` ao segundo teste.

Scripts de preparação, já executados nesta máquina:

- `tools/env.ps1` e `tools/env.sh`: apontam launcher, jogo e Rust para `.runtime/`.
- `tools/sync-sdk.ps1`: baixa e confere o SDK fixado.
- `tools/fetch-minecraft.mjs`: baixa da Mojang os arquivos da versão que você já tem instalada e confere cada SHA-1. Não os redistribua.
- `tools/inventory/build-inventory.mjs`: refaz o inventário e parte das licenças.

**Rode `native-build` só com código em que você confia.** Mods nativos executam com os seus direitos, sem isolamento.

## Começar no Claude Code

Abra **esta pasta**, a que contém `CLAUDE.md`. No aplicativo Claude, entre em **Code**, inicie uma sessão local e escolha **Open a folder**. Se aparecer a opção de worktree, use a própria pasta: `.runtime/` e `.cache/` não acompanham o worktree.

Pelo PowerShell, aberto nesta pasta, basta executar `claude`. Se houver uma solicitação de confiança, confira se o caminho corresponde a esta pasta. Para conferir as instruções carregadas, use `/memory`.

Envie esta mensagem na primeira sessão.

> Leia CLAUDE.md e PROMPT_MESTRE.md por inteiro. Confira o estado do projeto e comece a Fase 0 agora. Registre as evidências e avance até testar o primeiro item ou bloco nativo em uma instância isolada, se for viável. Siga os limites do projeto e me responda em português.

Para retomar em outra sessão, envie a mensagem a seguir.

> Leia CLAUDE.md, o estado atual e as próximas ações. Confira o Git e continue do último ponto verificado. Atualize os registros antes de encerrar.

## Onde acompanhar

- [Prompt mestre](PROMPT_MESTRE.md) — visão, requisitos e critérios de aceitação.
- [Estado atual](docs/PROJECT_STATE.md) e [próximas ações](docs/NEXT_STEPS.md).
- [Roteiro](docs/ROADMAP.md) e [decisões](docs/DECISIONS.md).
- [Compatibilidade](docs/COMPATIBILITY.md), [inventário](docs/MOD_INVENTORY.md) e [licenças](docs/LICENSES.md).
- [Arquitetura](docs/ARCHITECTURE.md), [desempenho](docs/BENCHMARKS.md), [pendências](docs/KNOWN_ISSUES.md) e [histórico](docs/CHANGELOG.md).

Consulte a documentação oficial do [Claude Code para desktop](https://code.claude.com/docs/en/desktop) e das [instruções de projeto](https://code.claude.com/docs/en/memory).
