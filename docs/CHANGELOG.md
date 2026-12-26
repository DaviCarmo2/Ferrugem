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
