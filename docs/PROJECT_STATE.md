# Estado do projeto

**26/12/2026 · Fase 3 em andamento. O cobre já vai do minério ao lingote no jogo.**

O mod nativo `tfg` tem fogueira, forja de carvão vegetal, fole, vaso e molde. Um teste automatizado jogou no motor real, sem janela: nove cobres nativos pequenos viraram um lingote. **Ainda não é jogável do zero**: nenhum desses itens tem receita nem surge no mundo, só vêm por comando.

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
| Fogueira: guardar toras, acender, aquecer, salvar, devolver toras | sim | sim | sim | **sim, 13 verificações** |
| Forja: 5 carvões, chama inicial, aquecer o vaso, devolver tudo ao quebrar | sim | sim | sim | **sim** |
| Fundir cobre no tick da referência (4722) | sim | sim | sim | **sim, com margem de 2 ticks** |
| Verter 1 mB por tick, desenformar, calor e metal salvos no item | sim | sim | sim | **sim** |
| Fole ao lado da forja | sim | sim | sim | **sim**. Ao lado da fogueira, não testado |
| Chuva no mundo | sim | sim | sim, na simulação | não |
| Aparência, luz e nomes em tela | sim | sim | não | não: o teste roda sem janela |
| Lascamento, cerâmica, ferramenta e receitas | sim | não | não | não |
| Energia e indústria | sim | não | não | não |

Testes na última rodada: 28 na simulação, 34 no mod (os mesmos 28 mais 6 dos adaptadores), 21 verificações do cobre e 13 da fogueira no jogo, todos aprovados na build `native-0342a42-186efebfce95`.

## Auditoria

- [Compatibilidade](COMPATIBILITY.md): nenhum bloqueio de API encontrado para a cadeia do cobre nem para a primeira máquina elétrica. A viabilidade integral continua em aberto.
- [Inventário](MOD_INVENTORY.md): 286 projetos classificados. Nenhum pode ser importado automaticamente.
- [Licenças](LICENSES.md): 50 projetos têm todos os direitos reservados. Create e Ad Astra têm código livre e arte reservada.
- [Referência do cobre](reference/COPPER_CHAIN.md): números e padrões lidos do código-fonte, não medidos no jogo original.

**Próxima ação:** consulte [próximas ações](NEXT_STEPS.md).
