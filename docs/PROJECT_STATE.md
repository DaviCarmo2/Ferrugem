# Estado do projeto

**26/12/2026 · Fase 3 em andamento. O cobre já surge no mundo, e fogueira, forja e fole já se montam jogando.**

O mod nativo `tfg` cobre o caminho do graveto ao lingote: cobre solto no chão, acendedor, fogueira, lascamento de argila, forno de cova, pilha de carvão, forja, fole, vaso e molde. Testes automatizados jogaram cada parte no motor real. **O caminho inteiro ainda não foi jogado de uma vez**: cada roteiro recebe por comando os itens de que precisa, e o vaso saído do forno não foi levado à forja no teste. Falta a ferramenta de cobre.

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
| Cobre nativo pequeno na superfície do mundo gerado | sim | sim | não | **sim, em 3 de 6 regiões visitadas** |
| Acendedor: fabricar, juntar itens no chão, gastar durabilidade | sim | sim | sim, a chance | **sim** |
| Pilha de carvão e forja entre pedras, com tampa e parede conferidas | sim | sim | não | **sim, com imagem** |
| Fole fabricado na bancada | sim | sim | não | **sim** |
| Forno de cova: montar, acender, queimar em 8000 ticks, desmoronar | sim | sim | sim | **sim** |
| Palha: capim cortado com enxada | sim | sim | não | **sim** |
| Fogueira: guardar toras, acender, aquecer, salvar, devolver toras | sim | sim | sim | **sim, com imagem** |
| Forja: 5 carvões, chama inicial, aquecer o vaso, devolver tudo ao quebrar | sim | sim | sim | **sim** |
| Fundir cobre no tick da referência (4722) | sim | sim | sim | **sim, com margem de 2 ticks** |
| Verter 1 mB por tick, desenformar, calor e metal salvos no item | sim | sim | sim | **sim** |
| Fole sobre a parede da forja | sim | sim | sim | **sim**. Junto da fogueira, não testado |
| Chuva no mundo | sim | sim | sim, na simulação | não |
| Aparência do forno de cova, do fole e das cerâmicas; luz; textos em português | sim | sim | não | não |
| Lascamento de pedra e ferramenta de cobre | sim | não | não | não |
| Energia e indústria | sim | não | não | não |

Testes na última rodada: 42 na simulação, 51 no mod (os mesmos 42 mais 9 dos adaptadores) e, no jogo, 18 verificações da montagem, 2 da geração do mundo, 11 do lascamento e da palha, 17 do forno, 21 do cobre e 12 da fogueira. Todos aprovados na build `native-0342a42-ab5204372b1f`.

## Auditoria

- [Compatibilidade](COMPATIBILITY.md): nenhum bloqueio de API encontrado para a cadeia do cobre nem para a primeira máquina elétrica. A viabilidade integral continua em aberto.
- [Inventário](MOD_INVENTORY.md): 286 projetos classificados. Nenhum pode ser importado automaticamente.
- [Licenças](LICENSES.md): 50 projetos têm todos os direitos reservados. Create e Ad Astra têm código livre e arte reservada.
- [Referência do cobre](reference/COPPER_CHAIN.md): números e padrões lidos do código-fonte, não medidos no jogo original.

**Próxima ação:** consulte [próximas ações](NEXT_STEPS.md).
