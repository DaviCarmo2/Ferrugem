#!/usr/bin/env node
// Gera docs/MOD_INVENTORY.md e o bloco gerado de docs/LICENSES.md. Sem dependências externas.
//
//   node tools/inventory/build-inventory.mjs                    regenera os documentos (sem rede)
//   node tools/inventory/build-inventory.mjs --atualizar-cache  refaz antes o cache de licenças (rede)
//
// Entradas em .cache/ (fora do Git). Nada do pack é executado: tudo é lido como texto.
//   reference/tfg-0.13.21/pakku-lock.json, pakku.json   arquivos da tag, via raw.githubusercontent.com
//   reference/tfg-0.13.21/files/                         scripts, dados e configs da tag, conferidos por hash git
//   reference/tfg-0.13.21/tree-{tag,dev}.txt             `git ls-tree -r` da tag e do dev; diff-tag-dev.txt
//   reference/tfg-core-0.9.38/                           ServerConfig.java, mods.toml e árvore do Core
//   reference/modrinth-by-id.json, modrinth-by-slug.json, jar-metadata.json   licenças (--atualizar-cache)
//   src/horizon, src/horizon-mods                        clones do motor e do registro de mods
import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const REF = path.join(ROOT, '.cache/reference');
const TAG_DIR = path.join(REF, 'tfg-0.13.21');
const FILES = path.join(TAG_DIR, 'files');
const CORE = path.join(REF, 'tfg-core-0.9.38');
const SRC = path.join(ROOT, '.cache/src');
const TAG = '0.13.21';
const TAG_COMMIT = '151dec3267870115da2d5fd0356741b88f9e2dac';
const DEV_COMMIT = '61f5a474002f8b1d797d8b82d40a705049233054';
const UA = { 'User-Agent': 'inventory-script/1.0' };

const txt = f => fs.readFileSync(f, 'utf8').replace(/\r\n/g, '\n');
const json = f => JSON.parse(txt(f));
const slugOf = p => p.slug.curseforge || p.slug.modrinth;
const count = (a, f) => a.reduce((m, x) => { const k = f(x); m[k] = (m[k] || 0) + 1; return m; }, {});
const byCount = o => Object.entries(o).sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1));
const n = x => String(x).replace(/\B(?=(\d{3})+(?!\d))/g, '.');
const cell = s => String(s).replace(/\|/g, '\\|').replace(/\s*\n\s*/g, ' ');
const row = c => `| ${c.map(cell).join(' | ')} |`;
const table = (head, rows) => [row(head), row(head.map(() => '---')), ...rows.map(row)].join('\n');

const lock = json(path.join(TAG_DIR, 'pakku-lock.json'));

// ---------------------------------------------------------------- cache de licenças (rede, opcional)
async function modrinth(ids) {
  const r = await fetch('https://api.modrinth.com/v2/projects?ids=' + encodeURIComponent(JSON.stringify(ids)), { headers: UA });
  if (!r.ok) throw new Error('Modrinth HTTP ' + r.status);
  const o = {};
  for (const p of await r.json()) {
    const { id, slug, title, license, client_side, server_side, source_url, issues_url, project_type, description, categories } = p;
    o[id] = { slug, title, license, client_side, server_side, source_url, issues_url, project_type, description, categories };
  }
  return o;
}
// Lê só o texto de metadados de um zip/JAR por HTTP Range. Não baixa o arquivo inteiro nem o executa.
async function zipMeta(url0) {
  const h = await fetch(url0, { method: 'HEAD', headers: UA });
  if (!h.ok) throw new Error('HEAD ' + h.status);
  const size = Number(h.headers.get('content-length'));
  const rng = async (a, b) => {
    const r = await fetch(h.url, { headers: { ...UA, Range: `bytes=${a}-${b}` } });
    if (r.status !== 206) throw new Error('Range HTTP ' + r.status);
    return Buffer.from(await r.arrayBuffer());
  };
  const start = Math.max(0, size - 65536);
  const tail = await rng(start, size - 1);
  const e = tail.lastIndexOf(Buffer.from([0x50, 0x4b, 5, 6]));
  if (e < 0) throw new Error('zip sem diretório central');
  const len = tail.readUInt32LE(e + 12), off = tail.readUInt32LE(e + 16);
  const cd = off >= start ? tail.subarray(off - start, off - start + len) : await rng(off, off + len - 1);
  const files = {};
  for (let p = 0; p < cd.length && cd.readUInt32LE(p) === 0x02014b50;) {
    const method = cd.readUInt16LE(p + 10), cs = cd.readUInt32LE(p + 20), nl = cd.readUInt16LE(p + 28);
    const name = cd.toString('utf8', p + 46, p + 46 + nl), lo = cd.readUInt32LE(p + 42);
    p += 46 + nl + cd.readUInt16LE(p + 30) + cd.readUInt16LE(p + 32);
    if (cs > 60000 || !/^(META-INF\/mods\.toml|pack\.mcmeta|(META-INF\/)?[^/]*(licen[sc]e|copying)[^/]*)$/i.test(name)) continue;
    const b = await rng(lo, Math.min(size - 1, lo + 30 + nl + 600 + cs));
    const s = 30 + b.readUInt16LE(26) + b.readUInt16LE(28);
    files[name] = (method === 8 ? zlib.inflateRawSync(b.subarray(s, s + cs)) : b.subarray(s, s + cs)).toString('utf8');
  }
  return { files };
}
async function refreshCache() {
  const save = (f, o) => fs.writeFileSync(path.join(REF, f), JSON.stringify(o, null, 1));
  const byId = await modrinth([...new Set(lock.projects.map(p => p.id.modrinth).filter(Boolean))]);
  save('modrinth-by-id.json', byId);
  const cf = lock.projects.filter(p => !byId[p.id.modrinth]);
  save('modrinth-by-slug.json', await modrinth(cf.map(slugOf)));
  const meta = {}, queue = [...cf];
  await Promise.all(Array.from({ length: 4 }, async () => {
    for (let p; (p = queue.shift());) {
      const f = p.files.find(x => x.type === 'curseforge') || p.files[0];
      // Autor desativou a distribuição por terceiros: não toca no arquivo.
      if (p.redistributable === false) { meta[slugOf(p)] = { skipped: 'redistributable=false' }; continue; }
      for (let t = 1; t <= 2; t++) {
        try { meta[slugOf(p)] = { file: f.file_name, ...(await zipMeta(f.url)) }; break; }
        catch (e) { meta[slugOf(p)] = { file: f.file_name, error: `${e.message} ${e.cause?.code || ''}`.trim() }; }
      }
    }
  }));
  save('jar-metadata.json', Object.fromEntries(Object.entries(meta).sort((a, b) => (a[0] < b[0] ? -1 : 1))));
}

// ---------------------------------------------------------------- julgamento humano (preliminar)
// slug ; classe ; prioridade ; função ; porte de terceiros no registro do Horizon (opcional)
const CORE_ORDER = `terrafirmagreg-core gregtechceu-modern create greate kubejs kubejs-tfc kubejs-create ldlib ftb-quests-forge ae2-uelm
ad-astra firmalife beneath arborfirmacraft createaddition create-steam-n-rails vintage-improvenents-ssw-edition firmaciv alekiships
roads-and-roofs-tfc tfc-hot-or-not water-flasks tfc-casting-with-channels gregtech-modern-utilities deafission cc-tweaked`.split(/\s+/);
const CURATED = `
terrafirmagreg-core;C;P0;Mod próprio do pack: integra TFC e GregTech, traz planetas, worldgen novo, multiblocos e mixins em dezenas de mods. O mesmo JAR embute o fork do TFC, o TFG Ambiental e o TFG Textile
gregtechceu-modern;C;P1;Base industrial: materiais, veios de minério, máquinas por voltagem (EU), multiblocos, cabos, tubos e covers;gtceu
create;E;P1;Rede cinética (RPM e estresse), processamento mecânico, logística, contraptions e trens. As contraptions podem exigir extensão do motor;create_rs create_reborn
greate;C;P1;Funde Create e GregTech: componentes cinéticos por nível de voltagem e receitas GT em máquinas Create
kubejs;C;P0;Motor de scripts JS que define itens, blocos, receitas, tags e eventos do pack. Sem JS no Horizon, o conteúdo dos scripts precisa virar dados ou Rust
kubejs-tfc;C;P0;Expõe ao KubeJS receitas, dados, clima e registros do TFC. Define o vocabulário que o conversor de scripts precisa cobrir
kubejs-create;C;P1;Expõe ao KubeJS os tipos de receita do Create. Mesmo papel no conversor
ldlib;C;P1;Biblioteca de GUIs modulares, renderização e sincronização usada pelo GregTech. Reimplementar só o que as máquinas exigirem
ftb-quests-forge;C;P2;Livro de missões que conduz a progressão. As missões são dados do pack, mas o mod em si é ARR
ae2-uelm;C;P2;Fork do Applied Energistics 2 mantido para 1.20.1: rede ME, armazenamento digital e autofabricação;ae2_horizon
ad-astra;C;P2;Foguetes, planetas, oxigênio, gravidade e estações espaciais
firmalife;C;P1;Addon TFC de culinária e agricultura: fornos, queijos, estufas, conservação
beneath;C;P2;Addon TFC que refaz o Nether com rochas, minérios e agricultura próprios
arborfirmacraft;C;P1;Addon TFC com novas árvores, madeiras e extração de seiva
createaddition;C;P1;Ponte entre rotação do Create e eletricidade: motor, alternador, laminador;createaddition
create-steam-n-rails;E;P3;Amplia ferrovias e vapor do Create. Depende das contraptions de trem
vintage-improvenents-ssw-edition;C;P1;Máquinas Create extras: prensa de curvar, centrífuga, vácuo, laminador
firmaciv;C;P2;Navegação para TFC: canoas, chalupas, construção de barcos no mundo
alekiships;C;P2;Base dos barcos do FirmaCiv: construção no mundo e vela simulada
roads-and-roofs-tfc;C;P3;Estradas e telhados para TFC
tfc-hot-or-not;C;P0;Itens quentes ferem o jogador e exigem luvas ou pinças
water-flasks;C;P1;Cantis de couro e ferro para a sede do TFC
tfc-casting-with-channels;C;P1;Canais e moldes para fundição direta do cadinho
gregtech-modern-utilities;C;P2;Extras de GregTech: multiblocos, conversores e qualidade de vida
deafission;C;P2;Reator de fissão multibloco para GregTech
cc-tweaked;C;P3;Computadores, turtles e periféricos programáveis em Lua;computercraft
aaa-particles;E;P3;Carrega efeitos de partículas Effekseer
ae2-import-export-card;C;P3;Cartões de importação e exportação para terminais sem fio AE2
ae2-network-analyser;C;P3;Ferramenta que inspeciona a rede AE2
ae2wtlib-uelm;C;P3;Terminais AE2 sem fio
ai-improvements;D;–;Otimiza a IA vanilla
accurate-tfg-create-machines;B;P3;Pacote de recursos que muda o visual de máquinas Create e TFG
adaptive-performance-tweaks-core;D;–;Biblioteca do conjunto de ajustes de desempenho do servidor
adaptive-performance-tweaks-gamerules;D;–;Ajusta gamerules conforme a carga
adaptive-performance-tweaks-items;D;–;Agrupa e limpa itens caídos
adaptive-performance-tweaks-player;D;–;Protege o jogador ao entrar e ajusta carga por jogador
additional-placements;C;P3;Lajes e escadas em posições verticais
advanced-core-info;D;–;Biblioteca do Advanced Loot Info
advanced-loot-info;C;P3;Mostra tabelas de loot e trocas no visualizador de receitas
advanced-peripherals;C;P3;Periféricos extras para CC: Tweaked
macaws-for-terrafirmacraft;B;P3;Portas, pontes, telhados e móveis Macaw em madeiras e rochas do TFC
alltheleaks;D;–;Corrige vazamentos de memória do Forge e de mods
almanac-lib;D;–;Biblioteca do Let Me Despawn
ambientsounds;C;P3;Sons de ambiente por bioma e hora;ambientsounds
architectury-api;D;–;Abstração Forge/Fabric
armor-quick-swap;C;P3;Troca de armadura com um clique
astikor-carts-tfc;C;P2;Carroças do Astikor em madeiras do TFC
astikor-carts-redux;C;P2;Carroças e arados puxados por animais
attributefix;D;–;Remove limites dos atributos vanilla
baguettelib;D;–;Biblioteca de eventos de morte e inventário
balm;D;–;Abstração multi-loader
barrels-2012;C;P3;Barris, bigornas e vasos do TFC levados nas costas
belroft-motor-company-iv-mts;F;P3;Pacote de veículos para Immersive Vehicles
betterp2p;C;P3;Gerencia túneis P2P do AE2
better-ping-display;D;–;Ping numérico na lista de jogadores;betterpingdisplay
block-runner;C;P3;Velocidade maior sobre blocos de caminho;blockrunner
blur-forge;D;–;Desfoque atrás de menus
bookshelf;D;–;Biblioteca de uso geral
botarium;D;–;Abstração de itens, fluidos e energia usada pelo Ad Astra
building-gadgets;C;P3;Ferramentas de construção em massa;buildinggadgets2
cc-utf-8-compat;C;P3;Texto UTF-8 no CC: Tweaked
carpeted-stairs;C;P3;Carpetes sobre escadas e lajes
carry-on;C;P3;Carrega blocos com inventário e animais;carryon
chalk;C;P3;Marcas de giz no mundo
chat-heads;D;–;Rosto do autor no chat;chat_heads
cherished-worlds;D;–;Favoritos na lista de mundos
chunky-pregenerator-forge;D;–;Pré-geração de chunks. O Horizon tem ferramenta própria (docs/pregeneration.md)
client-tweaks;D;–;Pequenos ajustes de cliente
cloth-config;D;–;Biblioteca de telas de configuração
colorwheel;D;–;Compatibiliza Flywheel com shaders Iris
comforts;C;P3;Sacos de dormir e redes;comforts
complementary-unbound;G;P3;Shader pack. Falta testar no formato aceito pelo Horizon
computercraft-greg-flavored;B;P3;Texturas de computadores no estilo GregTech
configuration;D;–;Biblioteca de configuração
construction-wand;C;P3;Varinha que estende superfícies de blocos
controlling;D;–;Busca em atalhos de teclado;controlling
corpse;C;P2;Corpo com os itens após a morte
corpse-x-curios-api-compat;C;P3;Recoloca itens Curios ao recuperar o corpo
cosmetic-armor-reworked;C;P3;Armadura cosmética sobre a funcional
cosy-critters;C;P3;Pássaros e insetos de ambientação no cliente
craftpresence;D;–;Status no Discord. O Horizon tem crate própria (horizon-discord)
crafting-station-improved;C;P2;Bancada que mantém itens e usa baús vizinhos
crafting-tweaks;C;P3;Atalhos para girar, equilibrar e limpar a grade
crash-assistant;D;–;Janela de diagnóstico após falhas do Java
crashexploitfixer;D;–;Fecha falhas do servidor Java
create-deco;C;P3;Decoração industrial no estilo Create;createdeco
create-horse-power;C;P1;Animais geram rotação para o Create
create-picky-waterwheels;C;P1;Rodas d'água exigem rio, volume e bioma adequados
create-repair;D;–;Correções retroativas para o Create 6 em 1.20.1
create-stock-bridge;C;P3;Liga o estoque do Create à rede AE2
create-automotives;F;P3;Aviões e carros a vapor para Create
create-connected;C;P2;Blocos de qualidade de vida para Create: embreagens, pinos, correntes;createconnected
copycats;C;P3;Blocos que imitam a aparência de outros
create-fluidlogistic;C;P2;Fluidos na logística de pacotes do Create
hypertubes;C;P3;Tubos de transporte de jogadores;create_hypertube
create-steam-powered;C;P1;Motores e caldeiras a vapor para Create
create-threaded-trains;D;–;Move o cálculo de trens para outra thread
creativecore;D;–;Biblioteca da CreativeMD
cubes-without-borders;D;–;Tela cheia sem borda
cucumber;D;–;Biblioteca de uso geral
curios;C;P2;API de espaços de acessórios. Equivale a trinkets no Horizon;trinkets
cut-through;C;P3;Golpes atravessam capim e plantas
decay-2012;C;P2;Apodrecimento de alimentos com itens decompostos e adubo para TFC
default-options;D;–;Distribui opções padrão do cliente
desert-behemoths-sandworms-fix;C;P3;Vermes de areia gigantes, usados em Marte
detected-setblock-be-gone;D;–;Silencia avisos de geração do Java
digger-helmet;C;P3;Capacete de minerador com luz
domum-ornamentum;C;P3;Blocos ornamentais combináveis em dezenas de materiais
drippy-loading-screen;D;–;Tela de carregamento personalizada
emi;C;P2;Visualizador de itens e receitas. O Horizon tem jei_recipes e portes do JEI, mas faltam as receitas do pack;jei_horizon jei_hzn
embeddium;D;–;Renderizador otimizado (Sodium para Forge)
enderman-overhaul;F;P3;Variantes de enderman com arte própria
enhancedvisuals;C;P3;Efeitos visuais de dano e ambiente;enhancedvisuals
entityculling;D;–;Descarte de entidades fora da vista
etched;C;P3;Discos de música graváveis
euphoria-patches;G;P3;Complemento do shader Complementary
every-compat;C;P3;Gera variantes de madeira entre mods em tempo de execução
expanded-ae;C;P3;Funções extras para AE2
exposure;C;P3;Câmera fotográfica com revelação de filme
ex-pattern-provider;C;P3;ExtendedAE: provedores, barramentos e máquinas estendidas
extreme-sound-muffler;D;–;Abafa sons escolhidos;extremesoundmuffler
fps-reducer;D;–;Reduz FPS em inatividade
ftb-backups-2;D;–;Backups do mundo. Função de operação do servidor
ftb-chunks-forge;C;P3;Posse e proteção de chunks com mapa
ftbxaerocompat;D;–;Mostra chunks do FTB no mapa Xaero
ftb-essentials;C;P3;Comandos de servidor: home, tpa, kits
ftb-filter-system;C;P3;Filtros de itens configuráveis usados nas missões
ftb-library-forge;D;–;Biblioteca dos mods FTB
ftb-ranks-forge;D;–;Cargos e permissões. O registro tem alternativa oficial (permissions)
ftb-teams-forge;C;P2;Equipes, base do progresso compartilhado das missões
ftb-xmod-compat;C;P3;Integrações entre mods FTB, KubeJS e JEI
fancymenu;D;–;Menus personalizados
fast-ip-ping;D;–;Evita DNS reverso ao conectar
fastsuite;D;–;Busca de receitas otimizada
fastworkbench;D;–;Bancada otimizada
ferritecore;D;–;Reduz memória de estados e modelos
firmacivplus;C;P3;Integra FirmaCiv com outros addons TFC
flickerfix;D;–;Remove a oscilação da visão noturna
fowlplay;C;P3;Aves com comportamento e sons
framedblocks;C;P3;Blocos com moldura que recebem camuflagem;framedblocks
fullstack-watchdog;D;–;Diagnóstico de travamento do servidor Java
fzzy-config;D;–;Biblioteca de configuração
geckolib;D;–;Animação de modelos. Atender conforme a necessidade de cada mob
glodium;D;–;Biblioteca do ExtendedAE
goprone;C;P3;Atalho para deitar
grappling-hook-mod-reforged;C;P3;Gancho de escalada com motor e upgrades
gregpacks;C;P2;Mochilas modulares do pack, com sucessão planejada das Sophisticated Backpacks
gregtech-cables;C;P3;Cabos suspensos para GregTech
gregtech-molecule-drawings;C;P3;Desenha moléculas nas dicas de itens químicos
gtceu-terminals;C;P2;Terminais que constroem e atualizam multiblocos GregTech
guideme;D;–;Leitor de guias do AE2. Atender por um leitor de guias comum
hang-glider;C;P3;Asa-delta;gliders
horses-can-swim;C;P3;Cavalos nadam montados
i-3-tfc-hardcore-resource-pack;B;P3;Corações de hardcore para o HUD do TFC
ihearttfc;C;P3;Substitui o HUD de vida, fome e sede do TFC
icon-xaeros;D;–;Ícones para o mapa Xaero
immediatelyfast;D;–;Otimiza renderização imediata
immersive-aircraft;C;P3;Aeronaves rústicas. O pack está trocando por Immersive Vehicles
immersive-optimization;D;–;Agenda ticks de entidades
minecraft-transport-simulator;F;P3;Immersive Vehicles: motor de veículos com física e pacotes próprios
transport-simulator-official-vehicle-set;F;P3;Pacote oficial de veículos para Immersive Vehicles
inventory-hud-forge;D;–;Inventário e armadura no HUD;inventory_hud_next
inventory-profiles-next;D;–;Ordenação e bloqueio de espaços;inventoryprofilesnext
iris-search;D;–;Busca nas opções de shader
iris-shader-folder;D;–;Organiza a pasta de shaders
itemphysic-guns;D;–;Corrige armas 3D com ItemPhysic
itemphysic-lite;D;–;Itens caídos deitam no chão
jade-addons;C;P3;Suporte do Jade a outros mods
jade;C;P2;Informações do bloco ou entidade sob a mira;jade_port jade_horizon
jellies;C;P3;Águas-vivas para os oceanos do pack
joy-of-painting;C;P3;Pintura em telas com paleta
konkrete;D;–;Biblioteca do FancyMenu
kotlin-for-forge;D;–;Suporte à linguagem Kotlin
krypton-fnp;D;–;Otimiza a rede
let-me-despawn;D;–;Permite sumir mobs que pegaram itens;let_me_despawn
lithostitched;B;P1;Modificadores de worldgen por dados. O importador do Horizon tem módulo com esse nome (lithostitched.rs)
lmft;D;–;Evita que uma entrada ruim invalide a tag inteira
lodestone;D;–;Biblioteca de efeitos visuais
lootjs;C;P1;API de alteração de loot por script. As regras do pack precisam virar dados
lootr;C;P3;Loot individual por jogador;lootr
merequester;C;P3;Mantém estoques por encomenda na rede AE2
mega-cells;C;P3;Células e unidades de fabricação maiores para AE2
man-of-many-planes;C;P3;Aeronaves extras para Immersive Aircraft
matter-manipulator-reborn;C;P3;Construção e cópia de estruturas ligadas ao AE2
measurements;C;P3;Trena para medir distâncias;measurements
melody;D;–;Música de fundo para FancyMenu
mixin-in-heaven;D;–;Corrige memória dos Mixins
modern-create-steam-powered;B;P3;Texturas do Create Steam Powered
modernfix;D;–;Otimização geral e correções do Java
modernmarkings;B;P3;Marcações industriais de piso
selene;D;–;Moonlight: biblioteca de dados dinâmicos
more-red;C;P2;Fios de redstone, portas lógicas e cabos em feixe;morered
more-red-x-cc-tweaked-compat;C;P3;Liga cabos do More Red a computadores
mouse-tweaks;D;–;Arrastar itens com o mouse;mouse_tweaks
my-server-is-compatible;D;–;Oculta o aviso de servidor incompatível do Forge
nan-health-fixer;D;–;Corrige vida com valor inválido
new-animals-for-terrafirmacraft;B;P3;Texturas de animais do TFC
not-enough-animations;D;–;Animações de primeira pessoa em terceira pessoa
notenoughrecipebook;D;–;Remove o livro de receitas vanilla
oculus;D;–;Carregador de shaders (Iris para Forge)
packet-fixer;D;–;Amplia limites de pacotes e NBT
pandas-falling-trees;C;P3;Animação de queda de árvores;fallingtrees
pandalib;D;–;Biblioteca do Panda's Falling Trees
particle-core;D;–;Otimiza partículas
particular-reforged;C;P3;Partículas de ambiente
patchouli;C;P2;Livros-guia por dados. Base do Field Guide do TFC
phoenixs-chromatic-colors;C;P3;Códigos de cor e efeitos de texto
pick-up-notifier;D;–;Avisos de itens coletados;pickupnotifier_port
placebo;D;–;Biblioteca de Shadows of Fire
player-real-zero-gravity;E;P3;Gravidade zero com rotação livre do jogador
playerrevive;C;P3;Reanima jogadores caídos
polylib;D;–;Biblioteca da CreeperHost
ponder-kjs;C;P3;Cenas Ponder do Create criadas por script
primitive-creatures;C;P3;Criaturas primitivas inspiradas no TFC antigo
probejs;D;–;Autocompletar para quem escreve scripts. Não é exportado no pack
puzzles-lib;D;–;Abstração multi-loader
radium-reforged;D;–;Otimiza a simulação (Lithium para Forge)
realm-rpg-fallen-adventurers;F;P3;Esqueletos com tesouros espalhados pelo mundo
reliable-emi;D;–;Ajustes do EMI
reliable-recipes;C;P1;Altera receitas e tags por JSON. As regras do pack precisam ser aplicadas na conversão
reliable-remover;C;P1;Remove itens por JSON. As regras do pack precisam ser aplicadas na conversão
resourceful-config;D;–;Biblioteca de configuração
resourceful-lib;D;–;Biblioteca da Team Resourceful
rhino;D;–;Interpretador JavaScript do KubeJS
sacks-n-such;C;P2;Sacos e mochilas primitivas para TFC
saturn;D;–;Otimiza memória
searchables;D;–;Biblioteca de busca
seasonhud;C;P3;Mostra a estação do ano no HUD
shatterbyte-lib;D;–;Biblioteca da OctoStudios
showcaser;D;–;Compartilha itens e receitas no chat
simple-voice-chat;D;–;Voz por proximidade;voice_chat
simply-light;B;P3;Lâmpadas e painéis simples;simplylight
simply-stacked-dimensions;C;P2;Passagem entre dimensões por altura, definida em dados
smartbrainlib;D;–;Biblioteca de IA de mobs
smooth-boot-reloaded;D;–;Escalonamento de threads na inicialização
magnesium-extras;D;–;Opções extras do Sodium/Embeddium
dynamiclights-reforged;D;–;Luz dinâmica de itens na mão;dynamic_light
sodium-options-api;D;–;API de opções do Sodium
sophisticated-backpacks;F;P3;Mochilas com upgrades. O pack planeja trocar por GregPacks;sophisticatedcore
sophisticated-core;D;–;Biblioteca das mochilas Sophisticated
soulbinding;C;P3;Itens que não se perdem na morte
sound-physics-remastered;D;–;Reverberação e oclusão de som;sound_physics_remastered
species;F;P3;Mobs fictícios com funções próprias
splice;D;–;Une arquivos de idioma fragmentados do pack
strut-your-stuff;C;P3;Vigas entre dois pontos, com biblioteca para outros mods
supermartijn642s-config-lib;D;–;Biblioteca de configuração
tfc-aged-alcohol;C;P3;Bebidas envelhecidas com efeitos para TFC
tfc-ambiental-refreshed;F;P3;Texturas do TFC Ambiental
tfc-anvil-helper-patched;B;P2;Guia visual na interface da bigorna do TFC
tfc-better-blast-furnace;C;P1;Isolamento compacto do alto-forno do TFC
tfc-canes;C;P3;Bengalas para TFC
tfc-grooming-station;C;P3;Estações que domesticam animais do TFC
tfc-lunch-box;C;P2;Lancheira que conserva alimentos do TFC
tfc-punishment-for-death;C;P2;Penalidades de fome e sede após a morte
tfc-ruins;B;P3;Pequenas ruínas geradas no mundo do TFC
tfc-support-indicator;C;P3;Mostra no Jade se o bloco tem sustentação
tfc-tumbleweed;C;P3;Integra Tumbleweed ao TFC
tfc-vessel-tooltip;C;P1;Prévia da liga dentro do vaso do TFC
tfc-weld-button;C;P1;Botão de solda na bigorna do TFC
tfc-ruined-world;B;P3;Estruturas em ruínas para o mundo do TFC
tfcgenviewer;C;P3;Prévia do mundo TFC antes da criação
tacz-ammo-query;C;P3;Mostra no JEI as armas de cada munição
tacz-js;C;P3;Integra TaCZ ao KubeJS
tacz-tweaks;C;P3;Ajustes de jogabilidade para TaCZ
terrafirmagreg-shaders;G;P3;Variante do shader Complementary mantida pelo pack
tfc-scraping-knives;C;P2;Facas raspadoras para o couro do TFC
timeoutfixes;D;–;Amplia tempos limite de rede
too-fast;D;–;Remove o aviso "moved too quickly";imfast
tmrv;D;–;Roda plugins JEI dentro do EMI
tool-belt;C;P3;Cinto de ferramentas;toolbelt
tumbleweed;C;P3;Plantas rolantes do deserto
u-team-core;D;–;Biblioteca da U-Team
unilib;D;–;Biblioteca do CraftPresence
terrafirmacraft-vexxed-visuals;B;P3;Texturas do TFC mais próximas do vanilla atual
vintage-kubejs;C;P1;Expõe ao KubeJS as receitas do Vintage Improvements
wakes-reforged;C;P3;Esteiras visuais na água
wans-ancient-beasts;F;P3;Animais pré-históricos
xaeros-minimap;D;–;Minimapa. O registro tem alternativa oficial (minimap)
xaeros-world-map;D;–;Mapa do mundo;world_atlas
yeetusexperimentus;D;–;Oculta o aviso de mundo experimental
yacl;D;–;Biblioteca de configuração
arthropocolypse;C;P3;Artrópodes, usados em planetas do pack
tacz-sbw-playerrevive-gun-mod-compitability;D;–;Compatibiliza PlayerRevive com mods de armas
tacz-applied-ammo-box;C;P3;Caixas de munição ligadas à rede AE2
timeless-and-classics-zero;C;P3;Armas de fogo com anexos e pacotes de armas;tacz
libipn;D;–;Biblioteca do Inventory Profiles Next
`.trim().split('\n').reduce((m, l) => {
  const [slug, cls, prio, fn, port, sobra] = l.split(';');
  if (!/^[A-G]$/.test(cls) || !fn || sobra) throw new Error('linha curada inválida: ' + l);
  if (m.has(slug)) throw new Error('slug repetido: ' + slug);
  return m.set(slug, { cls, prio, fn, ports: port ? port.split(' ') : [] });
}, new Map());

// Licenças lidas no LICENSE/README do repositório; prevalecem sobre o campo da loja (ver docs/LICENSES.md).
const VERIFIED = {
  'terrafirmagreg-core': ['LGPL-3.0 (Core); EUPL-1.2 nos arquivos do TFC embutido', 'copyleft fraco'],
  create: ['Código MIT; `assets/` **ARR**', 'mista com ARR'],
  'ad-astra': ['Terrarium v1: código e `data/` MIT; demais recursos **ARR**', 'mista com ARR'],
  'ae2-uelm': ['Upstream AE2: código LGPL-3.0, texturas CC BY-NC-SA 3.0. Licença do fork não verificada', 'mista com NC/ND'],
  'mega-cells': ['Código LGPL-3.0; assets CC BY-NC-SA 3.0', 'mista com NC/ND'],
  arborfirmacraft: ['EUPL-1.2', 'copyleft fraco'],
  ldlib: ['Divergente: arquivo LICENSE GPL-3.0; Modrinth LGPL-3.0', 'copyleft forte'],
  'domum-ornamentum': ['Divergente: arquivo LICENSE GPL-3.0; JAR LGPLv3', 'copyleft forte'],
  'cc-tweaked': ['Por arquivo (REUSE): MPL-2.0, CCPL e CC0-1.0', 'própria/múltipla'],
};
const CORE_EMBEDDED = {
  tfc: ['TerraFirmaCraft (fork do TFG)', 'P0', 'Base de sobrevivência: rochas, clima, calendário, metalurgia, comida, animais, plantas e geração do mundo', 'patchouli, forge', 'EUPL-1.2 (cabeçalho dos arquivos)'],
  tfcambiental: ['TFG Ambiental', 'P1', 'Temperatura do jogador, roupas e abrigo', 'curios, tfc, forge', 'LGPL-3.0 (mods.toml); origem TFC Ambiental a verificar'],
  tfc_textile: ['TFG Textile', 'P1', 'Tecidos e roupas ligados à temperatura', 'tfc, forge', 'LGPL-3.0 (mods.toml); origem a verificar'],
};
const EXTERNAL = {
  'curseforge:302973': 'terrafirmacraft (embutido no Core)', 'modrinth:JaCEZUhg': 'terrafirmacraft (embutido no Core)',
  'curseforge:223794': 'ae2 (atendido por ae2-uelm)', 'modrinth:XxWD5pD3': 'ae2 (atendido por ae2-uelm)',
  'curseforge:282001': 'cc-tweaked', 'modrinth:u6dRKJwZ': 'jei (fora do lock)', 'modrinth:msatPZQ2': 'tumbleweed',
  'modrinth:vBbPDuOs': 'txnilib (fora do lock)', 'curseforge:1104882': 'curseforge:1104882 (fora do lock)',
  'modrinth:UHJfcchT': 'modrinth:UHJfcchT (fora do lock)',
};

// ---------------------------------------------------------------- inventário
const ARR = /all[- ]rights[- ]reserved/i;
function spdx(s) {
  const t = s.trim();
  if (ARR.test(t)) return 'ARR';
  const m = t.replace(/^LicenseRef-/, '');
  if (/^MIT\b/i.test(m)) return 'MIT';
  if (/EUROPEAN-UNION-PUBLIC|^EUPL/i.test(m)) return 'EUPL-1.2';
  if (/^BSD \(3/i.test(m)) return 'BSD-3-Clause';
  if (/^Minecraft Mod Public/i.test(m)) return 'MMPL-1.0.1';
  const g = m.match(/^(?:GNU )?(A?L?GPL)[- ]?v?(\d(?:\.\d)?)(?:-only|-or-later)?$/i);
  if (g) return `${g[1].toUpperCase()}-${g[2].includes('.') ? g[2] : g[2] + '.0'}`;
  return m;
}
function group(id) {
  if (id === 'ARR') return 'ARR';
  if (/^(MIT|BSD|Apache|CC0|CC-BY-\d)/.test(id)) return 'permissiva';
  if (/^(LGPL|MPL|EUPL)/.test(id)) return 'copyleft fraco';
  if (/^(GPL|AGPL|OSL)/.test(id)) return 'copyleft forte';
  if (/^CC-BY-N/.test(id)) return 'NC/ND';
  return 'própria/múltipla';
}
function licence(p, ctx) {
  const s = slugOf(p);
  if (VERIFIED[s]) return { text: VERIFIED[s][0], group: VERIFIED[s][1] };
  const mr = ctx.byId[p.id.modrinth] || Object.values(ctx.bySlug).find(x => x.slug === s);
  const jarRaw = ctx.jar[s]?.files?.['META-INF/mods.toml']?.match(/^\s*license\s*=\s*["']([^"']*)/m)?.[1];
  const a = mr && spdx(mr.license.id), b = jarRaw && spdx(jarRaw);
  const show = x => (x === 'ARR' ? '**ARR**' : x);
  if (a && b && a !== b) return { text: `Divergente: Modrinth ${show(a)}; JAR ${show(b)}`, group: 'divergente' };
  if (a || b) return { text: `${show(a || b)}${a ? '' : ' (mods.toml)'}`, group: group(a || b) };
  return { text: 'não verificada', group: 'não verificada' };
}
function source(p, ctx) {
  const s = slugOf(p), mr = ctx.byId[p.id.modrinth] || Object.values(ctx.bySlug).find(x => x.slug === s);
  if (s === 'terrafirmagreg-core') return '[repositório](https://github.com/TerraFirmaGreg-Team/Core-Modern/tree/0.9.38)';
  const toml = ctx.jar[s]?.files?.['META-INF/mods.toml'] || '';
  const repo = mr?.source_url || toml.match(/https:\/\/(?:github|gitlab)\.com\/[\w.-]+\/[\w.-]+/)?.[0];
  if (repo && s !== 'ae2-uelm' && !/issues/i.test(repo)) return `[repositório](${repo.trim()})`;
  const dir = { MOD: 'mc-mods', RESOURCE_PACK: 'texture-packs', SHADER: 'shaders' }[p.type];
  return p.slug.curseforge ? `[CurseForge](https://www.curseforge.com/minecraft/${dir}/${p.slug.curseforge})` : `[Modrinth](https://modrinth.com/project/${p.slug.modrinth})`;
}
function registry() {
  const dir = path.join(SRC, 'horizon-mods/mods'), o = {};
  for (const p of new Set([...CURATED.values()].flatMap(c => c.ports))) {
    const t = txt(path.join(dir, p + '.toml')); // falha se o porte citado não existir no registro
    const v = [...t.matchAll(/^version = "([^"]*)"\n(?:published = "([^"]*)"\n)?(?:game = "([^"]*)")?/gm)][0];
    o[p] = `${p} ${v?.[1]} (jogo ${v?.[3] || '?'})`;
  }
  return o;
}
function inventory(ctx) {
  const ids = new Map(lock.projects.flatMap(p => Object.entries(p.id).map(([k, v]) => [`${k}:${v}`, slugOf(p)])));
  const ports = registry(), need = {};
  const items = lock.projects.map(p => {
    const s = slugOf(p), c = CURATED.get(s);
    if (!c) throw new Error('sem classificação: ' + s);
    const deps = new Set();
    for (const f of p.files) for (const d of f.required_dependencies) deps.add(ids.get(`${f.type}:${d}`) || EXTERNAL[`${f.type}:${d}`] || `${f.type}:${d} (não resolvido)`);
    deps.delete(s);
    for (const d of deps) need[d] = (need[d] || 0) + 1;
    const files = new Map();
    for (const f of p.files) { const k = f.file_name.replace(/\.(jar|zip)$/, ''); files.set(k, [...(files.get(k) || []), f.type === 'modrinth' ? 'MR' : 'CF']); }
    const version = files.size === 1 ? `\`${[...files.keys()][0]}\`` : [...files].map(([k, v]) => `\`${k}\` (${v})`).join(' / ');
    return { p, s, c, deps: [...deps].sort(), version, lic: licence(p, ctx), src: source(p, ctx), ports: c.ports.map(x => ports[x]) };
  });
  const extra = [...CURATED.keys()].filter(k => !items.some(i => i.s === k));
  if (extra.length) throw new Error('classificação sem projeto no lock: ' + extra);
  return { items, need };
}
const SIDE = { BOTH: 'ambos', CLIENT: 'cliente', SERVER: 'servidor', undefined: 'não declarado' };
const TYPE = { MOD: '', RESOURCE_PACK: ' · pacote de recursos', SHADER: ' · shader' };
const HEAD = ['ID', 'Nome e versão', 'Função e lado', 'Dependências', 'Fonte', 'Licença', 'Classe A–G', 'Prioridade', 'Estado'];
const itemRow = (i, need) => [
  i.s, `${i.p.name.curseforge || i.p.name.modrinth}<br>${i.version}`,
  `${i.c.fn}. Lado: ${SIDE[i.p.side]}${TYPE[i.p.type]}`,
  (i.deps.join(', ') || '—') + (need[i.s] >= 3 ? `<br>Exigido por ${need[i.s]}` : ''),
  i.src, i.lic.text, i.c.cls, i.c.prio,
  i.ports.length ? `Inventariado. No registro do Horizon, não testado: ${i.ports.join('; ')}` : 'Inventariado',
];

// ---------------------------------------------------------------- censo estático
// Remove comentários sem tocar em strings, templates ou regex. Heurístico, suficiente para contagem.
function stripComments(s) {
  let out = '', i = 0, last = '';
  while (i < s.length) {
    const c = s[i], d = s[i + 1];
    if (c === '/' && d === '/') { while (i < s.length && s[i] !== '\n') i++; continue; }
    if (c === '/' && d === '*') { const e = s.indexOf('*/', i + 2), end = e < 0 ? s.length : e + 2; out += s.slice(i, end).replace(/[^\n]/g, ''); i = end; continue; }
    if (c === '"' || c === "'" || c === '`' || (c === '/' && /[(,=:[!&|?{};\n]/.test(last || '\n'))) {
      let j = i + 1, cls = false;
      for (; j < s.length; j++) {
        if (s[j] === '\\') { j++; continue; }
        if (c === '/' && s[j] === '[') cls = true; else if (c === '/' && s[j] === ']') cls = false;
        else if (s[j] === c && !cls) break;
        if (s[j] === '\n' && c !== '`') break;
      }
      out += s.slice(i, j + 1); i = j + 1; last = c; continue;
    }
    out += c; if (!/\s/.test(c)) last = c; i++;
  }
  return out;
}
function walk(dir, out = []) {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const f = path.join(dir, e.name);
    if (e.isDirectory()) walk(f, out); else out.push(f);
  }
  return out;
}
function census(base) {
  const kinds = {}, ns = {}, recipes = {}, generic = {}, events = {}, creates = {};
  let tagAdds = 0, adds = 0;
  for (const kind of ['startup_scripts', 'server_scripts', 'client_scripts']) {
    const k = (kinds[kind] = { files: 0, lines: 0, code: 0 });
    const dir = path.join(base, 'kubejs', kind);
    for (const f of walk(dir).filter(x => x.endsWith('.js')).sort()) {
      const raw = txt(f), code = stripComments(raw);
      const rel = path.relative(dir, f).split(path.sep), space = rel.length > 1 ? rel[0] : '(raiz)';
      const lines = raw.split('\n').length - (raw.endsWith('\n') ? 1 : 0);
      const u = ((ns[kind] ??= {})[space] ??= { files: 0, lines: 0, recipes: 0 });
      k.files++; k.lines += lines; k.code += code.split('\n').filter(l => l.trim()).length; u.files++; u.lines += lines;
      for (const m of code.matchAll(/\b([A-Z]\w*Events)\s*\.\s*(\w+)\s*\(/g)) { const e = `${m[1]}.${m[2]}`; events[e] = (events[e] || 0) + 1; }
      if (kind === 'startup_scripts') { const c = (code.match(/\bevent\s*\.\s*create\s*\(/g) || []).length; if (c) creates[space] = (creates[space] || 0) + c; }
      if (kind !== 'server_scripts') continue;
      for (const m of code.matchAll(/\bevent\s*\.\s*recipes\s*\.\s*(\w+)\s*(?:\.\s*(\w+)\s*)?\(/g)) {
        const key = m[2] ? [m[1], m[2]] : ['create (atalho)', m[1]];
        const r = (recipes[key[0]] ??= {}); r[key[1]] = (r[key[1]] || 0) + 1; u.recipes++;
      }
      for (const m of code.matchAll(/\bevent\s*\.\s*(shaped|shapeless|smelting|blasting|smoking|campfireCooking|stonecutting|smithing|custom|remove|replaceInput|replaceOutput)\s*\(/g)) {
        generic[m[1]] = (generic[m[1]] || 0) + 1; if (!/^(remove|replace)/.test(m[1])) u.recipes++;
      }
      const a = (code.match(/\bevent\s*\.\s*add\s*\(/g) || []).length; adds += a; if (/tag/i.test(path.basename(f))) tagAdds += a;
    }
  }
  return { kinds, ns, recipes, generic, events, creates, adds, tagAdds };
}
// Leitor mínimo de SNBT (formato dos arquivos do FTB Quests).
function snbt(s) {
  let i = 0;
  const ws = () => { while (/[\s,]/.test(s[i] || '')) i++; };
  const str = () => { const q = s[i++]; let o = ''; while (s[i] !== q) { if (s[i] === '\\') i++; o += s[i++]; } i++; return o; };
  const val = () => {
    ws();
    if (s[i] === '{') { i++; const o = {}; for (ws(); s[i] !== '}'; ws()) { const k = /["']/.test(s[i]) ? str() : (() => { let t = ''; while (s[i] !== ':') t += s[i++]; return t.trim(); })(); ws(); i++; o[k] = val(); } i++; return o; }
    if (s[i] === '[') { i++; if (/[BIL];/.test(s.slice(i, i + 2))) i += 2; const a = []; for (ws(); s[i] !== ']'; ws()) a.push(val()); i++; return a; }
    if (/["']/.test(s[i])) return str();
    let t = ''; while (i < s.length && !/[\s,\]}]/.test(s[i])) t += s[i++]; return t;
  };
  return val();
}
function quests() {
  const dir = path.join(FILES, 'config/ftbquests/quests');
  const ch = fs.readdirSync(path.join(dir, 'chapters')).sort().map(f => {
    const c = snbt(txt(path.join(dir, 'chapters', f))), q = c.quests || [];
    return { file: c.filename || f, quests: q.length, links: (c.quest_links || []).length, tasks: q.flatMap(x => x.tasks || []), rewards: q.flatMap(x => x.rewards || []), deps: q.reduce((a, x) => a + (x.dependencies || []).length, 0) };
  });
  return { ch, groups: (snbt(txt(path.join(dir, 'chapter_groups.snbt'))).chapter_groups || []).length };
}
const tree = f => txt(path.join(TAG_DIR, f)).trim().split('\n').map(l => l.split('\t')[1]);

// Compara valores do pack com o padrão declarado pelo próprio mod.
function gtceuDiff() {
  const out = [], stack = []; let def = null, total = 0;
  for (const l of txt(path.join(FILES, 'config/gtceu.yaml')).split('\n')) {
    const c = l.match(/^\s*#(.*)$/);
    if (c) { const d = c[1].match(/Default:\s*(.+?)\s*$/i); if (d) def = d[1]; continue; }
    const m = l.match(/^(\s*)([\w-]+):\s*(.*?)\s*$/);
    if (!m) { if (!l.trim()) def = null; continue; }
    while (stack.length && stack.at(-1)[0] >= m[1].length) stack.pop();
    stack.push([m[1].length, m[2]]);
    if (def !== null && m[3] !== '') {
      total++;
      // O padrão vem em texto livre: "1 (LV)", "10%", "1.0f", "4 FE == 1 EU", "2 sec" (40 ticks).
      const norm = x => { const y = x.replace(/["'`]/g, '').trim(), m = y.match(/^(-?\d+(?:\.\d+)?)\s*(sec)?/); return m ? String(m[1] * (m[2] ? 20 : 1)) : y.replace(/\s*\(.*$|\.$/g, '').toLowerCase(); };
      if (norm(def) !== norm(m[3])) out.push([stack.map(x => x[1]).join('.'), def, m[3]]);
    }
    def = null;
  }
  return { out, total };
}
function tomlValues(f) {
  const o = {}, dup = new Set(); let sec = '';
  for (const l of txt(f).split('\n')) {
    const h = l.match(/^\s*\[([^\]]+)\]\s*$/); if (h) { sec = h[1]; continue; }
    const m = l.match(/^\s*([\w.-]+)\s*=\s*(.+?)\s*$/); if (!m) continue;
    if (o[m[1]]) dup.add(m[1]); o[m[1]] = [sec, m[2]];
  }
  for (const d of dup) delete o[d];
  return { o, dup };
}
function tfcDiff() {
  const defs = {}, dup = new Set();
  for (const m of txt(path.join(CORE, 'ServerConfig.java')).matchAll(/\.define\("(\w+)",\s*([^,)]+)/g)) { if (m[1] in defs) dup.add(m[1]); defs[m[1]] = m[2].trim(); }
  const norm = x => { const y = x.replace(/^"|"$/g, '').replace(/_/g, '').replace(/^\w+\.(?=[A-Z])/, '').replace(/(\d)[dDfFL]$/, '$1'); return y !== '' && !isNaN(y) ? String(Number(y)) : y.toLowerCase(); };
  const { o } = tomlValues(path.join(FILES, 'defaultconfigs/tfc-server.toml')), out = []; let total = 0;
  for (const [k, [sec, v]] of Object.entries(o)) {
    if (!(k in defs) || dup.has(k) || !/^(-?[\d._]+[dDfFL]?|true|false|"[^"]*"|\w+\.[A-Z_]+)$/.test(defs[k])) continue;
    total++; if (norm(defs[k]) !== norm(v)) out.push([`${sec}.${k}`, defs[k], v]);
  }
  return { out, total, keys: Object.keys(o).length };
}
// Confronto com a tabela revisada do importador do Horizon (All the Mods 10).
function atm10(items) {
  const norm = s => s.toLowerCase().replace(/[^a-z0-9]/g, ''), known = new Map();
  for (const l of txt(path.join(SRC, 'horizon/docs/modpacks/atm10-mods.csv')).trim().split('\n').slice(1)) {
    const f = [...l.matchAll(/("(?:[^"]|"")*"|[^,]*)(?:,|$)/g)].map(m => m[1].replace(/^"|"$/g, ''));
    if (f[5] === 'guess') continue;
    for (const k of [norm(f[0]), norm(f[1])]) if (!known.has(k)) known.set(k, f[4]);
  }
  let hit = 0; const diff = [];
  for (const i of items) {
    const t = [i.p.slug.curseforge, i.p.slug.modrinth, ...Object.values(i.p.name)].filter(Boolean).map(x => known.get(norm(x))).find(Boolean);
    if (!t) continue; hit++;
    if ((t === 'none') !== (i.c.cls === 'D')) diff.push(`${i.s} (${t} × ${i.c.cls})`);
  }
  return { hit, diff };
}

// ---------------------------------------------------------------- documentos
function build() {
  const ctx = { byId: json(path.join(REF, 'modrinth-by-id.json')), bySlug: json(path.join(REF, 'modrinth-by-slug.json')), jar: json(path.join(REF, 'jar-metadata.json')) };
  const { items, need } = inventory(ctx), P = lock.projects, N = P.length;
  const type = count(P, p => p.type), side = count(P, p => p.side), mods = P.filter(p => p.type === 'MOD'), modSide = count(mods, p => p.side);
  const cls = count(items, i => i.c.cls), lic = count(items, i => i.lic.group), a10 = atm10(items);
  const core = CORE_ORDER.map(s => items.find(i => i.s === s) || (() => { throw new Error('núcleo ausente: ' + s); })());
  const rest = items.filter(i => !CORE_ORDER.includes(i.s)).sort((a, b) => (a.s < b.s ? -1 : 1));
  const C = census(FILES), D = census(path.join(SRC, 'Modpack-Modern')), Q = quests(), gt = gtceuDiff(), tfc = tfcDiff();
  const T = tree('tree-tag.txt'), V = tree('tree-dev.txt');
  const diff = txt(path.join(TAG_DIR, 'diff-tag-dev.txt')).trim().split('\n').map(l => l.split('\t'));
  const coreTree = txt(path.join(CORE, 'tree.txt')).trim().split('\n'), inCore = re => coreTree.filter(f => re.test(f)).length;
  const tomlCore = txt(path.join(CORE, 'mods.toml')), embedded = Object.keys(CORE_EMBEDDED);
  for (const m of embedded) if (!tomlCore.includes(`modId = "${m}"`)) throw new Error('mod embutido não encontrado: ' + m);
  const two = P.filter(p => p.files.length === 2 && new Set(p.files.map(f => f.hashes.sha1)).size === 2).length;
  const plats = count(P, p => Object.keys(p.id).sort().join('+'));
  const recTotal = Object.values(C.recipes).flatMap(o => Object.values(o)).reduce((a, b) => a + b, 0);
  const sum = o => Object.values(o).reduce((a, b) => a + b, 0);
  const pct = x => `${(100 * x / N).toFixed(1).replace('.', ',')}%`;
  const CLS = { A: 'Importação automática possível', B: 'Importação parcial', C: 'Reimplementação nativa necessária', D: 'Dispensável no Horizon', E: 'Extensão do motor provável', F: 'Bloqueado por licença ou limite técnico', G: 'Não investigado' };

  const data = T.filter(f => f.startsWith('kubejs/data/')), assets = T.filter(f => f.startsWith('kubejs/assets/'));
  const ext = l => byCount(count(l, f => path.extname(f) || '(sem extensão)')).slice(0, 6).map(([k, v]) => `\`${k}\` ${n(v)}`).join(', ');
  const nsOf = (l, k) => byCount(count(l, f => f.split('/')[2])).slice(0, k).map(([a, v]) => `${a} ${n(v)}`).join(', ');
  const kindOf = l => byCount(count(l.filter(f => f.split('/').length > 4), f => f.split('/')[3])).slice(0, 8).map(([a, v]) => `${a} ${n(v)}`).join(', ');
  const embRows = embedded.map(m => { const e = CORE_EMBEDDED[m]; return [m, `${e[0]}<br>${m === 'tfc' ? '`3.2.28`' : '`0.9.38`'}, dentro de \`TerraFirmaGreg-Core-Modern-0.9.38\``, `${e[2]}. Lado: ambos`, e[3], '[Core-Modern](https://github.com/TerraFirmaGreg-Team/Core-Modern/tree/0.9.38)', e[4], 'C', e[1], 'Inventariado. Não consta do lock']; });
  const lockText = JSON.stringify(P), orphans = ['cccbridge', 'chimes', 'create_extra_gauges', 'create_railways_navigator', 'create_sound_of_steam', 'minecolonies', 'via_romana'];
  for (const o of orphans) if (!C.ns.server_scripts[o] || lockText.includes(`"${o}`) || lockText.includes(`"${o.replace(/_/g, '-')}`)) throw new Error('pasta não é órfã: ' + o);
  const scr = diff.filter(([, p]) => /^(kubejs\/(server|startup|client)_scripts|kubejs\/data|config|defaultconfigs)\//.test(p));

  const md = `# Inventário de mods

<!-- Gerado por tools/inventory/build-inventory.mjs. Edite o script, não este arquivo. -->

Inventário do **TerraFirmaGreg Modern ${TAG}**, versão estável publicada em 13/12/2026 (Minecraft ${lock.mc_versions[0]}, Forge ${lock.loaders.forge}). Tag \`${TAG}\`, commit \`${TAG_COMMIT}\`. Dados coletados em 25 e 26/12/2026.

> **Atenção ao TerraFirmaCraft.** Ele não aparece no lock. O pack usa um fork próprio, TFC 3.2.28, embutido no JAR do TerraFirmaGreg Core 0.9.38. São ${n(inCore(/^src\/main\/java\/net\/dries007\//))} arquivos Java, ${n(inCore(/^src\/main\/resources\/data\/tfc\//))} de dados e ${n(inCore(/^src\/main\/resources\/assets\/tfc\//))} de recursos. A referência de comportamento é esse fork, não o TFC oficial.

## Resumo

${table(['Medida', 'Quantidade', 'Denominador'], [
    ['Projetos no \`pakku-lock.json\`', N, '—'],
    ['Mods', type.MOD, `${N} projetos`], ['Pacotes de recursos', type.RESOURCE_PACK, `${N} projetos`], ['Shaders', type.SHADER, `${N} projetos`],
    ['Mods nos dois lados', modSide.BOTH, `${type.MOD} mods`], ['Mods só no cliente', modSide.CLIENT, `${type.MOD} mods`], ['Mods só no servidor', modSide.SERVER, `${type.MOD} mods`],
    ['Mods sem lado declarado', modSide.undefined, `${type.MOD} mods`],
    ['Mods embutidos no JAR do Core, fora do lock', embedded.length, '—'],
    ['Projetos no CurseForge e no Modrinth', plats['curseforge+modrinth'], `${N} projetos`], ['Só no CurseForge', plats.curseforge, `${N} projetos`], ['Só no Modrinth', plats.modrinth, `${N} projetos`],
    ['Projetos cujo arquivo difere entre as duas lojas (SHA-1)', two, `${plats['curseforge+modrinth']} projetos nas duas lojas`],
  ])}

O lado vem do campo \`side\` do lock. Quando ele falta, a tabela diz "não declarado". Nos ${two} projetos com arquivos diferentes, a versão instalada depende da loja de origem (MR é Modrinth, CF é CurseForge).

## Método e classes

A classe é um **julgamento preliminar**, feito a partir da descrição do projeto e da documentação do Horizon. Nenhum componente foi importado, compilado ou testado aqui.

${table(['Classe', 'Critério', 'Projetos', `% de ${N}`], Object.keys(CLS).map(k => [k, CLS[k], cls[k] || 0, pct(cls[k] || 0)]))}

- **Nenhum item está em A.** O importador do Horizon trata JARs feitos para 1.20 ou anterior como "não roda" no verificador e como "parcial" na importação de pacotes ([docs/modpacks.md](https://github.com/horizon-rust/horizon/blob/307ab3b81efe3cbcee2bae4a2666e3468db53287/docs/modpacks.md)).
- **C** vale para a lógica. Dados e recursos podem ser reaproveitados quando a licença permitir.
- **E** indica suspeita, ainda sem prova, de que a API de mods não basta.
- **F** marca componentes cujo valor está em arte ou código com todos os direitos reservados. Um mod ARR com comportamento reproduzível fica em C, com a restrição na coluna de licença.
- **Prioridade:** P0 sustenta o primeiro objetivo (do graveto à ferramenta de cobre), P1 o segundo (energia e indústria), P2 a progressão posterior, P3 é opcional.
- **Dependências** são as obrigatórias declaradas nas lojas e podem estar incompletas. "Exigido por" conta dependentes diretos quando há três ou mais.
- **Conferência:** ${a10.hit} dos ${N} projetos constam da tabela revisada do importador do Horizon. Em ${a10.hit - a10.diff.length} deles as duas fontes concordam sobre o mod ser ou não dispensável. Divergem: ${a10.diff.join(', ') || 'nenhum'}.
- **Portes e equivalentes de terceiros** foram localizados por nome no registro [horizon-mods](https://github.com/horizon-rust/horizon-mods/tree/3ad4d4f99e0225ae7255bd55eaf0437aed748ee8). A cobertura e a qualidade deles não foram avaliadas. Não há porte do TerraFirmaCraft.

### Licenças por grupo

${table(['Grupo', 'Projetos', `% de ${N}`], byCount(lic).map(([k, v]) => [k === 'ARR' ? '**Todos os direitos reservados (ARR)**' : k, v, pct(v)]))}

Fontes: Modrinth, campo \`license\` do JAR e, no núcleo, o arquivo LICENSE do repositório. Detalhes e obrigações em [LICENSES.md](LICENSES.md).

## Componentes do núcleo

As três primeiras linhas são os mods embutidos no Core.

${table(HEAD, [...embRows, ...core.map(i => itemRow(i, need))])}

## Demais componentes

${table(HEAD, rest.map(i => itemRow(i, need)))}

## Conteúdo próprio do pack

Contagens **estáticas de texto** sobre os arquivos da tag ${TAG}. Nenhum script foi executado. Um laço pode gerar centenas de receitas a partir de uma única chamada, então estes números não equivalem ao total de receitas no jogo.

### Scripts KubeJS

${table(['Tipo', 'Arquivos', 'Linhas', 'Linhas de código', `Arquivos no dev`, 'Linhas no dev'], [
    ...Object.keys(C.kinds).map(k => [k, n(C.kinds[k].files), n(C.kinds[k].lines), n(C.kinds[k].code), n(D.kinds[k].files), n(D.kinds[k].lines)]),
    ['**Total**', ...['files', 'lines', 'code'].map(f => n(Object.values(C.kinds).reduce((a, k) => a + k[f], 0))), ...['files', 'lines'].map(f => n(Object.values(D.kinds).reduce((a, k) => a + k[f], 0)))],
  ])}

"Linhas de código" exclui linhas vazias e comentários. O dev é o commit \`${DEV_COMMIT.slice(0, 10)}\`.

### Chamadas de receita nos scripts de servidor

Foram contadas ${n(recTotal)} chamadas \`event.recipes.*\` e ${n(sum(C.generic))} chamadas genéricas.

${table(['Origem', 'Chamadas', 'Tipos distintos', 'Tipos mais frequentes'], byCount(Object.fromEntries(Object.entries(C.recipes).map(([k, o]) => [k, sum(o)]))).map(([k, v]) => [k.startsWith('create (') ? 'atalhos sem namespace (`event.recipes.createX`)' : `\`event.recipes.${k}\``, n(v), Object.keys(C.recipes[k]).length, byCount(C.recipes[k]).slice(0, 6).map(([a, b]) => `${a} ${b}`).join(', ')]))}

${table(['Chamada genérica', 'Quantidade'], byCount(C.generic).map(([k, v]) => [`\`event.${k}\``, n(v)]))}

Há ainda ${n(C.adds)} chamadas \`event.add\`, das quais ${n(C.tagAdds)} em arquivos com "tag" no nome.

### Eventos e registros

- **Eventos com mais ouvintes:** ${byCount(C.events).slice(0, 14).map(([k, v]) => `\`${k}\` ${v}`).join(', ')}. São ${Object.keys(C.events).length} tipos e ${sum(C.events)} chamadas.
- **\`event.create\` nos scripts de inicialização:** ${n(sum(C.creates))} chamadas. Por pasta: ${byCount(C.creates).slice(0, 10).map(([k, v]) => `${k} ${v}`).join(', ')}.

### Scripts por pasta

${table(['Pasta', 'Servidor: arquivos', 'Servidor: linhas', 'Servidor: receitas', 'Inicialização: arquivos', 'Inicialização: linhas'], (() => {
    const S = C.ns.server_scripts, U = C.ns.startup_scripts, z = { files: 0, lines: 0, recipes: 0 };
    return [...new Set([...Object.keys(S), ...Object.keys(U)])].sort((a, b) => ((S[b] || z).lines + (U[b] || z).lines) - ((S[a] || z).lines + (U[a] || z).lines) || (a < b ? -1 : 1))
      .map(k => [k, ...['files', 'lines', 'recipes'].map(f => n((S[k] || z)[f])), ...['files', 'lines'].map(f => n((U[k] || z)[f]))]);
  })())}

"Receitas" soma \`event.recipes.*\` e as criações genéricas, sem remoções nem substituições. As pastas ${orphans.map(o => `\`${o}\``).join(', ')} citam mods sem projeto de mesmo nome no lock. Falta verificar se esses scripts têm efeito.

### Dados e recursos

- **\`kubejs/data\`:** ${n(data.length)} arquivos, sendo ${n(data.filter(f => f.endsWith('.json')).length)} JSON. Extensões: ${ext(data)}. Namespaces: ${nsOf(data, 6)}. Tipos: ${kindOf(data)}.
- **\`kubejs/assets\`:** ${n(assets.length)} arquivos. Extensões: ${ext(assets)}. Namespaces: ${nsOf(assets, 6)}.
- **\`.pakku/client-overrides\`:** ${T.filter(f => f.startsWith('.pakku/client-overrides/')).length} arquivos, com os pacotes de recursos Vexxed-TFG e \`midnight_but_it_works.zip\`.

### Missões (FTB Quests)

${n(Q.ch.length)} capítulos em ${Q.groups} grupos, com **${n(Q.ch.reduce((a, c) => a + c.quests, 0))} missões**, ${n(Q.ch.reduce((a, c) => a + c.tasks.length, 0))} tarefas, ${n(Q.ch.reduce((a, c) => a + c.rewards.length, 0))} recompensas e ${n(Q.ch.reduce((a, c) => a + c.deps, 0))} ligações de dependência. Há ainda ${n(Q.ch.reduce((a, c) => a + c.links, 0))} atalhos que repetem missões em outros capítulos. Tipos de tarefa: ${byCount(count(Q.ch.flatMap(c => c.tasks), t => t.type)).map(([k, v]) => `${k} ${n(v)}`).join(', ')}.

${table(['Capítulo', 'Missões', 'Tarefas', 'Recompensas'], [...Q.ch].sort((a, b) => b.quests - a.quests || (a.file < b.file ? -1 : 1)).map(c => [c.file, c.quests, c.tasks.length, c.rewards.length]))}

### Configurações que mudam o comportamento

A pasta \`config/\` tem ${n(T.filter(f => f.startsWith('config/')).length)} arquivos e \`defaultconfigs/\` tem ${T.filter(f => f.startsWith('defaultconfigs/')).length}.

**GregTech** (\`config/gtceu.yaml\`): ${gt.out.length} de ${gt.total} opções com padrão declarado no próprio arquivo foram alteradas.

${table(['Opção', 'Padrão', 'Pack'], gt.out.map(([a, b, c]) => [`\`${a}\``, `\`${b}\``, `\`${c}\``]))}

**TerraFirmaCraft** (\`defaultconfigs/tfc-server.toml\`): ${tfc.out.length} de ${tfc.total} opções comparáveis diferem do padrão em \`ServerConfig.java\` do Core 0.9.38. O arquivo tem ${tfc.keys} chaves de nome único; as demais não puderam ser comparadas automaticamente.

${table(['Opção', 'Padrão', 'Pack'], tfc.out.map(([a, b, c]) => [`\`${a}\``, `\`${b}\``, `\`${c}\``]))}

O servidor dedicado recebe outra cópia desse arquivo, em \`.pakku/server-overrides\`. Ela muda dois valores: \`enableNetherPortals = false\` e \`foodDecayModifier = 0.5\`, contra \`true\` e \`1.0\` no cliente. Também afetam a adaptação \`config/tfc-common.toml\` (mês de 8 dias, início no dia 40, mundo \`tfc:overworld\`), \`config/greate-recipes.yaml\`, \`config/reliable_remover\` e \`config/reliable_recipes\`.

## Diferenças entre a versão ${TAG} e o dev

Comparação de árvores Git entre a tag e \`${DEV_COMMIT}\` (dev, 25/12/2026).

- **Mods:** nenhuma diferença. \`pakku-lock.json\` e \`pakku.json\` têm o mesmo hash nos dois commits.
- **Arquivos:** ${n(T.length)} na tag e ${n(V.length)} no dev. ${n(diff.length)} diferem: ${byCount(count(diff, d => d[0])).map(([k, v]) => `${v} ${{ M: 'modificados', A: 'novos', D: 'removidos' }[k]}`).join(', ')}.
- **Concentração:** ${diff.filter(([, p]) => p.startsWith('kubejs/assets/')).length} estão em \`kubejs/assets\`, sobretudo traduções. Só ${scr.length} afetam scripts, dados ou configurações.

${table(['Situação', 'Arquivo'], scr.map(([s, p]) => [{ M: 'Modificado', A: 'Novo', D: 'Removido' }[s], `\`${p}\``]))}
`;
  fs.writeFileSync(path.join(ROOT, 'docs/MOD_INVENTORY.md'), md);

  // Bloco gerado de LICENSES.md
  const lf = path.join(ROOT, 'docs/LICENSES.md'), A = '<!-- inicio:gerado -->', B = '<!-- fim:gerado -->';
  if (fs.existsSync(lf) && txt(lf).includes(A)) {
    const list = g => items.filter(i => i.lic.group === g).sort((a, b) => (a.s < b.s ? -1 : 1));
    const block = `${A}
**${list('ARR').length} de ${N} projetos são ARR:** ${list('ARR').map(i => `${i.s} (${i.c.cls})`).join(', ')}.

**Licença não comercial ou sem derivados (${list('NC/ND').length}):** ${list('NC/ND').map(i => `${i.s} (${i.lic.text})`).join(', ')}.

**Copyleft forte (${list('copyleft forte').length}):** ${list('copyleft forte').map(i => `${i.s} (${i.lic.text})`).join(', ')}.

**Fontes divergentes (${list('divergente').length}):** ${list('divergente').map(i => `${i.s} (${i.lic.text.replace('Divergente: ', '')})`).join(', ') || 'nenhuma'}.

**Licença própria ou múltipla (${list('própria/múltipla').length}):** ${list('própria/múltipla').map(i => `${i.s} (${i.lic.text})`).join(', ')}.

**Não verificada (${list('não verificada').length}):** ${list('não verificada').map(i => i.s).join(', ') || 'nenhuma'}.
${B}`;
    const cur = txt(lf);
    fs.writeFileSync(lf, cur.slice(0, cur.indexOf(A)) + block + cur.slice(cur.indexOf(B) + B.length));
  }
  console.log(JSON.stringify({ projetos: N, tipo: type, lado: side, ladoMods: modSide, classes: cls, licencas: lic, receitas: recTotal, genericas: C.generic, missoes: Q.ch.reduce((a, c) => a + c.quests, 0), gtceu: `${gt.out.length}/${gt.total}`, tfc: `${tfc.out.length}/${tfc.total}`, atm10: a10 }, null, 1));
}

if (process.argv.includes('--atualizar-cache')) await refreshCache();
build();
