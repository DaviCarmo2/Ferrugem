# Estado do projeto

**26/12/2026 · Fase 3 em andamento. O jogador já faz o vaso e o molde com argila, e o cobre já vai do minério ao lingote.**

O mod nativo `tfg` tem lascamento de argila, forno de cova, fogueira, forja de carvão vegetal, fole, vaso e molde. Testes automatizados jogaram cada parte no motor real. **Ainda não é jogável do zero**: o cobre nativo não surge no mundo, e a forja, o fole e a fogueira não têm receita. Cada roteiro de teste recebe seus itens por comando; a cadeia inteira ainda não foi jogada de uma vez, nem o vaso saído do forno foi levado à forja no teste.

## Versões de referência

| Item | Versão |
| --- | --- |
| Horizon (jogo e SDK) | nightly `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, jogo 26.4.1 |
| Rust | 1.99.1, `x86_64-pc-windows-gnu`, portátil |
| TerraFirmaGreg Modern | 0.13.21, `151dec3267870115da2d5fd0356741b88f9e2dac` |
| TerraFirmaCraft do pack | fork 3.2.28, embutido no Core 0.9.38 (`a6ae9488`) |

## O que existe, por grau de prova

| Trabalho | Planejado | Compilado | Testado fora do jogo | Confirmado no jogo |
| --- | --- | --- | --- | --- |
| Lascamento de argila: tela 5×5, vaso e molde crus, custo de 5 argilas | sim | sim | sim | **sim, com imagem da tela** |
| Forno de cova: montar, acender, queimar em 8000 ticks, desmoronar | sim | sim | sim | **sim, 16 verificações** |
| Palha: capim cortado com enxada | sim | sim | não | **sim** |
| Fogueira: guardar toras, acender, aquecer, salvar, devolver toras | sim | sim | sim | **sim, 13 verificações** |
| Forja: 5 carvões, chama inicial, aquecer o vaso, devolver tudo ao quebrar | sim | sim | sim | **sim** |
| Fundir cobre no tick da referência (4722) | sim | sim | sim | **sim, com margem de 2 ticks** |
| Verter 1 mB por tick, desenformar, calor e metal salvos no item | sim | sim | sim | **sim** |
| Fole ao lado da forja | sim | sim | sim | **sim**. Ao lado da fogueira, não testado |
| Chuva no mundo | sim | sim | sim, na simulação | não |
| Aparência dos aparelhos, luz e textos em português | sim | sim | não | não. Só a tela de lascamento foi vista, em inglês |
| Lascamento de pedra, ferramenta de cobre e receitas | sim | não | não | não |
| Energia e indústria | sim | não | não | não |

Testes na última rodada: 40 na simulação, 49 no mod (os mesmos 40 mais 9 dos adaptadores) e, no jogo, 11 verificações do lascamento e da palha, 16 do forno, 21 do cobre e 13 da fogueira. Todos aprovados na build `native-0342a42-3fe93c303bff`.

## Auditoria

- [Compatibilidade](COMPATIBILITY.md): nenhum bloqueio de API encontrado para a cadeia do cobre nem para a primeira máquina elétrica. A viabilidade integral continua em aberto.
- [Inventário](MOD_INVENTORY.md): 286 projetos classificados. Nenhum pode ser importado automaticamente.
- [Licenças](LICENSES.md): 50 projetos têm todos os direitos reservados. Create e Ad Astra têm código livre e arte reservada.
- [Referência do cobre](reference/COPPER_CHAIN.md): números e padrões lidos do código-fonte, não medidos no jogo original.

**Próxima ação:** consulte [próximas ações](NEXT_STEPS.md).
