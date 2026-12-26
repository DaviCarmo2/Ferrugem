# Projeto — TerraFirmaGreg Rust Edition

## 1. Objetivo principal

Quero desenvolver uma versão nativa em Rust do modpack TerraFirmaGreg Modern, originalmente desenvolvido para Minecraft Java Edition 1.20.1 Forge, utilizando como plataforma o Horizon (Minecraft Rust Edition).

O objetivo é alcançar a maior fidelidade funcional possível ao modpack original, respeitando as licenças dos componentes utilizados, preservando sua complexidade, progressão tecnológica, mecânicas de sobrevivência e profundidade industrial.

Quero aproveitar as características do Rust para buscar melhorias em desempenho, consumo de memória, estabilidade e escalabilidade.

Este é um projeto de longo prazo. Trabalhe de maneira incremental, modular e autônoma. Assuma a responsabilidade pela arquitetura, engenharia Rust, desenvolvimento de mods, otimização e testes. Responda e mantenha a comunicação comigo em português brasileiro.

## 2. Fontes principais

Estude os projetos e suas documentações oficiais. Verifique a procedência dos endereços, as versões e as licenças antes do uso. Confira na documentação ou no código atual cada API que pretende usar.

### Horizon — Minecraft Rust Edition

- https://github.com/horizon-rust/horizon
- https://playhorizon.dev/docs
- https://playhorizon.dev/docs/modpacks
- https://playhorizon.dev/docs/mod-code

### TerraFirmaGreg Modern

- https://github.com/TerraFirmaGreg-Team/Modpack-Modern
- https://www.curseforge.com/minecraft/modpacks/terrafirmagreg-modern

### Projetos relacionados

Localize os repositórios oficiais e as versões efetivamente utilizadas pelo modpack para TerraFirmaCraft, GregTech Modern, TerraFirmaGreg Core, Create, Greate, KubeJS, FTB Quests, Applied Energistics 2, Ad Astra e demais dependências identificadas. Trate essa lista como ponto de partida até conferir o manifesto.

## 3. Regras fundamentais

- Utilize Rust como linguagem principal e priorize o sistema oficial de mods nativos do Horizon.
- Preserve a compatibilidade com atualizações futuras. Evite modificar o código-fonte principal do Horizon quando a API de mods for suficiente. Se precisar de mudanças no motor, documente os motivos e mantenha as propostas isoladas.
- A versão final deve executar a lógica do jogo sem depender de uma JVM. Java pode ser usado durante desenvolvimento, análise e testes comparativos. Não tente executar arquivos Forge JAR diretamente no Horizon.
- Reaproveite dados e componentes conforme as licenças aplicáveis. Respeite atribuições, direitos autorais e condições de redistribuição. Quando não houver autorização para reutilizar código ou recursos, desenvolva uma implementação própria ou utilize alternativas autorizadas. Não redistribua arquivos proprietários do Minecraft.
- Documente cada simplificação de comportamento ou divergência em relação à referência.
- Não declare uma funcionalidade concluída sem testes. Não invente resultados, benchmarks ou compatibilidades. Só apresente ganhos de desempenho com medições reais.

## 4. Fase 0 — Auditoria de viabilidade

Antes do desenvolvimento principal, faça uma auditoria técnica.

### 4.1. Computador

Identifique sistema operacional, processador, núcleos e threads, RAM, GPU, espaço em disco, Rust, Cargo, Git, ferramentas de compilação e dependências necessárias. Verifique em locais pertinentes se já existem instalações do Horizon e do TerraFirmaGreg. Não recolha segredos, identificadores pessoais ou credenciais. Preserve configurações globais, instalações, mundos e arquivos existentes.

### 4.2. Horizon

Investigue separadamente o suporte atual para cada capacidade.

- Registro de blocos e itens, entidades, block entities, eventos, hooks e processamento por ticks.
- Geração procedural de mundo, biomas e estruturas.
- Inventários, interfaces gráficas, renderização personalizada, modelos e animações.
- Fluidos, energia e comunicação entre mods.
- Persistência, multiplayer, sincronização cliente-servidor, threads e processamento assíncrono.
- Mods nativos em Rust, WebAssembly e importação de modpacks Java.

Classifique cada recurso como suportado, parcialmente suportado, não suportado, a investigar ou dependente de uma extensão do Horizon. Separe as informações da documentação das provas de execução.

### 4.3. TerraFirmaGreg

Obtenha a versão estável mais recente disponível por fonte autorizada. Registre exatamente a versão usada. Diferencie os arquivos da versão publicada da branch de desenvolvimento.

Analise o manifesto, dependências diretas e transitivas, configurações, scripts KubeJS, datapacks, resource packs, receitas, tags, loot tables, modelos, texturas, estruturas, sistemas de progressão, missões, integrações entre mods, alterações do TerraFirmaGreg Core, dependências exclusivas do Forge e licenças.

Se disponível, use o importador oficial do Horizon em uma instância isolada para gerar um relatório real de compatibilidade. Um mod parcialmente importado ainda precisa de validação funcional.

### 4.4. Matriz de compatibilidade

Para cada componente, registre nome, versão, função, dependências, licença, repositório oficial, compatibilidade com Horizon, conteúdo reaproveitável, lógica a reimplementar, complexidade, prioridade, bloqueios técnicos, estado e testes necessários.

| Classe | Critério |
| --- | --- |
| A | Importação automática possível |
| B | Importação parcial |
| C | Reimplementação nativa necessária |
| D | Dependência dispensável no Horizon |
| E | Necessita extensão ou alteração do motor |
| F | Bloqueado por limitação técnica ou licença |
| G | Ainda não investigado |

Explique o método e o denominador de qualquer percentual de compatibilidade.

## 5. Arquitetura do projeto

Planeje uma arquitetura modular com Cargo Workspace, se compatível com a estrutura exigida pelo Horizon. A árvore abaixo é uma proposta.

```text
TerraFirmaGreg-Rust/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── CLAUDE.md
├── PROMPT_MESTRE.md
├── crates/
│   ├── tfg-core/
│   ├── tfg-api/
│   ├── tfg-horizon/
│   ├── tfg-materials/
│   ├── tfg-metallurgy/
│   ├── tfg-worldgen/
│   ├── tfg-survival/
│   ├── tfg-agriculture/
│   ├── tfg-geology/
│   ├── tfg-machines/
│   ├── tfg-energy/
│   ├── tfg-fluids/
│   ├── tfg-kinetics/
│   ├── tfg-recipes/
│   ├── tfg-progression/
│   ├── tfg-quests/
│   ├── tfg-networking/
│   ├── tfg-storage/
│   └── tfg-ui/
├── tools/
│   ├── modpack-analyzer/
│   ├── asset-importer/
│   ├── recipe-converter/
│   ├── dependency-scanner/
│   └── benchmark-runner/
├── assets/
├── data/
├── configs/
├── tests/
├── benchmarks/
└── docs/
```

Adapte a estrutura depois de estudar a arquitetura real do Horizon. Evite criar módulos vazios sem necessidade. Separe a simulação da integração com o motor quando isso facilitar testes e manutenção. Defina materiais, receitas, máquinas e progressão por dados sempre que possível.

## 6. Fase 1 — Ferramentas de migração

Automatize a migração autorizada em etapas verificáveis.

### Modpack Analyzer

Leia manifestos do CurseForge e Modrinth, identifique arquivos JAR, extraia metadados, mapeie dependências e namespaces, analise configurações, gere relatórios de compatibilidade, detecte conflitos e identifique recursos potencialmente reutilizáveis.

### Asset Importer

Investigue e implemente a importação permitida de texturas, modelos, traduções, blockstates, tags, loot tables, estruturas, arquivos JSON e recursos de interface.

### Recipe Converter

Crie uma representação intermediária para crafting convencional, receitas de máquinas e metalurgia, processamento químico, temperaturas, tempo, consumo energético, insumos sólidos e líquidos, catalisadores, probabilidades de saída e subprodutos.

Analise scripts KubeJS, classificando o que pode ser convertido automaticamente e o que exige implementação manual. Não execute scripts ou binários desconhecidos diretamente no computador principal.

## 7. Fase 2 — Núcleo de simulação

Desenvolva a infraestrutura comum conforme a necessidade dos protótipos.

- Registro centralizado de materiais, identificadores estáveis, propriedades físicas, densidade, durabilidade e qualidade.
- Temperatura, capacidade térmica, transferência de calor, pontos de fusão, estados físicos e composição de ligas metálicas.
- Receitas, eventos, configurações, persistência, versionamento e migração dos dados salvos.

Prefira unidades inteiras ou representações determinísticas nas simulações que exigirem resultados reproduzíveis.

## 8. Fase 3 — TerraFirmaCraft

Reimplemente progressivamente as mecânicas de sobrevivência verificadas na versão original do modpack.

### Geologia e geração de mundo

Camadas geológicas, tipos de rochas, minerais, veios de minério, distribuição geográfica dos recursos, clima, temperatura, precipitação, estações do ano, vegetação, solos, rios, oceanos e cavernas.

### Sobrevivência

Sede, fome, nutrição, conservação e deterioração de alimentos, temperatura corporal quando aplicável, calendário, passagem do tempo, agricultura, fertilidade do solo, animais e domesticação.

### Tecnologia primitiva

Coleta de pedras e gravetos, lascamento de pedras (knapping), ferramentas primitivas, fogueiras, cerâmica, moldes, fornos primitivos, carvão vegetal, fundição, forjamento, bigornas, soldagem, ligas, ferro, aço, suportes e desabamentos.

## 9. Fase 4 — GregTech

Desenvolva as mecânicas industriais nativas necessárias à progressão.

### Energia

Energia industrial, tensão, amperagem, cabos, perdas de transmissão, transformadores, baterias, geradores, sobrecarga, proteções elétricas e níveis tecnológicos. Investigue os níveis efetivos, incluindo ULV, LV, MV, HV, EV, IV, LuV, ZPM, UV e demais tiers presentes.

### Máquinas

Maceradores, compressores, extratores, centrífugas, eletrolisadores, misturadores, cortadores, tornos, montadoras, fornos elétricos, reatores químicos, circuit assemblers, máquinas a vapor, multiblocos, linhas de montagem e demais máquinas necessárias.

### Processamento industrial

Cadeias de processamento de minérios, química industrial, separação de materiais, produção de componentes e circuitos, combustíveis, fluidos, gases, tubulações, filtros, automação, overclocking e processamento paralelo.

Use as receitas e configurações reais do TerraFirmaGreg. Verifique as alterações em relação ao GregTech padrão.

## 10. Fase 5 — Create, Greate e sistemas complementares

Investigue e implemente de acordo com a progressão verificada.

- Energia cinética, rotação, engrenagens, eixos, correias, transmissão, torque, capacidade e processamento mecânico.
- Integração de máquinas mecânicas e elétricas, redes de armazenamento digital, autocrafting e logística.
- Exploração espacial, dimensões adicionais e transporte.
- Visualização de receitas, interfaces de máquinas, livro de conhecimentos e missões.

Priorize dependências essenciais antes de funcionalidades cosméticas.

## 11. Fase 6 — Progressão completa

Modele a árvore real de dependências entre materiais, ferramentas, máquinas, receitas, recursos naturais, energia, tecnologias, missões, dimensões e objetivos finais.

Crie verificações automáticas para identificar receitas impossíveis ou ausentes, ciclos sem ponto de entrada, materiais inacessíveis, bloqueios, duplicação de itens, geração indevida de energia, inconsistências entre máquinas, erros exploráveis de processamento e etapas puladas indevidamente.

O objetivo é permitir uma campanha completa desde o início da sobrevivência até o último estágio tecnológico disponível no pacote de referência.

## 12. Otimização e desempenho

Investigue estruturas de dados eficientes, localidade de cache, processamento em lotes, controle de alocações, paralelismo seguro, atualizações por evento, carregamento sob demanda, marcação de estados alterados, cache de receitas, indexação de materiais, simulação de redes, processamento eficiente de chunks, suspensão de máquinas inativas quando semanticamente correta e serialização eficiente.

Evite cálculos redundantes a cada tick, varreduras de todas as máquinas do mundo a cada atualização, alocações e clonagens excessivas, locks globais, threads sem controle e unsafe Rust sem justificativa. Preserve a fidelidade da simulação nas medições.

### Benchmarks

Compare Java e Rust com cenários equivalentes. Meça FPS médio, 1% low, tempo de inicialização, consumo de RAM, uso de CPU, geração de chunks, TPS, MSPT, carregamento de mundos, memória em sessões prolongadas e desempenho de redes industriais.

Progrida de 100 para 1.000, 10.000 e, se viável, 100.000 máquinas. Interrompa a ampliação antes de comprometer a estabilidade do computador. Registre diferenças de funcionalidades, hardware, distância de renderização, carga da simulação e condições de teste.

## 13. Testes e qualidade

Utilize conforme aplicável:

- `cargo check`, `cargo build`, `cargo test`, `cargo fmt --check` e `cargo clippy`.
- Testes de integração, regressão, propriedades, persistência, multiplayer e compatibilidade.
- Benchmarks e profiling.

Crie testes comparativos com a implementação Java original quando possível. Confira se uma quantidade de minério gera os produtos esperados, se ligas respeitam as proporções, se as máquinas consomem a energia prevista, se a temperatura segue a referência, se salvar e carregar preservam os dados e se redes industriais conservam materiais e energia. Verifique a integração dentro do jogo separadamente dos testes unitários.

## 14. Utilização de múltiplos agentes

Quando o ambiente permitir e o trabalho for divisível, utilize subagentes especializados em paralelo. Coordene as entregas e revise as integrações.

| Frente | Responsabilidade |
| --- | --- |
| 1 · Arquitetura | Workspace, contratos entre módulos e decisões técnicas |
| 2 · Horizon | API, integração e limitações do motor |
| 3 · Análise do modpack | Inventário, dependências, configurações e licenças |
| 4 · TerraFirmaCraft | Sobrevivência, geologia, agricultura e metalurgia |
| 5 · GregTech | Máquinas, energia, fluidos e indústria |
| 6 · Conversão | Ferramentas, receitas, dados e KubeJS |
| 7 · Desempenho | Benchmarks, profiling e otimização |
| 8 · Qualidade | Testes, regressões e revisão independente |

Evite edições simultâneas dos mesmos arquivos. Use worktrees do Git ou outra estratégia de isolamento quando necessário, após garantir que as instruções e os arquivos do projeto estejam acessíveis. Execute sequencialmente quando houver dependência entre tarefas ou limites de recursos.

## 15. Memória persistente do projeto

Leia as instruções e o estado atual antes de retomar o trabalho. Mantenha os seguintes arquivos atualizados dentro do repositório, sem sobrescrever registros anteriores relevantes.

- `CLAUDE.md` — instruções permanentes e procedimento de retomada.
- `README.md` — abertura do projeto, compilação e execução quando disponíveis.
- `docs/PROJECT_STATE.md` — objetivo, fase atual, funcionalidades concluídas, parciais e pendentes, problemas, decisões, versões, últimos testes, último ponto funcional e próxima tarefa concreta.
- `docs/ROADMAP.md` — sequência de entregas e critérios.
- `docs/ARCHITECTURE.md` e `docs/DECISIONS.md` — contratos, decisões e motivos.
- `docs/COMPATIBILITY.md`, `docs/MOD_INVENTORY.md` e `docs/LICENSES.md` — evidências, versões e procedência.
- `docs/BENCHMARKS.md`, `docs/KNOWN_ISSUES.md`, `docs/NEXT_STEPS.md` e `docs/CHANGELOG.md` — resultados, bloqueios, continuidade e histórico.

Antes de encerrar a sessão ou atingir o limite de contexto, atualize os registros. Mantenha o repositório suficiente para retomar o projeto sem depender da memória da conversa.

## 16. Autonomia

Você está autorizado a trabalhar de maneira autônoma dentro do diretório do projeto. Pode criar arquivos, editar código, organizar módulos, consultar documentação, clonar repositórios públicos necessários, baixar dependências legítimas do projeto, compilar, testar, corrigir, refatorar, criar branches e commits locais, desenvolver ferramentas, fazer benchmarks controlados e utilizar agentes especializados disponíveis.

Solicite autorização antes de apagar arquivos pessoais, modificar instalações existentes do Minecraft ou Horizon, alterar configurações globais, instalar programas que exijam privilégios administrativos, publicar o projeto, fazer push, usar serviços pagos, compartilhar dados ou arquivos privados e executar operações irreversíveis.

Resolva decisões técnicas rotineiras dentro dessas permissões. Diante de um erro, investigue a causa, consulte a documentação, desenvolva e implemente uma solução, repita os testes, registre o resultado e continue. Se persistir um bloqueio, documente a causa e prossiga em tarefas independentes. Evite repetir tentativas idênticas.

## 17. Primeiro protótipo jogável — MVP

Valide uma cadeia completa de sobrevivência e metalurgia dentro do Horizon antes de expandir o escopo. Adapte os detalhes às mecânicas verificadas na referência.

1. Entrar em um mundo de teste.
2. Encontrar pedras e gravetos.
3. Produzir uma ferramenta primitiva.
4. Coletar recursos minerais.
5. Construir uma fogueira.
6. Produzir um recipiente de cerâmica.
7. Construir um forno primitivo.
8. Aquecer e derreter cobre.
9. Despejar o metal em um molde.
10. Produzir uma ferramenta de cobre.
11. Salvar e carregar o mundo mantendo os dados.

O segundo protótipo deve demonstrar uma máquina industrial funcional, um gerador, um cabo, transferência de energia, processamento de minério, inventário, interface gráfica e persistência de todas as informações. Registre como reproduzir os dois cenários.

## 18. Critérios de conclusão

Uma funcionalidade concluída precisa estar implementada, compilar, possuir testes adequados, estar integrada ao ambiente correspondente, ter validação em execução quando aplicável e documentação suficiente. Corrija regressões que impeçam seu uso e registre diferenças em relação à referência.

Use os estados abaixo.

- ⬜ Não iniciado
- 🔍 Em investigação
- 🟡 Em desenvolvimento
- 🔵 Implementado, aguardando validação
- 🟢 Funcional e testado
- 🟠 Parcialmente funcional
- 🔴 Bloqueado
- ⚫ Dispensável ou fora do escopo

## 19. Relatórios de progresso

Ao concluir cada etapa relevante, apresente em português o que foi realizado, arquivos criados e modificados, funcionalidades que funcionam, testes executados e resultados, problemas encontrados, limitações técnicas e próximos passos.

Inclua uma tabela por módulo. Diferencie código escrito, compilado, testado, integrado ao Horizon e validado dentro do jogo. Não use porcentagens arbitrárias.

## 20. Ordem de execução imediata

Ao receber o pedido de início no Claude Code, execute as tarefas. Entregue evidências e implementação progressiva.

1. Inspecione o ambiente de desenvolvimento.
2. Identifique esta pasta como diretório isolado do projeto. Evite criar outro projeto dentro dela.
3. Localize e estude a documentação atual do Horizon.
4. Analise seu repositório oficial.
5. Analise o repositório oficial do TerraFirmaGreg.
6. Identifique as versões de referência.
7. Faça o inventário das dependências.
8. Verifique as licenças.
9. Investigue as ferramentas de importação existentes.
10. Gere a primeira matriz de compatibilidade.
11. Identifique os maiores bloqueios técnicos.
12. Atualize a documentação persistente já preparada.
13. Configure o ambiente Rust local do projeto dentro das permissões concedidas.
14. Crie o menor mod nativo funcional possível para o Horizon.
15. Compile e teste esse mod.
16. Valide o registro de um item ou bloco personalizado com comportamento próprio.
17. Inicie o desenvolvimento do primeiro protótipo de metalurgia se houver condições técnicas.

Quando uma etapa estiver bloqueada, avance nas demais tarefas independentes. Continue enquanto houver trabalho autorizado e tecnicamente possível dentro da sessão, sem aguardar confirmação entre decisões rotineiras.

O objetivo final é construir uma versão nativa, jogável, modular e otimizada do TerraFirmaGreg para o ecossistema Horizon em Rust. Comece pela auditoria técnica e avance para a implementação conforme as evidências de viabilidade.
