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

## 26/12/2026 · Lascar a argila do jogo base

`minecraft:clay_ball` abre a tela, como na referência, em que ela pertence à tag de lascamento. Com menos de cinco na mão, nada acontece. A argila só é gasta quando a peça é entregue, então desistir não custa nada.

## 26/12/2026 · Cada lado guarda o próprio desenho

Um menu sem bloco não tem dados sincronizados no Horizon. Cliente e servidor aplicam os mesmos cliques, como na referência, e só o servidor decide o resultado e entrega a peça. Um cliente adulterado só estraga o próprio desenho.

## 26/12/2026 · A peça nasce ao fechar a tela

Pegar o resultado fecha o menu, e o fechamento é o único lugar que gasta argila e entrega a peça. Assim não há dois caminhos que possam entregar duas vezes.

## 26/12/2026 · Forno de cova como um bloco só

As peças pousadas, a palha e as toras são estágios do mesmo bloco. A referência usa dois blocos, porque peças pousadas também servem de decoração. Isso não é necessário para a queima.

## 26/12/2026 · Palha por saque, com enxada

O capim cortado com enxada entrega uma palha a mais. Na referência, vale qualquer ferramenta afiada, e a enxada faz parte desse grupo.

## 26/12/2026 · Fogueira e forja nascem no mundo, não no inventário

Como na referência, as duas deixam de ter item. A fogueira sai do acendedor sobre gravetos e uma tora; a forja, de uma pilha de carvão acesa entre pedras. O isqueiro reacende, mas não monta fogueira do zero.

## 26/12/2026 · Uma ignição só

Isqueiro e acendedor chamam a mesma função, que pergunta ao aparelho se ele pode queimar. O acendedor gasta durabilidade sempre; o isqueiro, só quando acende.

## 26/12/2026 · A forja confere as paredes a cada tick

A referência faz isso quando um vizinho muda. O céu, porém, pode ser tapado de longe sem avisar a forja. A conferência só ocorre com ela acesa. O custo entra nas medições pendentes.

## 26/12/2026 · Cobre solto em todo o mundo da superfície

Raridade e espalhamento vêm da referência: um grupo a cada 70 chunks, em um raio de 14 blocos. Nela, só aparece sobre rochas extrusivas, que o jogo base não tem. O limite de 24 tentativas por grupo é estimativa nossa. O gelo fica de fora, porque o cobre surgiria no meio de um mar congelado.

## 26/12/2026 · Trocas provisórias por materiais do jogo base

O fole usa tábuas no lugar da madeira serrada, e a forja aceita pedra, pedregulho e tijolos de pedra no lugar das rochas do TerraFirmaCraft. Os pedaços de cobre usam a textura do bloco de cobre bruto. Nenhuma textura foi copiada do pack.
