# Próximas ações

O caminho do graveto à picareta de cobre segue a ordem do TerraFirmaGreg, o bronze de bismuto e o ferro forjado vão do minério à ferramenta, e a primeira linha elétrica funciona. Todas as peças dela já saem da bancada com a receita do pack: caldeira, carcaça, circuito, rotor, turbina e trefila. Com elas se fazem a dobradeira, a montadora, as três máquinas da borracha, as seis da oficina e o misturador, e o item pronto passa sozinho de uma a outra. O alto-forno elétrico funde o primeiro alumínio, e do creosoto e da água sai a baquelite do primeiro circuito de média tensão. Um teste confere que todo item do mod tem caminho a partir do que o mundo dá, o guia na tela de conquistas mostra a ordem, e o livro de receitas, as quantidades. Cada trecho foi jogado em separado, e nenhuma pessoa jogou ainda. Objetivo atual: jogar tudo em seguida, do graveto à trefila, sem receber itens.

## Decisões de Davi

- [x] Licença: LGPL-3.0, só a versão 3, com os arquivos derivados do TerraFirmaCraft em EUPL-1.2. Decidida em 28/12/2026.
- [x] Publicar em <https://github.com/DaviCarmo2/Ferrugem>, com o aviso de projeto não oficial e os créditos. Autorizado em 28/12/2026. Ver [LICENSES.md](LICENSES.md#publicação).
- [x] Avisar a equipe do TerraFirmaGreg sobre o projeto, o uso do nome e a autoria por IA, pelo e-mail público da organização no GitHub. Enviado em 28/12/2026, a pedido de Davi. A resposta, do mesmo dia, foi para não usar o nome TerraFirmaGreg. Ver a regra da equipe sobre IA em [LICENSES.md](LICENSES.md#publicação).
- [x] Nome novo: Ferrugem, com a sigla FRG, e o id do mod trocado de `tfg` para `frg`. Decidido em 28/12/2026.
- [ ] Abrir `jogar.cmd`, entrar com a conta da Microsoft que tem o Minecraft e jogar um pouco. A seleção da instância foi conferida pela linha de comando; a janela e a conta, não.
- [x] Enviar ao GitHub os commits com o nome novo. Autorizado em 29/12/2026 e feito no mesmo dia, até o commit `26f0567`. A oficina elétrica foi no mesmo dia, até `b8037b4`, e a troca do endereço, até `b4b967f`. Cada envio novo pede outra autorização.
- [x] Mudar o nome do repositório para Ferrugem. Feito em 29/12/2026. O endereço antigo redireciona, e nenhum outro repositório pode usar aquele nome.
- [x] Responder à equipe do TerraFirmaGreg. Davi disse em 29/12/2026 que já foi enviado.
- [x] Enviar ao GitHub os commits de 31/12/2026: média tensão, clippy, formatação e documentos, até `f020724`, autorizados e enviados no mesmo dia; a lavadora, as centrífugas e o diodo, até `cc8ed5b`, autorizados e enviados em 01/01/2027.
- [x] Enviar ao GitHub os commits de 01/01/2027 da baquelite, da placa fenólica e do circuito de média tensão, até `696843e`. Autorizados e enviados no mesmo dia.
- [ ] Enviar ao GitHub os commits de 01/01/2027 da média tensão: motor, carcaça, transformador, eletrolisador e turbina de 128 V. A autorização anterior valia só para os dois da baquelite.
- [x] Apagar as builds antigas de teste em `.runtime/launcher/versions`. Autorizado por Davi e feito em 31/12/2026: saíram 77, com 29 GB. Ficaram a final (`6c7d6889164b`), a última aprovada antes dela (`5a01ae19c8d6`) e a que a instância antiga `tfg-dev` usa (`90c6b89891cd`).
- [ ] Mudar ou não a descrição do repositório, que cita o TerraFirmaGreg Modern como origem das regras.
- [x] `rustfmt` e `clippy` no Rust portátil do projeto. Baixados em 31/12/2026. Ver a [decisão](DECISIONS.md).

## Próxima fatia: a fábrica anda sozinha

1. [x] Conta de quanto custa cada marco, e veios para o cobre, o bismuto, o zinco e o ferro, que ela mostrou faltar. Ver [PACE.md](reference/PACE.md).
2. [x] Triturar o minério na mó e lavá-lo na água, que o mod não tinha e quase triplica o metal. Ver [ORE.md](reference/ORE.md).
3. [x] Livro de receitas na tela, com as tabelas das máquinas. Sem ele, só quem lê o código sabe quantas chapas vão em cada peça.
4. [ ] Jogar tudo do graveto à trefila, em seguida, sem receber itens. É o que mostra se o ritmo está bom, e não só se cada peça funciona.
5. [x] Tanque nas máquinas elétricas e borracha derretida. A montadora cobre o cabo e faz a esteira com ela. A carcaça não: no pack ela pede polietileno.
6. [x] Bomba elétrica, extrator, reator químico e solidificador: a borracha se faz sem panela nem manivela. Ver [FACTORY.md](reference/FACTORY.md#6-a-borracha-sem-manivela).
7. [x] Torno, triturador, compressor e martelo de forja. Ver [FACTORY.md](reference/FACTORY.md#7-a-oficina).
8. [x] Item que passa de uma máquina a outra, pelo lado que a chave de boca escolhe. A esteira como tampa, que puxa em vez de empurrar, ficou para depois.
9. [x] Forno elétrico e fornalha de ligas elétrica, com fio duplo e quádruplo de cobre.
10. [x] Serpentina de cuproníquel, alto-forno elétrico e o primeiro alumínio, que abrem a média tensão. Ver [MEDIUM_VOLTAGE.md](reference/MEDIUM_VOLTAGE.md).
11. [x] Misturador, com a massa do tijolo de magnésia e a argamassa.
12. [x] Lavadora de minério, centrífuga e centrífuga térmica, com o que cada minério solta, até o arseneto de gálio e o diodo. Ver [ORE.md](reference/ORE.md#a-lavadora-e-as-centrífugas).
13. [x] Baquelite: destilaria, eletrolisador, reator com dois líquidos e prensa de moldar, até a placa fenólica e o circuito de média tensão. Ver [MEDIUM_VOLTAGE.md](reference/MEDIUM_VOLTAGE.md#7-do-creosoto-ao-circuito-de-média-tensão).
14. [x] Sinais de caverna em todos os veios, como na referência.
15. [x] Motor e carcaça de média tensão, o transformador, o eletrolisador e a turbina de 128 V. Ver [MEDIUM_VOLTAGE.md](reference/MEDIUM_VOLTAGE.md#8-o-motor-a-carcaça-e-a-linha-de-128-v).
16. [x] Livro de receitas: a chance em porcentagem, e o bioma dos veios que só nascem em montanha ou colina.
17. [x] Dica do botão de circuito da montadora limitada por linhas, e não por receitas.
18. [ ] Uma linha de baquelite com a energia de turbinas, e não dada por comando: quantas ela pede, e quanto tempo leva uma placa.
19. [ ] **A próxima:** vapor para a turbina de média tensão. Ela pede dezessete caldeiras, e só cabem cinco em volta. O caminho do pack é a caldeira grande de bronze, de vários blocos (`K:server_scripts/tfg/machines/recipes.multiblocks.js:288` e `LargeBoilerMachine` no GregTech). Um cano de vapor resolve também a caldeira que hoje precisa encostar.
20. [ ] As outras máquinas em média tensão. São uma linha em `KINDS` cada uma, mais o bloco, a textura e a bancada, que pede bomba, pistão, esteira e braço de média tensão.

## Fatia concluída: receitas da turbina e da trefila

A carcaça existe. O que falta às duas primeiras máquinas elétricas está em [FIRST_MACHINES.md](reference/FIRST_MACHINES.md), com arquivo e linha.

1. [x] Refazer a lista do que falta, agora que há borracha, válvula eletrônica e braço mecânico.
2. [x] Cano enorme de aço, haste magnética e motor.
3. [x] Cinza da fogueira, resina pegajosa e placa de resina.
4. [x] Mesa de artesão, madeira tratada, parafuso de bronze, maço e placa impressa.
5. [x] Papel e resistor. O papel pede lixívia, que sai da cinza na panela, a esteira de secagem e a raspagem com faca.
6. [x] Prensa no modo de vácuo e válvula a vácuo.
7. [x] Cola na prensa a vácuo, bomba e bocal. Com isso, o circuito. O extrator do pack é elétrico e só vem depois.
8. [x] Trefila com a receita do pack: a primeira máquina elétrica feita no jogo.
9. [x] Cobaltita, latão-cobalto e rotor. Turbina com a receita do pack.
10. [x] Vidro sem fornalha, a auditoria de que tudo se alcança e o guia na tela de conquistas.
11. [x] Dobradeira e montadora, com o que elas pedem. Ver [FACTORY.md](reference/FACTORY.md).

## Fatia concluída: a borracha

O caminho inteiro está na [referência](reference/RUBBER.md).

1. [x] O que a prensa pede do Create: força, eixos e esforço, com arquivo e linha.
2. [x] Menor caminho fiel escolhido: a manivela, e nada mais do Create além do que a prensa e o braço usam.
3. [x] Torneira na árvore e látex como fluido.
4. [x] Panela, enxofre e látex vulcanizado. O breu sai dela também.
5. [x] Aço azul, prata de lei, liga vermelha e as peças pequenas da bigorna.
6. [x] Prensa sobre a bacia aquecida e borracha crua.
7. [x] Fornalha de ligas e compressor a vapor, válvula eletrônica, lingote e placa de borracha.
8. [x] Braço mecânico e mecanismo de precisão.
9. [x] Primeira carcaça, com tudo o que a fatia ensina feito no jogo.

**Ficou para depois:**

- As árvores do pack: seringueira, figueira-borracha e sumaúma, com a geração delas.
- O calor mínimo do lugar para a árvore dar látex ou resina.
- Outras receitas da panela, e os dois veios de enxofre.
- Ferramentas e bigorna de aço azul.
- Outros líquidos e receitas na bacia.
- A mesa de artesão, a tigela de mistura e a trituração a eixo.
- Roda d'água, roda dentada grande, correias e velocidades.
- As outras máquinas a vapor e as de bronze, de baixa pressão.
- Um aviso no braço quando o item na mão dele não é o próximo.

## Fatia concluída: do aço negro ao aço vermelho

A carcaça de toda máquina elétrica pede chapa de aço vermelho e cabo de estanho.

1. [x] Ouro rosa e liga de estanho no cadinho.
2. [x] Aço vermelho fraco, de alto carbono e aço vermelho, soldado e batido na bigorna de aço negro.
3. [x] Bigorna e ferramentas de aço vermelho, e a chapa da carcaça.
4. [x] O que a carcaça e a caldeira pedem, registrado com arquivo e linha.
5. [x] Hastes de aço, canos, tijolo comum, fio e cabo de estanho.
6. [x] Caldeira, caixa e carcaça com a receita do pack. A placa de borracha dos cabos só vem por comando.

## Fatia concluída: do níquel ao aço negro

A caldeira pede uma chapa de aço negro.

1. [x] Ligas, veios, alturas, raridade, ponto de fusão e rendimento registrados.
2. [x] Picareta que cada minério pede e marca de superfície de cada veio.
3. [x] Garnierita, ouro nativo, prata nativa e cassiterita: minério no mundo, bruto pobre, normal e rico, e o pequeno na superfície.
4. [x] Níquel, ouro, prata e estanho no vaso e no cadinho. O níquel pede o fole.
5. [x] Bronze negro, aço fraco, aço negro de alto carbono e aço negro.
6. [x] Bigorna e ferramentas de aço negro, e a chapa da caldeira.
7. [x] Bronze e bronze negro com bigorna e ferramentas próprias, que saíram da mesma tabela.

## Fatia concluída: aço

É o metal das carcaças. No pack, o alto-forno dá ferro-gusa, que a bigorna transforma em aço de alto carbono e depois em aço. Para montar o alto-forno é preciso um cadinho e tijolo refratário, e para acendê-lo, coque. Por isso a fatia tem três partes. A lista completa do que falta até a primeira máquina está na [referência](reference/FIRST_ENERGY.md#7-o-que-falta-entre-a-chapa-de-cobre-e-a-trefila).

1. [x] Alto-forno, cadinho, mó, argila refratária, coque e receitas de bigorna registrados na [referência](reference/STEEL.md).
2. [x] **Parte A:** caulim, grafite, mó, argila refratária e cadinho, na simulação e no jogo.
3. [x] **Parte C:** ventaneira, alto-forno, ferro-gusa, aço, e a bigorna e as ferramentas dele. Nos roteiros, coque e tijolo refratário entram dados por comando.
4. [x] **Parte B:** serra, ripas, barril, argamassa, tijolo refratário, chave de boca, forno de coque e coque.

## Fatia concluída: ferro forjado

1. [x] Forja de lupas registrada na [referência](reference/IRON.md): estrutura, minérios, carvão, tempo, lupa, bigorna e ferramentas.
2. [x] Hematita, limonita e magnetita pequenas no mundo gerado.
3. [x] Forja de lupas na simulação e no jogo.
4. [x] Bigorna, chapa, cabeças e ferramentas de ferro forjado, pelo mesmo caminho das de bronze.

## Fatia concluída: bronze

1. [x] Três bronzes da referência registrados com arquivo e linha. Escolhido o [bronze de bismuto](reference/BRONZE.md).
2. [x] Bismutinita e esfalerita pequenas no mundo gerado.
3. [x] Liga no vaso, com as proporções da referência, latão e metal desconhecido.
4. [x] Bigorna, chapa, cabeças e ferramentas de bronze, pelo mesmo caminho das de cobre.

## Fatia concluída: primeiro gerador e primeira máquina

1. [x] Gerador, cabo, máquina, tensão, corrente e perdas registrados na [referência](reference/FIRST_ENERGY.md).
2. [x] Materiais que faltam listados. Caminho escolhido: caldeira, turbina, fio de cobre nu e trefila, com os números do pack.
3. [x] Rede simulada fora do jogo, com testes e [custo medido](BENCHMARKS.md).
4. [x] Linha completa no jogo: um lingote de cobre vira dois fios.
5. [x] Fio de cobre feito à mão, pela bigorna e pelo alicate.

## Fatia concluída: bigorna

1. [x] Regras da bigorna, da solda e do bônus de forja registradas na [referência](reference/COPPER_CHAIN.md#10-bigorna-solda-e-bônus-de-forja).
2. [x] Bigorna de pedra, bigorna de cobre, tela com os golpes e receitas de cobre.
3. [x] Lingote duplo, chapa, peças quentes na forja e bônus que passa da cabeça para a ferramenta.

## Fatia concluída: começo do jogo como no TerraFirmaGreg

1. [x] Lascamento de pedra: pedras e gravetos soltos no chão, a mesma tela 5×5 e as cabeças de machado, faca, pá, enxada e martelo.
2. [x] Carvoaria: toras empilhadas e cobertas que viram carvão.
3. [x] Ferramentas de madeira e de pedra do jogo base e fornalha fora do caminho, toras só com machado, e o teste do começo ao fim refeito sem elas.

## Fatia concluída: do graveto à ferramenta de cobre

1. [x] Lascamento de argila com tela própria: vaso e molde crus.
2. [x] Forno de cova: da argila crua à cerâmica.
3. [x] Cobre nativo pequeno no mundo.
4. [x] Acendedor, montagem da fogueira e da forja, receita do fole.
5. [x] Molde de cabeça de ferramenta e montagem da ferramenta de cobre.
6. [x] Teste de ponta a ponta no jogo, sem comandos que entreguem itens. Inclui levar à forja o vaso que saiu do forno.

## Dívidas do lascamento

- [ ] Sílex: mesmos desenhos da pedra, mais a espada, com 120 usos. Falta também achá-lo no chão.
- [ ] Dardo de pedra, que a referência manteve por categoria de rocha.
- [ ] Moldes das outras ferramentas (faca, martelo, serra, cinzel, foice, armas) e o molde refratário.
- [ ] Arrastar o mouse para lascar várias células. Hoje é um clique por célula.
- [ ] Som ao lascar.

## Dívidas do forno de cova

- [ ] Acender também os fornos nas quatro diagonais.
- [ ] Paredes: hoje só cubo inteiro fora da tag `frg:flammable`, que é nossa. Vale também para a tampa da carvoaria. A referência aceita qualquer face sólida.
- [ ] Mostrar as peças, a palha e as toras de verdade. Os modelos atuais são um vaso de flor, um fardo de feno e uma tora do jogo base.
- [ ] Peça crua que esquenta aos poucos. Hoje ela só ganha calor ao ficar pronta.
- [ ] Palha com foices, quando existirem. Hoje, faca e enxada.

## Dívidas da forja e do cobre

- [ ] Tirar uma camada por vez da pilha de carvão. Hoje ela devolve todas ao quebrar.
- [ ] Encostar um bloco na pilha com um clique comum. Hoje é preciso agachar, senão ela só mostra as camadas.
- [ ] Forja que puxa o carvão largado em cima dela e queima quem pisa.
- [ ] Quatro recipientes na forja, com molde entre eles. Hoje, cinco peças de metal e um vaso.
- [ ] Cobre, bismuto, zinco e ferro na rocha, com os minérios pobre, normal e rico. Só os quatro metais do aço negro têm.
- [ ] Fole só para a frente e com 20 ticks por sopro. Hoje sopra para os quatro lados, na altura dele e um bloco abaixo, sem intervalo.
- [ ] Mostrar a temperatura no texto do vaso e do molde. As peças de metal já mostram.
- [ ] Cobre solto só sobre as rochas certas. Hoje vale para todo o mundo da superfície, porque ainda não há rochas do TerraFirmaCraft.
- [ ] Conferir se o calor sobrevive a baú, funil e item largado no chão por muito tempo.

## Dívidas do bronze

- [ ] Caminho inteiro do bronze sem receber itens, com os dois minérios recolhidos do mundo. Hoje os roteiros provam cada parte, com itens dados por comando.
- [ ] Peneira de cascalho, que dá estanho, prata e ouro sem ir à montanha.
- [ ] Tela do vaso, com os quatro espaços e a liga prevista. Hoje o minério entra pela outra mão e uma mensagem conta o que há dentro.
- [ ] Bismutinita e esfalerita só sobre as rochas certas, como o cobre. A quantidade de pepitas por grupo é estimativa.
- [ ] Haste, mola, chave de fenda, alicate e as outras peças nos três bronzes. Hoje só chapas, ventaneira e quatro cabeças.
- [ ] Reparo das ferramentas de bronze, junto com as de cobre.

## Dívidas do ferro

- [ ] Caminho inteiro do ferro sem receber itens, com os minérios recolhidos do mundo. Hoje os roteiros provam cada parte, com itens dados por comando.
- [ ] Guardar o calor da carga. A forja de lupas guarda só o tipo e a quantidade, então o que volta dela volta frio.
- [ ] Os três minérios de ferro só sobre as rochas certas, como os outros.
- [ ] Haste, parafuso, martelo, armadura e as outras peças em ferro forjado. Hoje só chapa e quatro cabeças.
- [ ] Derreter ferro no vaso pelo fole, no jogo. A conta está testada; no jogo, só o molde já cheio de ferro fundido foi desenformado.
- [ ] Som, fumaça e luz da forja de lupas acesa.

## Dívidas do caulim, da mó e do cadinho

- [ ] Caminho inteiro do cadinho sem receber itens. São em média 100 argilas de caulim, 5 grafites brutos e 5 bolas de argila. Hoje os roteiros provam cada parte.
- [ ] Assar o caulim no forno de cova, e o bloco de quatro argilas de caulim.
- [ ] Lavar o grafite triturado. Hoje o martelo o separa na bancada.
- [ ] As outras moagens da mó: fundente, farinha, corantes e minérios.
- [ ] Mostrar a pedra de mão girando e o monte de pó em cima da mó. Hoje só a manivela aparece, parada.
- [ ] Funil no cadinho, fluidos por cima e pelos lados, e verter depressa com shift.
- [ ] Caulim em disco de raio 18, com a grama própria dele. O disco do jogo base para no raio 8.

## Dívidas do barril e do coque

- [ ] Argamassa de pó de pedra, uma por pó, quando houver o pó.
- [ ] Barril deitado e torneira; um barril por madeira.
- [ ] As outras receitas de barril: couro, conservas, tinta, água salgada.
- [ ] Escotilhas do forno de coque, para funil e cano.
- [ ] Uso do creosoto: combustível e madeira tratada.
- [ ] Carvão betuminoso, que dá dois coques, com veio próprio.
- [ ] Serra como ferramenta: cortar troncos no mundo e servir de machado.

## Dívidas do alto-forno e do aço

- [ ] Caminho inteiro do aço sem receber itens. Só o bloco do alto-forno pede 32 lingotes de ferro forjado e um cadinho.
- [ ] Parede de tijolo refratário comum com chapas por fora, que é a do TerraFirmaCraft.
- [ ] Alto-forno de cinco andares no jogo. O roteiro monta dois; os cinco estão só na simulação.
- [ ] Ventaneiras dos três bronzes e de ferro forjado feitas no jogo. As de cobre, de aço e de aço negro foram.
- [ ] Hastes, parafusos, engrenagens e carcaças de aço, que são o que as máquinas pedem.

## Dívidas dos veios e do aço negro

- [ ] Caminho inteiro do aço negro sem receber itens. Só a bigorna pede 14 lingotes, e cada um leva um de ferro-gusa e um de aço fraco.
- [ ] Rochas do TerraFirmaCraft, e com elas os veios que contam do nível zero: `normal_garnierite`, `deep_nickel`, `normal_gold` e `normal_galena`.
- [ ] Chumbo, que divide o veio com a prata.
- [ ] Sinal de veio debaixo da água e em cavernas.
- [ ] Pó de pedra e pó mínimo, que o bloco de minério às vezes solta.
- [x] Moer e lavar o minério, que rende mais do que derreter o bruto.
- [ ] Minério com a cor da rocha em volta. Hoje é sempre cinza, até na ardósia profunda.
- [ ] Hastes, parafusos, armadura e as outras peças de aço negro.

## Dívidas das pedras soltas e da carvoaria

- [ ] Rochas próprias. Hoje há uma pedra solta só, com a textura da pedra do jogo base, em todo o mundo da superfície.
- [ ] Juntar pedras no mesmo bloco com o clique, até três. Hoje, o clique com a pedra na mão só começa um bloco novo.
- [ ] Soltar pedra ao minerar: a referência dá de 1 a 4 pedras soltas quando não se usa o martelo. Hoje sai pedregulho.
- [ ] Gravetos que caem das folhas com faca.
- [ ] Serra para as tábuas. Hoje uma tora ainda vira quatro tábuas na mão, como no jogo base.
- [ ] Tela da pilha de toras, que a referência abre de mão vazia. Hoje a mão vazia tira uma tora.
- [ ] Mostrar quantas toras há na pilha e a madeira de cada uma. O modelo é um cubo de carvalho, sempre igual.
- [ ] Fumaça, brasas e som da carvoaria. Hoje a pilha acesa é igual à apagada: só o clique mostra o andamento.
- [ ] Escudo e suporte de poções, que ficaram sem receita junto com as ferramentas de madeira e a fornalha.

## Dívidas das ferramentas

- [ ] Dano de ataque do bônus de forja. Velocidade e desgaste já valem.
- [ ] Definir o reparo. A bigorna do jogo base não aceita mais cobre; juntar duas ferramentas gastas não foi testado.
- [ ] Imagem própria das ferramentas montadas. Só o martelo e a faca de pedra têm; as outras usam a do jogo base.
- [ ] Medir no jogo o dano de ataque das ferramentas.

## Dívidas da bigorna

- [ ] Soldar agachado com o martelo, sem abrir a tela. Hoje, só pelo botão.
- [ ] Peças de cobre que faltam: haste, parafuso, anel, folha, chapa dupla, armadura e as cabeças de martelo, faca, serra, cinzel, foice e armas.
- [ ] Martelos de metal. Hoje só o de pedra serve.
- [ ] Fundente de outras rochas calcárias. Hoje vale calcita, espeleotema e escama de tartaruga, porque o mundo ainda não tem as rochas do TerraFirmaCraft.
- [ ] Fundente na mó, sem gastar martelo. A mó já existe, mas só mói grafite.
- [ ] Direção da bigorna de cobre ao colocar. Hoje ela fica sempre no mesmo eixo.
- [ ] Mostrar na bigorna as peças que estão nela. Faíscas ao golpear.
- [ ] Som próprio para golpe, solda e perda. Hoje são os da bigorna do jogo base, e nenhum foi ouvido.
- [ ] Queimar a mão ao segurar peça quente, do mod Hot or Not do pack.
- [ ] Cancelar o bônus de velocidade ao segurar só a cabeça, se a referência não o der.

## Dívidas da energia

- [x] Receitas da caldeira, da turbina e da trefila, com o que o pack pede.
- [x] Cabo com borracha e fio de estanho.
- [x] Tensão demais: esquentar o fio e explodir a máquina.
- [ ] Borracha do cabo que derrete antes do fio.
- [ ] Explosão ou fogo com água ao lado e chuva.
- [ ] Cano de vapor. Hoje a caldeira precisa encostar na turbina.
- [ ] Água destilada da turbina e cinza da caldeira.
- [ ] Outros circuitos da trefila: fio fino e os fios de oito e dezesseis. O duplo e o quádruplo já saem.
- [ ] Desgaste do alicate com bônus de forja na bancada. O bônus passa para o alicate, mas não poupa os usos da receita.
- [ ] Alicate que corta e liga fios no mundo.
- [ ] Sons da caldeira, da turbina, da trefila e do choque.
- [ ] Refazer a rede por partes. Uma rede de 100 turbinas custa 50 ms quando um fio muda.

## Dívidas da fogueira

- [ ] Chuva: compilada e testada na simulação, falta observar no mundo.
- [ ] Avançar o tempo enquanto o chunk está descarregado, como na referência. Vale também para a forja.
- [ ] Cozimento e pureza da fumaça.
- [ ] Som, fumaça e brasas ao usar o acendedor. Pinhas, folhas e musgo como acendalha.
- [ ] Acendedor que põe fogo em blocos comuns.
- [ ] Toras próprias no lugar das do jogo base.
- [x] Conferir em tela os textos em português.
- [ ] Conferir em tela a luz. Os modelos já foram vistos.

## Medições pendentes

- [ ] Tempo que os veios somam à geração de cada pedaço de mapa. A conta é pequena, mas ninguém a mediu.
- [ ] Separar o custo das linhas de energia no jogo: 100 linhas trabalhando gastam 8% do tick, quase tudo fora da rede. Primeira suspeita: ler e regravar os dados de cada aparelho a cada tick. Ver [BENCHMARKS.md](BENCHMARKS.md).
- [ ] Custo por tick com 1 mil e 10 mil aparelhos acesos. A forja com vaso reescreve o item salvo a cada tick, e a forja acesa confere paredes, tampa e céu a cada tick. São as primeiras candidatas a ajuste. A pilha de toras lê os dados salvos a cada tick mesmo apagada, e a bigorna copia os espaços dela a cada tick.
- [ ] Capacidade térmica do lingote de cobre e dos minérios brutos no TFG: a referência tem dois valores e a leitura do código não resolve qual vence. Usamos 1,429, o do próprio pack.
