# Arquitetura

Vale o que está implementado. A estrutura ampla do prompt mestre continua sendo proposta e só ganha módulos quando houver necessidade demonstrada.

## Visão geral

```text
crates/tfg-sim/         crate sem dependências que aponta para a pasta abaixo
mods/tfg/               mod nativo do Horizon (horizon-mod.toml + Cargo.toml)
  src/sim/              simulação pura: calor, combustível, aparelhos
  src/fire_pit.rs       adaptador da fogueira: eventos, dados salvos, mensagens
  src/lib.rs            registro do conteúdo
  data/, assets/        bloco, saque, modelos e idiomas
tools/                  ambiente isolado, downloads verificados e teste no jogo
docs/reference/         números da versão de referência, com origem
```

## Simulação separada do motor

`src/sim` não importa nada do Horizon. O launcher exige um projeto plano, com o código dentro da pasta do mod, então a crate `tfg-sim` compila **os mesmos arquivos** por `[lib] path`. Não há cópia.

Consequências:

- As regras são testadas em segundos, sem SDK nem jogo.
- Uma troca de SDK só afeta os adaptadores.
- O núcleo poderá rodar fora da thread do servidor, caso uma medição justifique.

## Adaptador

Cada aparelho tem um módulo que faz quatro coisas: traduz cliques e ticks em chamadas da simulação, converte o estado de e para NBT, espelha no estado do bloco o que o cliente precisa ver e devolve itens ao ser removido. Nenhuma regra de jogo mora ali.

O tick responde `Unchanged` quando nada mudou. Uma fogueira fria não regrava dados nem suja o chunk.

## Números

Temperatura em milésimos de grau Celsius, em `i32`. Tempo em ticks. Sem ponto flutuante na simulação, para o resultado ser igual em qualquer máquina e para o valor salvo ser exato.

## Dados salvos

Todo block entity próprio grava `DataVersion`. Campos ausentes ou inválidos voltam ao valor de um aparelho novo, nunca causam pânico. O identificador `tfg:fire_pit` é definitivo: mudá-lo apagaria blocos de mundos existentes.
