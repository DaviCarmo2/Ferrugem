# Estado do projeto

**26/12/2026 · Fase 0 concluída no essencial. Primeira prova de conceito confirmada no jogo.**

O mod nativo `tfg` compila contra o Horizon fixado e adiciona a fogueira (`tfg:fire_pit`). Um teste automatizado jogou com ela no motor real, sem janela, e passou nas 13 verificações.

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
| Simulação da fogueira: calor, 5 toras, chuva, fole | sim | sim | sim, 14 testes | parcial: aquecimento |
| Fogueira no mundo: guardar toras, acender, salvar, devolver toras | sim | sim | sim, 3 testes do formato salvo | **sim, 13 verificações** |
| Chuva e fole no mundo | sim | só a chuva | sim, na simulação | não |
| Aparência, luz e nome do bloco em tela | sim | sim | não | não: o teste roda sem janela |
| Lascamento, cerâmica, fusão, molde, ferramenta | sim | não | não | não |
| Energia e indústria | sim | não | não | não |

## Auditoria

- [Compatibilidade](COMPATIBILITY.md): nenhum bloqueio de API encontrado para a cadeia do cobre nem para a primeira máquina elétrica. A viabilidade integral continua em aberto.
- [Inventário](MOD_INVENTORY.md): 286 projetos classificados. Nenhum pode ser importado automaticamente.
- [Licenças](LICENSES.md): 50 projetos têm todos os direitos reservados. Create e Ad Astra têm código livre e arte reservada.
- [Referência do cobre](reference/COPPER_CHAIN.md): números e padrões lidos do código-fonte, não medidos no jogo original.

**Próxima ação:** consulte [próximas ações](NEXT_STEPS.md).
