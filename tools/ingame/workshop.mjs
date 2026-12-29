// A oficina eletrica, no jogo de verdade: fio grosso e as seis maquinas na bancada, a saida que a
// chave de boca escolhe, o minerio que vira lingote dentro de um bau sem ninguem por a mao, o funil
// que abastece a fornalha de ligas, o aco batido por dois martelos encostados, o molde que fica na
// maquina e o mundo reaberto. Grava imagens.
// Uso: node tools/ingame/workshop.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { RECIPES, WRENCH, full } from './bench.mjs';
import { play } from './harness.mjs';

const MACHINES = ['macerator', 'lathe', 'compressor', 'electric_furnace', 'alloy_smelter', 'forge_hammer'];
const ORDER = [...Array(4).fill('copper_double_wire'), ...Array(4).fill('copper_quadruple_wire'), ...MACHINES];
const [MACERATOR, FURNACE, SMELTER, TURBINE, DOUBLE, STICK, KEY] = ['macerator', 'electric_furnace', 'alloy_smelter', 'steam_turbine', 'copper_double_wire', 'minecraft:stick', WRENCH].map(full);
const [COPPER, TIN, BRONZE, TUBE, DUST, MOLD] = ['minecraft:copper_ingot', 'tin_ingot', 'bronze_ingot', 'glass_tube', 'glass_dust', 'ball_mold'].map(full);
// Medidas da tela, em src/panel.rs e src/electric.rs.
const SCREEN = [176, 166];
const DIAL = [88, 61];
const FIRST = 300;

await play('workshop', (game, [x, y, z]) => {
  const { call, check, command, count, wait } = game;
  const set = (at, block) => { command(`setblock ${at.join(' ')} ${block}`); wait(2); };
  const picture = (what) => call(['screenshot', join(game.home, `workshop-${what}-${game.stamp}.png`)]);
  /** Uma imagem do mundo, sem a barra nem as mensagens por cima. */
  const view = (what) => { call(['key', 'f1', 'tap']); wait(5); picture(what); call(['key', 'f1', 'tap']); wait(5); };
  const read = (at, path) => (command(`data get block ${at.join(' ')} ${path}`).chat ?? []).join(' ').match(/block data: (.*)/)?.[1];
  const number = (at, path) => Number(/-?\d+/.exec(read(at, path) ?? '')?.[0] ?? NaN);
  /** O que ha em cada espaco de um bloco: { espaco: [item, quantos] }. */
  const held = (at) => Object.fromEntries([...(read(at, 'Items') ?? '').matchAll(/\{[^{}]*\}/g)].map(([entry]) => [/Slot: (\d+)/.exec(entry)?.[1], [/id: "([^"]+)"/.exec(entry)?.[1], Number(/count: (\d+)/i.exec(entry)?.[1] ?? 1)]]));
  const load = (at, slot, item, amount = 1) => command(`item replace block ${at.join(' ')} container.${slot} with ${item} ${amount}`);
  const charge = (...machines) => { for (const at of machines) command(`data merge block ${at.join(' ')} {Energy:2048}`); };
  const steam = (at) => command(`data merge block ${at.join(' ')} {fluids:[{Fluid:"frg:steam",Amount:16000}]}`);
  const exit = (at) => /exit\\?"?\s*[:=]\s*\\?"?([a-z]+)/.exec(game.block(at))?.[1];
  const slot = (at) => (call(['screen']).slots ?? []).find((seen) => seen.slot === at);
  /** Usa a chave de boca olhando para um ponto exato do bloco. */
  const wrench = (at, [dx, dy, dz]) => {
    call(['select', KEY]);
    call(['look-at', at[0] + dx, at[1] + dy, at[2] + dz]);
    wait(3);
    call(['mouse', 'right', 'click']);
    wait(5);
  };

  // Da bancada. So o que ela nao faz vem por comando.
  command('gamemode survival');
  const bench = [x - 2, y, z - 2];
  set(bench, 'minecraft:crafting_table');
  command(`tp @s ${x - 1.5} ${y} ${z + 0.2} 180 40`);
  wait(5);
  const broken = [];
  const brought = new Set();
  for (const result of ORDER) {
    const [amount, grid] = RECIPES[result];
    const missing = grid.map(([item, slots]) => [full(item), slots.length - count(full(item))]).filter(([, short]) => short > 0);
    if (missing.length) game.give(...missing);
    for (const [item] of missing) brought.add(item);
    const before = count(full(result));
    game.click(bench);
    wait(4);
    for (const [item, slots] of grid) game.fill(full(item), slots);
    game.craft();
    if (count(full(result)) - before !== amount) broken.push(result);
  }
  const cheated = ORDER.map(full).filter((item) => brought.has(item));
  check('o fio de cobre engrossa, e as seis maquinas saem da bancada', !broken.length && !cheated.length && MACHINES.every((item) => count(full(item)) === 1), { broken, cheated });

  // O triturador, o forno e um bau, em fila. O fio duplo corre por tras.
  command('clear @s');
  set(bench, 'minecraft:air');
  command(`tp @s ${x + 0.5} ${y} ${z + 1} 0 40`);
  wait(5);
  game.give([MACERATOR, 1], [FURNACE, 1], [DOUBLE, 3], [KEY, 1], [STICK, 1]);
  const [macerator, furnace, chest] = [-1, 0, 1].map((dx) => [x + dx, y, z + 3]);
  const turbine = [x - 3, y, z + 4];
  call(['place', ...macerator, '--item', MACERATOR]);
  wait(3);
  call(['place', ...furnace, '--item', FURNACE]);
  wait(3);
  set(chest, 'minecraft:chest');
  for (const dx of [-2, -1, 0]) set([x + dx, y, z + 4], DOUBLE);
  set(turbine, `${TURBINE}[facing=east]`);
  steam(turbine);

  // A chave de boca: a borda de cima, do lado do vizinho, alcanca o lado que ele tampa.
  const east = [0.9, 1, 0.5];
  const start = exit(macerator);
  wrench(macerator, [0.5, 1, 0.1]);
  const refused = [exit(macerator), Boolean(game.message(/front of the machine/))];
  wrench(macerator, east);
  const chosen = [exit(macerator), Boolean(game.message(/through the east side/))];
  wrench(macerator, east);
  const closed = exit(macerator);
  wrench(macerator, east);
  wrench(furnace, east);
  check('a chave de boca abre a saida do lado clicado, fecha no segundo clique e recusa a frente', start === 'none' && refused.join() === 'none,true' && chosen.join() === 'east,true' && closed === 'none' && [macerator, furnace].map(exit).join() === 'east,east', { start, refused, chosen, closed, agora: [macerator, furnace].map(exit) });
  game.until(() => number(furnace, 'Energy') > 300, 200);
  const energy = [macerator, furnace].map((at) => number(at, 'Energy'));
  check('o fio duplo leva a energia da turbina as duas', energy.every((stored) => stored > 300), energy);

  // As outras ficam soltas, cada uma com a propria carga.
  const at = (dx, dz) => [x + dx, y, z + dz];
  const [poor, lathe, compressor, first, second, oldSmelter] = [at(-4, -3), at(-2, -3), at(0, -3), at(2, -3), at(3, -3), at(5, -3)];
  for (const [place, block] of [[poor, 'macerator'], [lathe, 'lathe'], [compressor, 'compressor'], [second, 'forge_hammer'], [oldSmelter, 'steam_alloy_smelter']]) set(place, `frg:${block}[facing=south]`);
  set(first, 'frg:forge_hammer[facing=south,exit=east]');
  // A fornalha de ligas, com a turbina atras e um funil em cima.
  const [smelter, behind, hopper] = [at(4, 3), at(4, 4), [x + 4, y + 1, z + 3]];
  set(smelter, `${SMELTER}[facing=north]`);
  set(behind, `${TURBINE}[facing=north]`);
  steam(behind);
  set(hopper, 'minecraft:hopper');
  load(hopper, 0, STICK);
  load(hopper, 1, COPPER, 6);
  load(hopper, 2, TIN, 2);

  load(poor, 0, 'frg:poor_native_copper', 40);
  load(lathe, 0, 'frg:steel_ingot', 2);
  load(compressor, 0, COPPER, 9);
  load(first, 0, 'frg:pig_iron_ingot', 2);
  load(oldSmelter, 0, TIN);
  load(oldSmelter, 1, COPPER, 3);
  steam(oldSmelter);
  charge(poor, lathe, compressor, first, second);
  game.give(['frg:normal_native_copper', 2], ['frg:rich_native_copper', 1]);
  game.click(macerator, STICK);
  wait(5);
  const put = (item, to) => { call(['click-slot', game.slots().find((seen) => seen.item === item).slot]); call(['click-slot', to]); wait(3); };
  put('frg:normal_native_copper', FIRST);
  game.press(SCREEN, DIAL);
  wait(4);
  picture('macerator');
  game.until(() => !slot(FIRST)?.item && !game.isLit(macerator), 200);
  put('frg:rich_native_copper', FIRST);
  call(['close']);
  wait(25);
  command(`tp @s ${x + 0.5} ${y} ${z} 0 35`);
  wait(5);
  view('line');
  command(`tp @s ${x + 0.5} ${y} ${z} 180 25`);
  wait(5);
  view('others');

  for (let round = 0; round < 3; round += 1) { game.sprint(550); charge(poor, lathe, compressor, first, second); steam(turbine); }
  const made = held(chest);
  check('dois minerios normais e um rico viram quatro lingotes de cobre no bau, sem passar pela mao', made[0]?.join() === `${COPPER},4` && !Object.keys(held(macerator)).length && !Object.keys(held(furnace)).length, { bau: made, triturador: held(macerator), forno: held(furnace) });
  const crushed = held(poor)[1] ?? [null, 0];
  check('quarenta minerios pobres dao um triturado em perto de metade das vezes', crushed[0] === 'frg:crushed_native_copper' && crushed[1] >= 8 && crushed[1] <= 32 && !held(poor)[0], crushed);
  check('cada lingote de aco da duas hastes no torno', held(lathe)[1]?.join() === 'frg:steel_rod,4' && !held(lathe)[0], held(lathe));
  check('nove lingotes de cobre viram um bloco no compressor', held(compressor)[1]?.join() === 'minecraft:copper_block,1', held(compressor));
  check('o ferro-gusa vira aco em dois martelos encostados, sem bigorna', held(second)[1]?.join() === 'frg:steel_ingot,2' && !Object.keys(held(first)).length, { primeiro: held(first), segundo: held(second) });
  check('a fornalha a vapor faz a mesma liga que a eletrica', held(oldSmelter)[2]?.join() === `${BRONZE},4`, held(oldSmelter));
  check('o funil separa os dois metais e guarda o graveto, e saem oito bronzes', held(smelter)[2]?.join() === `${BRONZE},8` && held(hopper)[0]?.join() === `${STICK},1` && Object.keys(held(hopper)).length === 1, { fornalha: held(smelter), funil: held(hopper) });

  // O molde fica na maquina.
  command(`tp @s ${x + 3.5} ${y} ${z + 1} 0 40`);
  wait(5);
  set(hopper, 'minecraft:air');
  game.give([DUST, 2], [MOLD, 1]);
  steam(behind);
  game.click(smelter, STICK);
  wait(5);
  call(['click-slot', FIRST + 2, 'shift']);
  put(MOLD, FIRST);
  put(DUST, FIRST + 1);
  game.until(() => game.isLit(smelter), 60);
  game.press(SCREEN, DIAL);
  wait(4);
  picture('smelter');
  call(['close']);
  game.sprint(340);
  const tubes = held(smelter);
  check('dois pos de vidro viram dois tubos, e o molde continua la', tubes[2]?.join() === `${TUBE},2` && tubes[0]?.join() === `${MOLD},1` && !tubes[1], tubes);

  // O mundo reaberto lembra a saida.
  load(macerator, 0, 'frg:normal_native_copper');
  steam(turbine);
  game.reopen();
  game.sprint(320);
  check('mundo reaberto, a fila continua e o quinto lingote chega ao bau', held(chest)[0]?.join() === `${COPPER},5` && exit(macerator) === 'east', { bau: held(chest), saida: exit(macerator) });

  command('gamemode creative');
  command('clear @s');
  for (const item of [...MACHINES, 'copper_double_wire', 'copper_quadruple_wire', 'copper_wire']) call(['give', full(item), 1]);
  for (const [dx, wire] of [[-1, 'copper_wire'], [0, 'copper_double_wire'], [1, 'copper_quadruple_wire']]) for (const dz of [-1, 0]) set([x + dx, y, z + dz], `frg:${wire}`);
  // O bocal, em cima, na frente de quem olha e escondido.
  for (const [dx, exits] of [[-3, 'up'], [3, 'south']]) set([x + dx, y, z - 1], `frg:lathe[facing=${exits === 'up' ? 'south' : 'east'},exit=${exits}]`);
  command(`tp @s ${x + 0.5} ${y} ${z + 2.5} 180 40`);
  wait(20);
  view('wires');
  call(['open-inventory']);
  wait(10);
  picture('items');
  call(['close']);
}, { draws: true });
