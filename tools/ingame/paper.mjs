// Do po de madeira ao resistor, no jogo de verdade: lixivia e polpa na panela, a polpa fria na
// bigorna de pedra, a esteira de secagem, a folha raspada sobre a tora e a bancada. Grava imagens.
// Uso: node tools/ingame/paper.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { RECIPES, full } from './bench.mjs';
import { ENDINGS, SCREEN, STEPS, cell, solve } from './forging.mjs';
import { play } from './harness.mjs';
import { target } from './targets.mjs';

const [LYE, WATER] = ['frg:lye', 'minecraft:water'];
const [ASH, DUST, PULP, WET, RAW, KNIFE, HAMMER, MAT, RESISTOR] = ['wood_ash', 'hardwood_dust', 'treated_hardwood_dust', 'soaked_unrefined_paper', 'unrefined_paper', 'stone_knife', 'stone_hammer', 'drying_mat', 'resistor'].map(full);
const [PAPER, STICK, LOG, BUCKET] = ['minecraft:paper', 'minecraft:stick', 'minecraft:oak_log', 'minecraft:water_bucket'];
/** O primeiro espaco de um menu, e o do martelo na bigorna. */
const [FIRST, HAMMER_SLOT] = [300, 302];

await play('paper', (game, pos) => {
  const { call, check, command, count, wait } = game;
  const [x, y, z] = pos;
  const set = (at, block) => { command(`setblock ${at.join(' ')} ${block}`); wait(3); };
  const picture = (what) => call(['screenshot', join(game.home, `paper-${what}-${game.stamp}.png`)]);
  const read = (at, path = '') => (command(`data get block ${at.join(' ')} ${path}`).chat ?? []).join(' ').match(/block data: (.*)/)?.[1];
  const number = (at, path) => Number(/^-?\d+/.exec(read(at, path) ?? '')?.[0] ?? NaN);
  const tank = (at) => { const said = read(at, 'fluids[0]') ?? ''; return [said.match(/Fluid: ?"([^"]*)"/)?.[1], Number(said.match(/Amount: ?(\d+)/)?.[1] ?? 0)]; };
  const now = () => { command('time query gametime'); wait(2); return Number(game.message(/time is (\d+)/i)?.[1]); };
  const stand = (...to) => { command(`tp @s ${to.join(' ')}`); wait(5); };
  const poke = (at, item, face = 'up') => { call(['select', item ?? game.emptySlot()]); call(['interact', ...at, face]); wait(5); };
  const slot = (at) => (call(['screen']).slots ?? []).find((seen) => seen.slot === at);
  const close = () => { call(['close']); wait(5); };
  const stackOf = (item) => game.slots().find((seen) => seen.item === item);
  /** Poe uma unidade no espaco `to`. */
  const put = (item, to) => {
    call(['click-slot', stackOf(item).slot]);
    call(['click-slot', to, 'right']);
    if (call(['menu']).carried?.item) call(['click-slot', stackOf(item)?.slot ?? game.slots().find((seen) => !seen.item).slot]);
    wait(3);
  };
  const uses = (item) => Number(/damage\D*(\d+)/.exec(stackOf(item)?.components ?? '')?.[1] ?? 0);

  // Lixivia: cinco cinzas em um balde de agua, a 600 graus.
  command('gamemode survival');
  command('weather clear');
  command('time set noon');
  const pot = [x + 2, y, z];
  const fire = (degrees) => { command(`data merge block ${pot.join(' ')} {Temperature:${degrees}000,BurnTemperature:728000,BurnTicks:9000,Lit:1b,Fuel:["minecraft:oak_log","minecraft:oak_log"]}`); wait(2); };
  set(pot, 'frg:pot[lit=true]');
  stand(x + 0.3, y, z + 0.5);
  game.give([BUCKET, 1], [ASH, 6], [DUST, 3], [STICK, 1], [HAMMER, 1], [KNIFE, 1]);
  poke(pot, BUCKET);
  check('a panela recebe um balde de agua', tank(pot).join() === `${WATER},1000` && count('minecraft:bucket') === 1, tank(pot));
  fire(700);
  poke(pot, STICK);
  for (let at = 0; at < 4; at += 1) put(ASH, FIRST + at);
  // Antes da ultima: a panela comeca a contar assim que ela entra.
  const since = now();
  put(ASH, FIRST + 4);
  game.until(() => number(pot, 'Boiling') > 5, 200);
  picture('lye');
  close();
  game.sprint(2_101 - 40 - (now() - since));
  const early = tank(pot)[0];
  game.until(() => tank(pot)[0] === LYE, 200);
  const took = now() - since;
  check('cinco cinzas e a agua dao lixivia em 2101 ticks', early === WATER && tank(pot).join() === `${LYE},1000` && took >= 2_101 && took < 2_140 && count(ASH) === 1, { levou: took, panela: tank(pot), cinzas: count(ASH) });

  // Polpa: tres pos de uma vez, com 300 mB cada.
  fire(700);
  poke(pot, STICK);
  for (let at = 0; at < 3; at += 1) put(DUST, FIRST + at);
  close();
  game.sprint(690);
  poke(pot, STICK);
  game.until(() => slot(FIRST)?.item === PULP, 100);
  check('tres pos de madeira dura bebem 900 mB e viram tres polpas', slot(FIRST)?.item === PULP && slot(FIRST)?.count === 3 && tank(pot).join() === `${LYE},100`, { espaco: slot(FIRST), panela: tank(pot) });
  picture('pulp');
  call(['click-slot', FIRST, 'shift']);
  close();

  // Na bigorna de pedra, fria: a mesma que so solda cobre.
  const anvil = [x, y, z - 3];
  set(anvil, 'frg:rock_anvil');
  stand(x + 0.5, y, z - 1.4);
  poke(anvil, STICK, 'south');
  put(HAMMER, HAMMER_SLOT);
  const beaten = [];
  const blows = solve(target(7, 'tfg:anvil/soaked_unrefined_paper'), ENDINGS.sheet);
  for (let sheet = 0; sheet < 2; sheet += 1) {
    put(PULP, FIRST);
    wait(5);
    for (const name of blows) { game.press(SCREEN, cell(STEPS[name][1])); wait(4); }
    if (sheet === 0) picture('anvil');
    beaten.push(slot(FIRST)?.item);
    call(['click-slot', FIRST, 'shift']);
    wait(4);
  }
  call(['click-slot', HAMMER_SLOT, 'shift']);
  close();
  check('a polpa fria vira papel molhado na bigorna de pedra', beaten.join() === `${WET},${WET}` && count(WET) === 2 && count(PULP) === 1, { feito: beaten, golpes: blows.length });

  // A esteira: meio dia ao sol, o dobro sob um teto, e a chuva manda recomecar.
  const [open, covered] = [[x - 2, y, z - 2], [x - 2, y, z + 1]];
  game.give([MAT, 2]);
  stand(x - 0.4, y, z - 0.5);
  for (const at of [open, covered]) { call(['select', MAT]); call(['place', ...at]); wait(4); }
  set([covered[0], y + 3, covered[2]], 'minecraft:stone');
  check('duas esteiras vao ao chao', [open, covered].every((at) => game.block(at).includes(MAT)) && count(MAT) === 0);
  poke(open, WET);
  poke(covered, WET);
  const holds = (at) => /holds[^a-z]*(nothing|wet|dry)/.exec(game.block(at))?.[1];
  const [from, later, time] = [number(open, 'Since'), number(covered, 'Since'), now()];
  check('cada uma leva um papel molhado, e a coberta demora o dobro', count(WET) === 0 && holds(open) === 'wet' && holds(covered) === 'wet' && later - from >= 12_000 && later - from < 12_040 && from <= time, { ceu: from, teto: later, agora: time });
  call(['look-at', open[0] + 0.5, y, open[2] + 1.5]);
  wait(5);
  picture('mats');
  poke(open);
  check('de mao vazia ela diz quanto falta, e o papel fica', !!game.message(/Drying: 10 min left/) && holds(open) === 'wet', game.message(/Drying.*/)?.[0]);
  game.sprint(1_000);
  command('weather rain');
  game.sprint(200);
  const wetAgain = now() - number(open, 'Since');
  command('weather clear');
  check('a chuva manda recomecar a que esta ao ar livre, e so ela', wetAgain < 130 && number(covered, 'Since') === later, { passou: wetAgain });
  game.sprint(12_000 - 60);
  const almost = holds(open);
  game.until(() => holds(open) === 'dry', 300);
  check('em 12000 ticks ele seca', almost === 'wet' && holds(open) === 'dry' && holds(covered) === 'wet' && (read(open, 'Items') ?? '').includes(RAW), { antes: almost, coberta: holds(covered) });
  picture('dry');
  game.sneak(open, game.emptySlot());
  check('agachado e de mao vazia, o papel bruto sai', count(RAW) === 1 && holds(open) === 'nothing', count(RAW));
  command(`setblock ${[covered[0], y - 1, covered[2]].join(' ')} minecraft:air`);
  check('sem chao, a esteira cai com o que tinha', !!game.until(() => game.owned(MAT) === 1 && game.owned(WET) === 1), { esteiras: game.owned(MAT), papel: game.owned(WET) });
  command(`setblock ${[covered[0], y - 1, covered[2]].join(' ')} minecraft:stone`);

  // Raspar: a folha aberta sobre a tora, em 16 pontos.
  command('kill @e[type=item]');
  const log = [x, y, z + 3];
  const sheet = [x, y + 1, z + 3];
  set([x - 1, y, z + 3], 'minecraft:stone');
  set(log, 'minecraft:oak_log[axis=x]');
  stand(x + 0.5, y, z + 1.4);
  poke([x - 1, y, z + 3], RAW);
  check('em cima de pedra a folha nao se abre', count(RAW) === 1 && !game.block([x - 1, y + 1, z + 3]).includes('scraping'));
  poke(log, RAW);
  check('em cima de uma tora ela se abre', count(RAW) === 0 && game.block(sheet).includes('frg:scraping') && (read(sheet, 'Items') ?? '').includes(RAW), read(sheet, 'Items'));
  poke(sheet, STICK);
  check('sem faca, nada se raspa', !!game.message(/Scraped: 0 of 16 spots/) && !(number(sheet, 'Scraped') > 0));
  /** Raspa o ponto [coluna, linha] da folha. */
  const scrape = ([column, row]) => {
    call(['look-at', sheet[0] + (column + 0.5) / 4, sheet[1] + 0.06, sheet[2] + (row + 0.5) / 4]);
    call(['use-item']);
    wait(3);
  };
  call(['select', KNIFE]);
  const cells = Array.from({ length: 16 }, (_, at) => [at % 4, Math.floor(at / 4)]);
  for (const at of cells.slice(0, 6)) scrape(at);
  scrape(cells[0]);
  check('cada ponto conta uma vez so', number(sheet, 'Scraped') === 0b111111 && uses(KNIFE) === 6, { pontos: number(sheet, 'Scraped').toString(2), faca: uses(KNIFE) });
  picture('scraping');
  for (const at of cells.slice(6)) scrape(at);
  check('dezesseis pontos dao uma folha de papel', (read(sheet, 'Items') ?? '').includes(PAPER) && uses(KNIFE) === 16, { itens: read(sheet, 'Items'), faca: uses(KNIFE) });
  picture('scraped');
  call(['select', game.emptySlot()]);
  call(['break', ...sheet]);
  check('quebrada, a folha solta o papel', !!game.until(() => game.owned(PAPER) === 1), game.owned(PAPER));
  // A que perde a tora volta inteira.
  game.give([RAW, 1]);
  poke(log, RAW);
  command(`setblock ${log.join(' ')} minecraft:air`);
  check('sem a tora, a folha cai e volta para a mao', !!game.until(() => game.owned(RAW) === 1 && !game.block(sheet).includes('scraping')), { folhas: game.owned(RAW) });

  // O resistor, na bancada.
  const bench = [x + 2, y, z - 3];
  set(bench, 'minecraft:crafting_table');
  stand(x + 1.5, y, z - 1.4);
  command('clear @s');
  wait(3);
  const [amount, grid] = RECIPES.resistor;
  game.give(...grid.map(([item, slots]) => [full(item), slots.length]));
  game.click(bench);
  wait(4);
  for (const [item, slots] of grid) game.fill(full(item), slots);
  game.craft();
  check('dois papeis, duas resinas, dois fios e po de carvao dao dois resistores', count(RESISTOR) === amount, count(RESISTOR));
  command('clear @s');
  for (const item of [ASH, 'frg:lye_bucket', DUST, PULP, WET, RAW, PAPER, MAT, RESISTOR]) call(['give', item, 1]);
  call(['open-inventory']);
  wait(10);
  picture('items');
  close();
}, { draws: true });
