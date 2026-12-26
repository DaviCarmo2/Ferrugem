# Próximas ações

Objetivo atual: Fase 3, do graveto à ferramenta de cobre, com progresso salvo.

## Decisões de Davi

- [ ] Licença do projeto. Os `Cargo.toml` dizem LGPL-3.0-or-later como valor provisório. Sugestão da auditoria: LGPL-3.0-or-later, com módulos derivados do TFC em EUPL-1.2. Ver [LICENSES.md](LICENSES.md#consequências-para-o-projeto).
- [ ] Autorizar ou não `rustfmt` e `clippy` no Rust portátil do projeto. O pacote do launcher não os inclui.

## Próxima fatia: conseguir o vaso e o molde jogando

1. [ ] Lascamento 5×5 com menu próprio: primeira tela do mod. Argila vira vaso e molde crus; pedra vira cabeça de ferramenta.
2. [ ] Forno de cova: queimar a argila crua até a cerâmica.
3. [ ] Cobre nativo pequeno no mundo.
4. [ ] Molde de cabeça de ferramenta e montagem da ferramenta de cobre.
5. [ ] Teste de ponta a ponta no jogo, sem comandos que entreguem itens.

## Dívidas da forja e do cobre

- [ ] Forja como estrutura: pilha de carvão com sete camadas e paredes isolantes. Hoje é um bloco comum.
- [ ] Cinco itens e quatro recipientes na forja. Hoje, um vaso.
- [ ] Minérios pobre, normal e rico, outros metais e ligas.
- [ ] Fole só para a frente e com 20 ticks por sopro. Hoje sopra para os quatro lados, sem intervalo.
- [ ] Mostrar temperatura no texto do item.
- [ ] Conferir se o calor sobrevive a baú, funil e item largado no chão por muito tempo.

## Dívidas da fogueira

- [ ] Chuva: compilada e testada na simulação, falta observar no mundo.
- [ ] Avançar o tempo enquanto o chunk está descarregado, como na referência. Vale também para a forja.
- [ ] Cozimento, cinzas e pureza da fumaça.
- [ ] Toras próprias no lugar das do jogo base.
- [ ] Conferir em tela os modelos, a luz e os textos em português.

## Medições pendentes

- [ ] Custo por tick com 1 mil e 10 mil aparelhos acesos. A forja com vaso reescreve o item salvo a cada tick: é a primeira candidata a ajuste.
- [ ] Capacidade térmica do lingote de cobre no TFG: a referência tem dois valores e a leitura do código não resolve qual vence.
