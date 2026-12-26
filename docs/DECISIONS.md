# Decisões

## 25/12/2026 · Preparar o projeto no Claude Code

Davi pediu uma pasta local com instruções permanentes e o prompt mestre para abrir no Claude Code. O código futuro usará Rust e terá o Horizon como plataforma alvo. A compatibilidade depende de verificação.

A auditoria precede a arquitetura definitiva para evitar criar módulos baseados em APIs inexistentes. Nenhuma versão, licença de distribuição ou alteração no motor foi aprovada por esta preparação.

## 25/12/2026 · Fixar o build do Horizon

Referência: nightly `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (jogo 26.4.1, Rust 1.99.1). A API nativa é experimental e quebra entre builds. Trocar de SDK é uma etapa própria, com testes antes e depois, nunca efeito colateral de outra tarefa.

## 25/12/2026 · Ambiente isolado por variáveis

`tools/env.ps1` e `tools/env.sh` apontam launcher, jogo, Cargo e Rust para `.runtime/`, que o Git ignora. A instalação do Horizon, do Minecraft, do Prism e do CurseForge de Davi não recebe nenhuma escrita. O consentimento de código nativo (`--trust-native-code`) foi dado só nesse ambiente isolado e vale para o nosso próprio mod.

## 25/12/2026 · Escrever em Rust nativo, sem usar o importador como caminho

O importador não converte Java nem KubeJS, e dados de 1.20 só têm as pastas renomeadas. Ele serve de inventário. Evidência em [COMPATIBILITY.md](COMPATIBILITY.md#importador).

## 25/12/2026 · Simulação pura separada do adaptador

As regras ficam em `mods/tfg/src/sim`, sem dependência do motor, e a crate `tfg-sim` compila os mesmos arquivos para testar. Alternativa descartada: uma crate compartilhada, porque o launcher exige projeto plano. Detalhes em [ARCHITECTURE.md](ARCHITECTURE.md).

## 25/12/2026 · Inteiros em milésimos de grau

Evita divergência de ponto flutuante entre máquinas e no valor salvo. `i32` cobre até 2,1 milhões de graus.

## 26/12/2026 · Começar pela fogueira

É o menor aparelho da cadeia do cobre que exige tudo o que era incerto: bloco próprio, clique com item, tick, calor, dados salvos e devolução de itens. Limites desta primeira versão: combustível representado por toras do jogo base, modelo vanilla de fogueira (nenhuma textura copiada) e status por mensagem, sem tela.

## 26/12/2026 · Fogueira e forja sobre a mesma queima

As duas diferem em espaços, combustíveis, chama inicial e no que acontece ao apagar. O resto é igual na referência, então há uma estrutura só (`sim::hearth`) com essas diferenças declaradas. O formato salvo da fogueira não mudou.

## 26/12/2026 · Vaso e molde sem tela nesta etapa

A outra mão faz o papel do espaço que a referência mostra na tela: minério na outra mão entra no vaso, molde na outra mão recebe o metal enquanto o botão estiver apertado. Permite provar a cadeia inteira antes de investir em telas, que chegam com o lascamento.

Retirar o vaso da forja é com a mão vazia. Agachar foi testado e descartado: com algo na outra mão, o jogo base ignora o bloco.

## 26/12/2026 · Só cobre nativo pequeno

Os minérios pobre, normal e rico têm capacidade térmica em conflito entre o TerraFirmaCraft e os scripts do TerraFirmaGreg. O pequeno tem valor único, então é o único incluído até o conflito ser resolvido por medição.

## 26/12/2026 · Lingote do jogo base

O resultado é `minecraft:copper_ingot`, para não criar um segundo cobre que depois precisaria ser unificado.
