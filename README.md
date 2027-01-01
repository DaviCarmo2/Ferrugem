# Ferrugem

*Ferrugem: Portuguese for rust, a survival mod written in Rust.*

> **Projeto de fã, não oficial e sem fins lucrativos.** Não é feito, aprovado nem apoiado pelas equipes do TerraFirmaGreg, do TerraFirmaCraft, do GregTech CEu ou do Horizon.
>
> **NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.**
>
> *Unofficial, non-commercial fan project, with code written by an AI (Claude). Not made, approved or supported by the TerraFirmaGreg, TerraFirmaCraft, GregTech CEu or Horizon teams. See [NOTICE.md](NOTICE.md).*

Ferrugem é um mod nativo para o Horizon, escrito em Rust, que segue as regras do TerraFirmaGreg Modern. Estágio inicial: há um mod nativo em que o jogador recolhe gravetos, pedras e cobre do chão, lasca ferramentas de pedra, faz vaso e moldes de argila, queima a cerâmica no forno de cova e as toras na carvoaria, monta a forja, funde o cobre, fabrica picareta, machado, pá e enxada e, na bigorna, solda lingotes e forja chapas, cabeças melhores que as moldadas e o alicate que corta fio de cobre. Com bismutinita e esfalerita, liga bronze no vaso e faz a bigorna e as ferramentas seguintes. Com ela, tira lupas de ferro da forja de lupas e as bate até virarem ferro forjado, que dá outra bigorna e outras ferramentas. O caulim e o grafite do mundo, triturados na mó, viram a argila refratária do cadinho, que liga e verte metal sobre a forja. No barril se faz a argamassa, e com ela os tijolos refratários e o forno de coque. No alto-forno, ferro, fundente e coque viram o ferro-gusa de que a bigorna tira o aço, a bigorna de aço e as ferramentas dele. Todo metal fica em veios na rocha, que as pedrinhas soltas denunciam na superfície, e o minério triturado na mó e lavado na água rende quase o triplo. Com níquel, ouro, prata e estanho se chega ao aço negro e ao aço vermelho. A caldeira se monta com a receita do pack e move a fornalha de ligas e o compressor. O látex das árvores vira borracha em uma prensa movida a manivela, e com ela saem o cabo de estanho e a primeira carcaça de máquina. Na mesa de artesão se desenham os moldes e a placa impressa, e com papel, cola e válvulas ela vira o primeiro circuito. O cobalto dá o rotor, e com os dois se montam a turbina a vapor e a trefila, a primeira máquina elétrica. Depois vêm a dobradeira e a montadora, que poupam lingote e ferramenta, e o extrator, o reator químico e o solidificador, que fazem borracha da tora sem panela nem manivela. A oficina soma triturador, torno, compressor, forno, fornalha de ligas e martelo elétricos, e a chave de boca escolhe por que lado o item pronto passa para a máquina vizinha. Um guia na tela de conquistas mostra o que fazer em cada passo. Um teste confere que todo item tem um caminho a partir do que o mundo dá, e outro joga do graveto à picareta em um mundo novo, sem receber itens e sem ferramentas de madeira nem fornalha.

Não há build pronta para baixar. Para jogar é preciso ter a sua própria cópia do jogo: nenhum arquivo do Minecraft vem aqui.

## Jogar

Depois de gerar a build (ver [Compilar e testar](#compilar-e-testar)), dê dois cliques em `jogar.cmd`, no Windows. Ele abre o Horizon Launcher já na instância do mod, com mundos e opções guardados em `.runtime/`, separados de qualquer outro Horizon seu. Na primeira vez, o launcher pede a conta da Microsoft que tem o Minecraft: Java Edition. Depois é só apertar Play e criar um mundo.

Dentro do mundo, aperte `L`: a aba Ferrugem é o guia, com 74 passos na ordem em que se alcançam. `R` abre o livro de receitas, e `R` ou `U` sobre um item do inventário mostra como se faz ou para que serve. O primeiro é achar um graveto e uma pedra no chão. Para ter os textos do mod em português, escolha *Português (Brasil)* nas opções de idioma do jogo.

## Créditos e licença

O jogo que este projeto segue foi criado por outras pessoas. As regras vêm do [TerraFirmaGreg Modern](https://github.com/TerraFirmaGreg-Team/Modpack-Modern), do [TerraFirmaCraft](https://github.com/TerraFirmaCraft/TerraFirmaCraft) e do [GregTech CEu Modern](https://github.com/GregTechCEu/GregTech-Modern), reescritas em Rust. O código foi escrito por uma IA, o Claude, sob a direção de Davi Carmo. As texturas são próprias, desenhadas por programa, e nenhuma arte, som ou arquivo desses projetos está aqui.

O projeto é [LGPL-3.0](LICENSE), só a versão 3. Os arquivos que derivam do TerraFirmaCraft são [EUPL-1.2](LICENSES/EUPL-1.2.txt) e dizem isso na primeira linha. Origem, autores e versões estão em [NOTICE.md](NOTICE.md). Tudo é entregue sem garantia.

É autor de um desses projetos e quer corrigir ou tirar algo? Abra uma [issue](https://github.com/DaviCarmo2/Ferrugem/issues).

## Compilar e testar

Tudo fica em `.runtime/` e `.cache/`, fora do Git. Na raiz do projeto, no Git Bash:

```bash
source tools/env.sh
cargo test -p frg-sim                                             # regras, sem o jogo
(cd mods/frg && CARGO_TARGET_DIR=../../target/mod cargo test --lib)   # mod contra o SDK
cargo clippy -p frg-sim --all-targets                            # avisos; no mod, o mesmo com --lib
cargo fmt -p frg-sim && (cd mods/frg && cargo fmt)                # formata, com o rustfmt.toml da raiz
horizon native-build mods/frg --instance frg-dev --trust-native-code  # gera a build
cargo run --release -p frg-sim --example grid_cost                # mede a rede de fios, sem o jogo
B=.runtime/launcher/versions/native-0342a42-XXXX
bash tools/ingame/all.sh $B         # joga todos os roteiros abaixo, em cerca de uma hora e meia
node tools/ingame/worldgen.mjs $B   # joga: achar minérios, pedra e graveto no mundo gerado
node tools/ingame/stone.mjs $B      # joga: lascar pedra, montar e usar as ferramentas
node tools/ingame/log-pile.mjs $B   # joga: empilhar, cobrir e queimar toras até virarem carvão
node tools/ingame/setup.mjs $B      # joga: montar fogueira, forja e fole
node tools/ingame/knapping.mjs $B   # joga: lascar argila na tela, colher palha
node tools/ingame/pit-kiln.mjs $B   # joga: queimar a cerâmica
node tools/ingame/copper.mjs $B     # joga: do minério ao lingote
node tools/ingame/hot-metal.mjs $B  # joga: aquecer e derreter peças de cobre na forja
node tools/ingame/anvil.mjs $B      # joga: soldar e forjar cobre nas bigornas
node tools/ingame/alloy.mjs $B      # joga: ligar bronze de bismuto no vaso
node tools/ingame/bronze.mjs $B     # joga: soldar, forjar e usar bronze
node tools/ingame/bloomery.mjs $B   # joga: montar a forja de lupas, carregar, queimar e tirar as lupas
node tools/ingame/iron.mjs $B       # joga: bater a lupa, fazer a bigorna e usar ferro forjado
node tools/ingame/crucible.mjs $B   # joga: caulim, mó, argila refratária e cadinho até ligar bronze nele
node tools/ingame/barrel.mjs $B     # joga: serra, ripas, barril, água de cal e argamassa
node tools/ingame/coke-oven.mjs $B  # joga: tijolos, chave de boca, forno de coque e coque
node tools/ingame/blast-furnace.mjs $B # joga: montar, carregar e soprar o alto-forno até o ferro-gusa
node tools/ingame/steel.mjs $B      # joga: do ferro-gusa às ferramentas de aço
node tools/ingame/veins.mjs $B      # joga: achar e cavar os quinze veios de minério
node tools/ingame/black-steel.mjs $B # joga: do bronze negro às ferramentas de aço negro
node tools/ingame/red-steel.mjs $B  # joga: do ouro rosa às ferramentas de aço vermelho
node tools/ingame/machine-hull.mjs $B # joga: tijolo, caldeira, fio e cabo de estanho e carcaça
node tools/ingame/latex.mjs $B      # joga: torneira, látex, panela, enxofre e breu
node tools/ingame/press.mjs $B      # joga: manivela, roda dentada, bacia, prensa e braço mecânico
node tools/ingame/blue-steel.mjs $B # joga: prata de lei, aço azul, liga vermelha e as peças pequenas da prensa
node tools/ingame/steam-machines.mjs $B # joga: fornalha de ligas e compressor a vapor
node tools/ingame/rubber-bench.mjs $B # joga: as receitas de bancada, da lima à carcaça
node tools/ingame/artisan-table.mjs $B # joga: a mesa de artesão, a placa impressa e os moldes
node tools/ingame/first-hull.mjs $B # joga: do látex vulcanizado à primeira carcaça, de uma vez
node tools/ingame/paper.mjs $B      # joga: lixívia, polpa, esteira e papel
node tools/ingame/circuit.mjs $B    # joga: cola, bomba, bocal, circuito e trefila
node tools/ingame/glass.mjs $B      # joga: cal, barrilha, vidro e vidraça, sem fornalha
node tools/ingame/turbine.mjs $B    # joga: cobalto, latão-cobalto, rotor, turbina e trefila ligadas
node tools/ingame/book.mjs $B      # joga: o livro de receitas, com a busca, as teclas e o botão no inventário
node tools/ingame/crushing.mjs $B   # joga: minério triturado na mó, lavado na água, e o metal que cada forma dá
node tools/ingame/factory.mjs $B    # joga: pistão, esteira, braço, dobradeira e montadora
node tools/ingame/rubber-line.mjs $B # joga: extrator, reator químico, solidificador e borracha derretida
node tools/ingame/workshop.mjs $B   # joga: as seis máquinas da oficina, a saída de itens e o funil
node tools/ingame/blast.mjs $B      # joga: o alto-forno elétrico, as portas dele e o primeiro alumínio
node tools/ingame/refining.mjs $B   # joga: a lavadora, as duas centrífugas e o caminho do realgar ao diodo
node tools/ingame/bakelite.mjs $B   # joga: do creosoto e da água à chapa de baquelite, e a placa fenólica até o circuito de média tensão
node tools/ingame/medium-voltage.mjs $B   # joga: as turbinas, o transformador e o eletrolisador de 128 V, o cabo que queima e a máquina que explode
node tools/ingame/guide.mjs $B      # joga: o guia na tela de conquistas
node tools/ingame/portuguese.mjs $B # joga: as telas e o guia em português
node tools/ingame/wire.mjs $B       # joga: forjar o alicate e cortar o fio de cobre
node tools/ingame/energy.mjs $B     # joga: caldeira, turbina, fio e trefila
node tools/ingame/energy-cost.mjs $B # mede o custo de 100 linhas de energia no jogo
node tools/ingame/fire-pit.mjs $B   # joga: fogueira
node tools/ingame/tools.mjs $B      # joga: fundir cabeças, montar e usar as ferramentas
node tools/ingame/journey.mjs $B    # joga: do graveto à picareta de cobre, sem receber itens
```

O `native-build` informa o nome da build no fim. A primeira abertura de cada build leva até 90 segundos; as seguintes, bem menos. Os roteiros `worldgen`, `alloy`, `copper`, `hot-metal`, `pit-kiln`, `log-pile`, `fire-pit` e `energy-cost` rodam sem desenhar. Todos os outros desenham a tela sem abrir janela e precisam de placa de vídeo. Não rode dois dos que desenham ao mesmo tempo. O do começo ao fim leva de sete a dez minutos; o do cadinho e o do alto-forno, uns cinco; os outros, de um a três. Com pouca memória, acrescente `CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0` ao segundo teste.

Scripts de preparação, a rodar uma vez em cada máquina:

- `tools/env.ps1` e `tools/env.sh`: apontam launcher, jogo e Rust para `.runtime/`.
- `tools/sync-sdk.ps1`: baixa e confere o SDK fixado.
- `horizon instance create frg-dev`: cria a instância de teste que o `native-build` usa.
- `tools/fetch-minecraft.mjs`: baixa da Mojang os arquivos da versão que você já tem instalada e confere cada SHA-1. Não os redistribua.
- `tools/inventory/build-inventory.mjs`: refaz o inventário e parte das licenças.
- `tools/make-textures.mjs`: redesenha as texturas próprias a partir dos padrões de lascamento, os símbolos da bigorna e as faces das máquinas. Rode depois de mudar ou acrescentar um padrão.

**Rode `native-build` só com código em que você confia.** Mods nativos executam com os seus direitos, sem isolamento.

## Começar no Claude Code

Abra **esta pasta**, a que contém `CLAUDE.md`. No aplicativo Claude, entre em **Code**, inicie uma sessão local e escolha **Open a folder**. Se aparecer a opção de worktree, use a própria pasta: `.runtime/` e `.cache/` não acompanham o worktree.

Pelo PowerShell, aberto nesta pasta, basta executar `claude`. Se houver uma solicitação de confiança, confira se o caminho corresponde a esta pasta. Para conferir as instruções carregadas, use `/memory`.

Envie esta mensagem na primeira sessão.

> Leia CLAUDE.md e PROMPT_MESTRE.md por inteiro. Confira o estado do projeto e comece a Fase 0 agora. Registre as evidências e avance até testar o primeiro item ou bloco nativo em uma instância isolada, se for viável. Siga os limites do projeto e me responda em português.

Para retomar em outra sessão, envie a mensagem a seguir.

> Leia CLAUDE.md, o estado atual e as próximas ações. Confira o Git e continue do último ponto verificado. Atualize os registros antes de encerrar.

## Onde acompanhar

- [Prompt mestre](PROMPT_MESTRE.md) — visão, requisitos e critérios de aceitação.
- [Estado atual](docs/PROJECT_STATE.md) e [próximas ações](docs/NEXT_STEPS.md).
- [Roteiro](docs/ROADMAP.md) e [decisões](docs/DECISIONS.md).
- [Compatibilidade](docs/COMPATIBILITY.md), [inventário](docs/MOD_INVENTORY.md) e [licenças](docs/LICENSES.md).
- [Arquitetura](docs/ARCHITECTURE.md), [desempenho](docs/BENCHMARKS.md), [pendências](docs/KNOWN_ISSUES.md) e [histórico](docs/CHANGELOG.md).

Consulte a documentação oficial do [Claude Code para desktop](https://code.claude.com/docs/en/desktop) e das [instruções de projeto](https://code.claude.com/docs/en/memory).
