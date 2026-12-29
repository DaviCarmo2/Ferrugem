// A borracha feita por maquinas, no jogo de verdade: a bomba e as tres maquinas na bancada, o latex
// que sai da tora e passa de uma maquina a outra encostada ate virar borracha crua, a borracha
// derretida que cobre o cabo na montadora, e os tanques que voltam cheios ao reabrir o mundo. Grava
// imagens.
// Uso: node tools/ingame/rubber-line.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { RECIPES, full } from './bench.mjs';
import { play } from './harness.mjs';

const ORDER = ['tin_rotor', 'tin_rotor', 'tin_rotor', 'tin_rotor', ...Array(6).fill('rubber_ring'), ...Array(3).fill('bronze_normal_pipe'), ...Array(3).fill('lv_electric_pump'), 'extractor', 'chemical_reactor', 'fluid_solidifier'];
const [TURBINE, CABLE, EXTRACTOR, REACTOR, SOLIDIFIER, ASSEMBLER, STICK] = ['steam_turbine', 'tin_cable', 'extractor', 'chemical_reactor', 'fluid_solidifier', 'assembler', 'minecraft:stick'].map(full);
const [RAW, INGOT, WIRE, MOTOR, CONVEYOR, PUMP, RESIN] = ['raw_rubber', 'rubber_ingot', 'tin_wire', 'lv_electric_motor', 'lv_conveyor_module', 'lv_electric_pump', 'sticky_resin'].map(full);
const [LOG, SULFUR, ASH, BUCKET] = ['minecraft:jungle_log', 'sulfur_powder', 'wood_ash', 'minecraft:bucket'].map(full);
const [LATEX, MOLTEN] = ['latex_bucket', 'rubber_bucket'].map(full);
// Medidas da tela, em src/panel.rs e src/electric.rs.
const SCREEN = [176, 166];
const DIAL = { small: [88, 61], large: [96, 61] };
const FIRST = 300;

await play('rubber-line', (game, [x, y, z]) => {
  const { call, check, command, count, wait } = game;
  const set = (at, block) => { command(`setblock ${at.join(' ')} ${block}`); wait(3); };
  const picture = (what) => call(['screenshot', join(game.home, `rubber-line-${what}-${game.stamp}.png`)]);
  const read = (at, path) => (command(`data get block ${at.join(' ')} ${path}`).chat ?? []).join(' ').match(/block data: (.*)/)?.[1];
  const number = (at, path) => Number(/-?\d+/.exec(read(at, path) ?? '')?.[0] ?? NaN);
  /** O liquido e a quantidade do tanque numero `index`. */
  const tank = (at, index) => {
    const seen = read(at, `fluids[${index}]`) ?? '';
    const mb = Number(/Amount: (\d+)/.exec(seen)?.[1] ?? 0);
    return [mb ? /Fluid: "([^"]+)"/.exec(seen)?.[1] : null, mb];
  };
  const slot = (at) => (call(['screen']).slots ?? []).find((seen) => seen.slot === at);
  const open = (at) => { game.click(at, STICK); wait(5); };
  const close = () => { call(['close']); wait(5); };
  const take = (at) => { call(['click-slot', at, 'shift']); wait(3); };
  /** Cheia de energia, para a conta ser so de tempo. */
  const charge = (...machines) => { for (const at of machines) command(`data merge block ${at.join(' ')} {Energy:2048}`); };
  const drop = (item, to, amount) => {
    const from = game.slots().find((seen) => seen.item === item).slot;
    call(['click-slot', from]);
    for (let left = amount; left > 0; left -= 1) call(['click-slot', to, 'right']);
    if (call(['menu']).carried?.item) call(['click-slot', from]);
    wait(3);
  };
  const turn = (dial, at, circuit) => { while (number(at, 'Circuit') !== circuit) { game.press(SCREEN, dial); wait(4); } };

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
  check('rotor, anel, cano e bomba dao o extrator, o reator e o solidificador', !broken.length && !cheated.length && [EXTRACTOR, REACTOR, SOLIDIFIER].every((item) => count(item) === 1), { broken, cheated });

  // As tres lado a lado, com o cabo atras e uma turbina em cada ponta.
  command('clear @s');
  command(`tp @s ${x + 1.5} ${y} ${z + 0.5} 0 30`);
  wait(5);
  game.give([EXTRACTOR, 1], [REACTOR, 1], [SOLIDIFIER, 1], [ASSEMBLER, 1], [CABLE, 6], [STICK, 1]);
  const [extractor, reactor, solidifier] = [0, 1, 2].map((dx) => [x + dx, y, z + 3]);
  const assembler = [x + 3, y, z - 3];
  for (const [at, item] of [[extractor, EXTRACTOR], [reactor, REACTOR], [solidifier, SOLIDIFIER]]) { call(['place', ...at, '--item', item]); wait(3); }
  for (const dx of [0, 1, 2]) set([x + dx, y, z + 4], CABLE);
  const turbines = [[x - 1, y, z + 4, 'east'], [x + 3, y, z + 4, 'west']];
  for (const [tx, ty, tz, facing] of turbines) { set([tx, ty, tz], `${TURBINE}[facing=${facing}]`); command(`data merge block ${tx} ${ty} ${tz} {fluids:[{Fluid:"frg:steam",Amount:16000}]}`); }
  wait(100);
  const energy = [extractor, reactor, solidifier].map((at) => number(at, 'Energy'));
  check('as duas turbinas carregam as tres maquinas pelo mesmo cabo', energy.every((stored) => stored > 300), energy);

  // Uma tora. O latex passa sozinho para o reator, que o aceita.
  game.give([LOG, 2], [SULFUR, 2], [LATEX, 1]);
  open(extractor);
  drop(LOG, FIRST, 1);
  wait(20);
  const going = game.isLit(extractor);
  charge(extractor);
  game.press(SCREEN, DIAL.small, 'right');
  wait(4);
  game.press(SCREEN, DIAL.small);
  wait(4);
  picture('extractor');
  close();
  game.until(() => { charge(extractor); return tank(reactor, 0)[1] > 0; }, 700);
  wait(10);
  check('uma tora da selva da 250 mB de latex, que passam sozinhos ao reator', going && tank(reactor, 0).join() === 'frg:latex,250' && tank(extractor, 0)[1] === 0, { going, reator: tank(reactor, 0), extrator: tank(extractor, 0) });

  // O balde enche o que falta.
  game.click(reactor, LATEX);
  wait(5);
  check('o balde de latex entra no reator', tank(reactor, 0).join() === 'frg:latex,1250' && count(BUCKET) === 1, { reator: tank(reactor, 0), baldes: count(BUCKET) });
  open(reactor);
  drop(SULFUR, FIRST, 2);
  game.until(() => game.isLit(reactor), 60);
  charge(reactor, solidifier);
  picture('reactor');
  game.until(() => number(solidifier, 'fluids[0].Amount') > 0 || game.isLit(solidifier), 300);
  const left = { latex: tank(reactor, 0), enxofre: slot(FIRST)?.count };
  check('um enxofre e um balde de latex viram vulcanizado, e o resto espera', left.latex.join() === 'frg:latex,250' && left.enxofre === 1 && !game.isLit(reactor), left);
  close();
  open(solidifier);
  game.until(() => slot(301)?.item === RAW, 300);
  picture('solidifier');
  check('o vulcanizado passa ao solidificador e sai como quatro borrachas cruas', slot(301)?.item === RAW && slot(301)?.count === 4, slot(301));
  take(301);
  close();

  // Resina: duas por balde, em vez de uma na panela.
  game.give([LATEX, 1], [ASH, 1]);
  game.click(solidifier, LATEX);
  wait(5);
  open(solidifier);
  drop(ASH, FIRST, 1);
  charge(solidifier);
  game.until(() => { charge(solidifier); return slot(301)?.item === RESIN; }, 400);
  check('cinza e um balde de latex dao duas resinas', slot(301)?.item === RESIN && slot(301)?.count === 2, slot(301));
  take(301);
  close();

  // Borracha derretida: nenhuma vizinha a aceita, entao ela fica, e o balde a leva.
  command('clear @s');
  game.give([STICK, 1], [ASSEMBLER, 1], [INGOT, 14], [BUCKET, 2], [WIRE, 1], [CABLE, 2], [MOTOR, 3], ['frg:bronze_normal_pipe', 1], ['frg:tin_screw', 1], ['frg:tin_rotor', 1], ['frg:rubber_ring', 2]);
  open(extractor);
  drop(INGOT, FIRST, 14);
  charge(extractor);
  game.until(() => tank(extractor, 0)[1] === 14 * 144, 300);
  picture('melted');
  close();
  check('catorze lingotes dao 2016 mB de borracha, que o reator nao aceita', tank(extractor, 0).join() === 'frg:rubber,2016' && tank(reactor, 0)[0] === 'frg:latex', { extrator: tank(extractor, 0), reator: tank(reactor, 0) });
  game.click(extractor, BUCKET);
  wait(5);
  game.click(extractor, BUCKET);
  wait(5);
  check('dois baldes a levam', count(MOLTEN) === 2 && tank(extractor, 0)[1] === 16, { baldes: count(MOLTEN), extrator: tank(extractor, 0) });

  // A montadora com o tanque.
  command(`tp @s ${x + 1.5} ${y} ${z - 0.5} 205 30`);
  wait(5);
  call(['place', ...assembler, '--item', ASSEMBLER]);
  wait(3);
  charge(assembler);
  game.click(assembler, MOLTEN);
  wait(5);
  open(assembler);
  drop(CABLE, FIRST, 1);
  drop(MOTOR, FIRST + 1, 2);
  wait(20);
  const idle = !game.isLit(assembler);
  turn(DIAL.large, assembler, 1);
  picture('assembler');
  game.until(() => { charge(assembler); return slot(309)?.item === CONVEYOR; }, 300);
  check('um cabo, dois motores e 864 mB de borracha dao a esteira no circuito 1', idle && slot(309)?.item === CONVEYOR && tank(assembler, 0).join() === 'frg:rubber,136', { idle, saida: slot(309), tanque: tank(assembler, 0) });
  take(309);
  drop(WIRE, FIRST, 1);
  wait(20);
  const short = !game.isLit(assembler);
  close();
  game.click(assembler, MOLTEN);
  wait(5);
  open(assembler);
  game.until(() => slot(309)?.item === CABLE, 300);
  check('com 136 mB o fio espera; com mais um balde, vira cabo', short && slot(309)?.item === CABLE && tank(assembler, 0).join() === 'frg:rubber,992', { short, saida: slot(309), tanque: tank(assembler, 0) });
  take(309);
  charge(assembler);
  for (const [item, at, amount] of [[CABLE, 0, 1], ['frg:bronze_normal_pipe', 1, 1], ['frg:tin_screw', 2, 1], ['frg:tin_rotor', 3, 1], ['frg:rubber_ring', 4, 2], [MOTOR, 5, 1]]) drop(item, FIRST + at, amount);
  game.until(() => { charge(assembler); return slot(309)?.item === PUMP; }, 300);
  check('e a bomba sai da montadora, sem gastar chave', slot(309)?.item === PUMP && slot(309)?.count === 1, slot(309));
  take(309);
  close();

  const before = [tank(assembler, 0), tank(reactor, 0), tank(extractor, 0)].map(String);
  game.reopen();
  const after = [tank(assembler, 0), tank(reactor, 0), tank(extractor, 0)].map(String);
  check('mundo reaberto, os tanques estao como antes', before.join() === after.join() && before[0] === 'frg:rubber,992', { before, after });

  command('gamemode creative');
  command('clear @s');
  for (const item of ['tin_screw', 'tin_ring', 'tin_rotor', 'rubber_ring', 'bronze_normal_pipe', 'lv_electric_pump', 'rubber_bucket', 'extractor', 'chemical_reactor']) call(['give', full(item), 1]);
  command(`tp @s ${x + 1.5} ${y + 1} ${z - 0.5} 0 25`);
  wait(20);
  picture('line');
  call(['open-inventory']);
  wait(10);
  picture('items');
  close();
}, { draws: true });
