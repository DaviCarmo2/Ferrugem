# Próximas ações

Objetivo atual: Fase 3, do graveto à ferramenta de cobre, com progresso salvo.

## Decisões de Davi

- [ ] Licença do projeto. Os `Cargo.toml` dizem LGPL-3.0-or-later como valor provisório. Sugestão da auditoria: LGPL-3.0-or-later, com módulos derivados do TFC em EUPL-1.2. Ver [LICENSES.md](LICENSES.md#consequências-para-o-projeto).
- [ ] Autorizar ou não `rustfmt` e `clippy` no Rust portátil do projeto. O pacote do launcher não os inclui.

## Próxima fatia: fundir cobre

1. [ ] Calor em item na simulação: aquecer, resfriar com o modificador 0,5 do TFG e derreter a 1080 °C. Usar os vetores de teste de [`copper_chain.json`](reference/copper_chain.json).
2. [ ] Guardar temperatura no item por componente próprio (`component_types`) e conferir se sobrevive a salvar e dividir a pilha.
3. [ ] Forja de carvão vegetal com fole, reusando `sim/heat.rs`. A fogueira sozinha não atinge a temperatura do cobre.
4. [ ] Vaso e molde com quantidade de metal **fora** do fluido: tanques salvos recusam fluidos com componentes.
5. [ ] Lascamento 5×5 com menu próprio.
6. [ ] Forno de cova e cerâmica.
7. [ ] Ferramenta de cobre e teste de ponta a ponta no jogo.

## Dívidas da fogueira

- [ ] Fole: a simulação aceita ar, mas nenhum bloco o fornece.
- [ ] Chuva: compilada e testada na simulação, falta observar no mundo.
- [ ] Avançar o tempo enquanto o chunk está descarregado, como na referência.
- [ ] Cozimento, cinzas e pureza da fumaça.
- [ ] Toras próprias no lugar das do jogo base.
- [ ] Conferir em tela o modelo, a luz e o texto em português.

## Medições pendentes

- [ ] Custo por tick com 1 mil e 10 mil fogueiras acesas.
- [ ] Capacidade térmica do lingote de cobre no TFG: a referência tem dois valores e a leitura do código não resolve qual vence.
