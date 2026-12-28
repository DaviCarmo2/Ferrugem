# Estado do projeto

**28/12/2026 · O aço existe no jogo: o alto-forno derrete ferro com fundente e coque soprado, o ferro-gusa pinga no cadinho, e a bigorna de ferro forjado o bate até virar aço, de que saem outra bigorna e quatro ferramentas. Falta fazer jogando o tijolo refratário e o coque, que ainda só vêm por comando. Cada parte do bronze, do ferro, do cadinho e do aço foi provada com itens dados por comando; o caminho inteiro deles, sem receber itens, ainda não foi jogado. O do graveto à picareta de cobre continua inteiro, e as três máquinas elétricas ainda não têm receita.**

O mod nativo `tfg` tem pedras, gravetos e seis minérios pequenos soltos no chão, lascamento de pedra e de argila, cinco ferramentas de pedra, acendedor, fogueira, forno de cova, carvoaria, forja, fole, vaso, moldes, veios de caulim e de grafite, mó, argila refratária, cadinho, forja de lupas, alto-forno, cinco bigornas, quatro ferramentas de cada metal (cobre, bronze de bismuto, ferro forjado e aço), chave de fenda, alicate, fio de cobre, caldeira, turbina e trefila. Testes automatizados jogaram cada parte no motor real, e um deles joga o caminho inteiro no terreno gerado sem receber nenhum item. Comandos só levam o jogador até o lugar, tiram monstros e chuva e adiantam ou param o relógio.

**As ferramentas de madeira, de pedra, de cobre e de ferro do jogo base e a fornalha não têm mais receita**, e as toras só saem com machado. **Caldeira, turbina e trefila só aparecem por comando ou modo criativo**, porque as peças que elas pedem ainda não existem no projeto. O fio de cobre já se faz jogando. Terreno, árvores, minérios e rochas ainda são os do jogo base. Nenhuma pessoa jogou ainda: tudo foi visto por teste e por imagem.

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
| Caminho inteiro, do graveto à picareta de cobre, com o mundo reaberto no fim | sim | sim | não | **sim, sem receber itens** |
| Pedras e gravetos soltos no mundo gerado | sim | sim | não | **sim: pedras em 6 de 6 regiões, gravetos em 5** |
| Lascamento de pedra: mesma tela, cinco cabeças, custo no primeiro golpe | sim | sim | sim | **sim, com imagem** |
| Ferramentas de pedra: machado, faca, pá, enxada e martelo | sim | sim | não | **sim, com imagem**. Dano de ataque, não medido |
| Carvoaria: empilhar, cobrir, acender, queimar em 18 000 ticks, virar carvão | sim | sim | sim | **sim** |
| Toras só com machado; receitas de madeira, pedra e fornalha desligadas | sim | sim | não | **sim** |
| Vaso que sai quente do forno e só aceita minério depois de esfriar | sim | sim | sim | **sim** |
| Lascamento de argila: tela 5×5, vaso e molde crus, custo de 5 argilas | sim | sim | sim | **sim, com imagem da tela** |
| Cobre nativo pequeno na superfície do mundo gerado | sim | sim | não | **sim, em 3 de 6 regiões visitadas** |
| Acendedor: fabricar, juntar itens no chão, gastar durabilidade | sim | sim | sim, a chance | **sim** |
| Pilha de carvão e forja entre pedras, com tampa e parede conferidas | sim | sim | não | **sim, com imagem** |
| Fole fabricado na bancada | sim | sim | não | **sim** |
| Forno de cova: montar, acender, queimar em 8000 ticks, desmoronar | sim | sim | sim | **sim** |
| Palha: capim cortado com faca ou enxada | sim | sim | não | **sim** |
| Fogueira: guardar toras, acender, aquecer, salvar, devolver toras | sim | sim | sim | **sim, com imagem** |
| Forja: 5 carvões, chama inicial, aquecer o vaso, devolver tudo ao quebrar | sim | sim | sim | **sim** |
| Fundir cobre no tick da referência (4722) | sim | sim | sim | **sim, com margem de 2 ticks** |
| Verter 1 mB por tick, desenformar, calor e metal salvos no item | sim | sim | sim | **sim** |
| Bigorna de pedra aberta com o martelo; solda de dois lingotes em um duplo | sim | sim | sim, as regras | **sim, com imagem da tela** |
| Bigorna de cobre; golpes, regras, alvo pela semente do mundo, chapa e cabeça de picareta | sim | sim | sim: toda receita tem solução em todo alvo | **sim, com imagem**. Machado, pá e enxada forjados, só na simulação |
| Peça começada que guarda trabalho, plano e calor ao sair da bigorna e ao reabrir o mundo | sim | sim | sim | **sim** |
| Bônus de forja na ferramenta: velocidade e desgaste | sim | sim | sim, a conta | **sim, no nível perfeito**. Dano, não implementado |
| Peças de cobre que esquentam na forja e derretem no vaso | sim | sim | sim | **sim** |
| Dica do item com temperatura e bônus | sim | sim | sim, o texto | **sim, com imagem, em inglês** |
| Bismutinita e esfalerita na superfície do mundo gerado | sim | sim | não | **sim: bismutinita em 2 de 6 regiões, esfalerita em 3** |
| Liga no vaso: cada minério no seu ponto de fusão, proporções da referência, latão e metal desconhecido | sim | sim | sim | **sim: bronze de bismuto nos ticks previstos**. O lingote de latão, só na simulação |
| Molde que guarda um metal só e recusa outro; vaso que devolve minério | sim | sim | sim | **sim** |
| Vaso e molde salvos antes do bronze, lidos como cobre | sim | sim | sim | **sim**, com itens no formato antigo |
| Bigorna de bronze; solda na de cobre; temperaturas próprias do metal | sim | sim | sim: toda receita tem solução em todo alvo | **sim, com imagem**. Machado, pá e enxada forjados, só na simulação |
| Ferramentas de bronze: 975 usos, velocidade e bônus | sim | sim | não | **sim, com imagem**. Dano de ataque, não medido |
| Hematita, limonita e magnetita na superfície do mundo gerado | sim | sim | não | **sim: hematita em 5 de 6 regiões, limonita em 2, magnetita em 1** |
| Forja de lupas: portão entre isolantes, um a três andares, carga pela chaminé, queima de 15 000 ticks | sim | sim | sim | **sim, com imagem**. Tijolo, concreto e tijolo refratário como parede, não testados |
| Estrutura quebrada, portão quebrado e mundo reaberto com a forja acesa | sim | sim | sim | **sim** |
| Coluna derretida que mostra a carga, brilha e fere | sim | sim | sim, as camadas | **sim, com imagem** |
| Lupa a 1534 °C, uma por quebra; duas forjas na bigorna de bronze até o lingote | sim | sim | sim | **sim, com imagem** |
| Bigorna de ferro forjado; solda na de bronze; chapa e as quatro cabeças forjadas | sim | sim | sim: toda receita tem solução em todo alvo | **sim, com imagem** |
| Ferramentas de ferro forjado: 1920 usos, velocidade e bônus | sim | sim | não | **sim, com imagem**. Dano de ataque, não medido |
| Ferro forjado que derrete em ferro fundido; lingote do molde | sim | sim | sim | **só o lingote do molde**. Derreter com o fole, só na simulação |
| Depósitos de caulim em três camadas, com o lírio-de-sangue em cima; veio de grafite | sim | sim | não | **sim, com imagem**. O caulim em 2 de 4 biomas procurados |
| Mó: pedra de mão que se gasta, volta de 90 ticks, monte que sai com a mão | sim | sim | sim | **sim, com imagem** |
| Caulim que assa no vaso a 500 °C e vira pó em 20% das vezes | sim | sim | sim | **sim** |
| Argila refratária e o cadinho cru, lascado em U; cadinho queimado no forno de cova | sim | sim | sim | **sim, com imagem da tela** |
| Cadinho: nove espaços, 4608 mB, esquenta da forja, liga o que derrete e verte no molde | sim | sim | sim | **sim, com imagem da tela** |
| Cadinho quebrado que leva o metal; metal que endurece e volta a derreter | sim | sim | sim | **sim** |
| Alto-forno: chaminé de tijolo isolado, carga em pares, coluna derretida, fogo só com coque | sim | sim | sim | **sim, com imagem**. Cinco andares, só na simulação; dois, no jogo |
| Ventaneira: sem ela o fole não sopra; gasta um uso por segundo de ar | sim | sim | sim | **sim, com imagem da tela** |
| Ferro que derrete em ferro-gusa e pinga no cadinho, com o calor do forno | sim | sim | sim | **sim** |
| Estrutura quebrada, alto-forno quebrado aceso e mundo reaberto com carga | sim | sim | sim | **sim** |
| Ferro-gusa, aço de alto carbono e aço na bigorna; chapas duplas e ventaneiras | sim | sim | sim: toda receita tem solução em todo alvo | **sim, com imagem**. Ventaneiras de bronze e ferro, só na simulação |
| Bigorna e ferramentas de aço: 2560 usos, velocidade e bônus; obsidiana | sim | sim | sim, as cabeças | **sim, com imagem**. Dano de ataque, não medido |
| Receita do coque e do tijolo refratário | sim | não | não | não |
| Fole sobre a parede da forja | sim | sim | sim | **sim**. Junto da fogueira, não testado |
| Chuva no mundo | sim | sim | sim, na simulação | não |
| Moldes de cabeça e ferramentas de cobre: picareta, machado, pá e enxada | sim | sim | sim, os moldes | **sim, com imagem**. Dano de ataque, não medido |
| Texturas próprias das peças cruas, dos moldes e das cabeças | sim | sim | não | **sim, com imagem** |
| Aparência do fole; luz; textos em português | sim | sim | não | não |
| Caldeira de alta pressão: água por balde, carvão, calor, vapor aos vizinhos, explosão se seca | sim | sim | sim | **sim, com imagem da tela**. Toras como combustível e vapor solto no ar, só na simulação |
| Turbina a vapor: 32 V e 1 A pela frente, espera quando a reserva enche | sim | sim | sim | **sim, com imagem da tela** |
| Fio de cobre nu: liga-se sozinho, perde 4 EU por bloco, queima com 2 A, dá choque | sim | sim | sim | **sim, com imagem** |
| Trefila: circuito na tela, um lingote vira dois fios em 63 ticks a 7 EU, recuo sem energia | sim | sim | sim | **sim, com imagem da tela**. O tempo exato, só na simulação |
| Energia, água, calor, progresso e circuito guardados ao reabrir o mundo | sim | sim | sim | **sim: água, calor e circuito**. Energia e progresso, só no teste de gravação |
| Haste, mola, ponta, chave de fenda, cabeça e alicate; chapa e alicate fazem fio | sim | sim | sim: toda receita tem solução em todo alvo | **sim, com imagem** |
| Receitas da caldeira, da turbina e da trefila | sim | não | não | não |
| Sons da linha elétrica; textos dela em português | sim | só os textos | não | não |

Testes na última rodada, a da parte C do aço: 142 na simulação, 189 no mod (os mesmos 142 mais os dos adaptadores) e, no jogo, na build `native-0342a42-6a4cd5d8c5fb`: 26 verificações do alto-forno, 18 do aço, 29 do cadinho, 31 da forja de lupas, 18 do ferro, 14 da geração do mundo, 8 das peças quentes, 11 da liga, 21 do cobre, 17 do forno, 18 da carvoaria e 12 da fogueira. O do caminho inteiro parou na metade, com 11 de 11: o roteiro clicou antes de o servidor fechar a tela de lascamento. A espera foi corrigida, e ele ainda não foi repetido.

Os roteiros da bigorna e do lascamento passaram pela última vez na build `native-0342a42-347522fc7ad6`, e os do bronze, das ferramentas, do fio, da energia, da pedra e da montagem, na `native-0342a42-3b88cb06026d`. O custo da energia no jogo não foi medido de novo.

## Auditoria

- [Compatibilidade](COMPATIBILITY.md): nenhum bloqueio de API encontrado para a cadeia do cobre nem para a primeira máquina elétrica. A viabilidade integral continua em aberto.
- [Inventário](MOD_INVENTORY.md): 286 projetos classificados. Nenhum pode ser importado automaticamente.
- [Licenças](LICENSES.md): 50 projetos têm todos os direitos reservados. Create e Ad Astra têm código livre e arte reservada.
- Referências do [cobre](reference/COPPER_CHAIN.md), do [bronze](reference/BRONZE.md), do [ferro](reference/IRON.md), do [aço](reference/STEEL.md) e da [energia](reference/FIRST_ENERGY.md): números e padrões lidos do código-fonte, não medidos no jogo original.
- [Medições](BENCHMARKS.md): custo da rede elétrica fora e dentro do jogo.

**Próxima ação:** consulte [próximas ações](NEXT_STEPS.md).
