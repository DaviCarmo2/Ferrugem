# Histórico

## 25/12/2026 · Preparação

- Repositório local iniciado com branch principal `main`.
- Instruções de sessão, prompt mestre, guia de abertura e registros de projeto preparados.
- Desenvolvimento e validação no Horizon reservados à sessão de implementação.

## 26/12/2026 · Fase 0 e primeira prova de conceito

- Auditoria do Horizon, inventário dos 286 projetos, licenças e referência da cadeia do cobre.
- Ambiente isolado em `.runtime/` com scripts reproduzíveis.
- Crate `tfg-sim` e mod nativo `tfg` com a fogueira.
- Teste automatizado no jogo, sem janela: 13 de 13 verificações.
- Falhas corrigidas no caminho: parte registrada duas vezes, isqueiro que não gastava durabilidade e teste que lia as mensagens na ordem errada.

## 26/12/2026 · Do minério ao lingote de cobre

- Calor em itens, vaso pequeno, molde de lingote, forja de carvão vegetal e fole, na simulação e no jogo.
- Queima comum extraída da fogueira, sem mudar o comportamento nem o formato salvo dela.
- Teste automatizado do cobre no jogo: 21 de 21 verificações. A fogueira repetiu 13 de 13 na mesma build.
- Falhas achadas pelo teste no jogo e corrigidas: vaso que não saía da forja com o molde na outra mão, clique que acionava as duas mãos e lingote desenformado sem o jogador pedir.

## 26/12/2026 · Lascamento e forno de cova

- Primeira tela do mod: grade 5×5 que transforma argila em vaso e molde crus.
- Forno de cova com palha, toras, paredes e fogo, queimando pelo relógio do mundo. Palha a partir do capim.
- Dois roteiros novos no jogo: lascamento e palha, 11 de 11; forno, 16 de 16. Cobre e fogueira repetidos na mesma build.
- O teste no jogo ganhou o modo que desenha sem janela, para clicar em telas e gravar imagens.
- Leitura e escrita no mundo saíram de `hearth.rs` para `world.rs`, sem mudar comportamento.

## 26/12/2026 · Cobre no mundo e aparelhos montados jogando

- Cobre nativo pequeno solto na superfície do mundo gerado.
- Acendedor de dois gravetos, fogueira montada com itens no chão, pilha de carvão que vira forja entre pedras, receita do fole.
- Fogueira, forno e pilha caem sem chão firme. A forja apaga sem parede ou tampada.
- Modelos próprios da pilha, da forja e do cobre solto, com texturas do jogo base, conferidos em imagem.
- Falhas achadas pelo teste no jogo e corrigidas: acendedor que não se gastava, textura inexistente na forja acesa e cobre sobre o gelo do mar. Uma quarta veio da revisão: a forja herdava da pedra a exigência de picareta, e por isso não daria o carvão a quem a quebrasse com a mão.
- Dois roteiros novos: montagem e geração do mundo.

## 26/12/2026 · Do graveto à picareta de cobre

- Moldes de cabeça e ferramentas de cobre: picareta, machado, pá e enxada, com durabilidade, velocidade e dano da referência.
- Texturas próprias das peças de argila e das cabeças, geradas dos padrões de lascamento por `tools/make-textures.mjs`.
- As receitas do jogo base que faziam ferramentas direto do lingote de cobre deixaram de valer.
- Teste do começo ao fim no terreno gerado, sem receber itens, com o mundo reaberto no final. Outro roteiro cobre as quatro ferramentas.
- Falha achada pelo teste do começo ao fim e corrigida: o vaso em brasa aceitava minério.
- O teste no jogo copia a build de forma segura quando dois roteiros começam juntos.
