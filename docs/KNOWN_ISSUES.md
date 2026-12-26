# Pendências técnicas

## Ambiente

| Sintoma | Causa | Contorno |
| --- | --- | --- |
| `git` recusa a pasta com "dubious ownership" | A pasta pertence a outro usuário do Windows (`CodexSandboxOffline`) | Por comando: `git -c safe.directory=C:/caminho/do/projeto status`. Nenhuma configuração global foi alterada |
| `rustc-LLVM ERROR: out of memory` ao testar o mod | Cerca de 1 GB de memória livre e SDK grande | `CARGO_BUILD_JOBS=1`, `CARGO_INCREMENTAL=0` e sem símbolos de depuração. Ver README |
| O launcher devolve o terminal antes de terminar | É um executável de janela | Usar `Invoke-Horizon` (PowerShell) ou `horizon` (Bash) dos scripts de ambiente |
| `cargo fmt` e `cargo clippy` não existem | O Rust do launcher não traz esses componentes | Pendente de autorização |
| Recursos "prepared, no sounds" | Sons, idiomas e panorama não foram baixados | Não afeta o teste sem janela. O idioma português não foi verificado |

## Horizon

- **Uma parte por tipo e identificador.** Todo `BlockEntityPart` já é um `BlockPart`. Registrar também com `block_part` faz o jogo recusar o mod: `Fire is attached to tfg:fire_pit twice`. Só apareceu ao abrir o jogo: nem a compilação nem os testes unitários acusaram.
- **Build dentro da pasta do launcher só abre pelo botão Play.** O jogo sai com código 78 e "isn't registered in run-leases". É a trava que impede apagar arquivos em uso. O teste roda uma cópia em `.runtime/ingame/builds`, caminho que o motor prevê para desenvolvimento. O registro não foi alterado.
- **API nativa experimental.** Cada nightly pode quebrar o mod.

## Questões abertas

- Qual capacidade térmica do lingote de cobre vale no TFG?
- Quanto custa um tick com milhares de aparelhos, sem chamadas em lote?
- Estruturas móveis do Create dependem de extensão do Horizon.
