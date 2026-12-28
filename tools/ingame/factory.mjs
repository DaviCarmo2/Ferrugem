// A dobradeira e a montadora, no jogo de verdade: pistoes, esteiras e bracos na bancada, as duas
// maquinas feitas com eles e ligadas a uma turbina cada, o circuito de cada receita, os itens
// repartidos pelos espacos e o trabalho que segue ao reabrir o mundo. Grava imagens.
// Uso: node tools/ingame/factory.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { RECIPES, full } from './bench.mjs';
import { play } from './harness.mjs';

const ORDER = [...Array(4).fill('lv_electric_piston'), ...Array(2).fill('lv_conveyor_module'), ...Array(2).fill('lv_robot_arm'), 'bender', 'assembler'];
const [TURBINE, CABLE, BENDER, ASSEMBLER, STICK] = ['steam_turbine', 'tin_cable', 'bender', 'assembler', 'minecraft:stick'].map(full);
const [INGOT, PLATE, CASING, MOTOR, TUBE] = ['steel_ingot', 'steel_plate', 'lv_machine_casing', 'lv_electric_motor', 'vacuum_tube'].map(full);
// Medidas da tela, em src/panel.rs e src/electric.rs.
const SCREEN = [176, 166];
const DIAL = { [BENDER]: [88, 61], [ASSEMBLER]: [96, 61] };
const FIRST = 300;
const OUTPUT = { [BENDER]: 301, [ASSEMBLER]: 309 };

await play('factory', (game, pos) => {
  const { call, check, command, count, wait } = game;
  const [x, y, z] = pos;
  const set = (at, block) => { command(`setblock ${at.join(' ')} ${block}`); wait(3); };
  const picture = (what) => call(['screenshot', join(game.home, `factory-${what}-${game.stamp}.png`)]);
  const read = (at, path) => (command(`data get block ${at.join(' ')} ${path}`).chat ?? []).join(' ').match(/block data: (.*)/)?.[1];
  const number = (at, path) => Number(/-?\d+/.exec(read(at, path) ?? '')?.[0] ?? NaN);
  const slot = (at) => (call(['screen']).slots ?? []).find((seen) => seen.slot === at);
  const stackOf = (item) => game.slots().find((seen) => seen.item === item);
  const open = (at) => { game.click(at, STICK); wait(5); };
  const close = () => { call(['close']); wait(5); };
  const take = (at) => { call(['click-slot', at, 'shift']); wait(3); };
  const steam = (at) => { command(`data merge block ${at.join(' ')} {fluids:[{Fluid:"frg:steam",Amount:16000}]}`); wait(2); };
  /** Poe `amount` de um item, um a um, e devolve o resto a mochila. */
  const drop = (item, to, amount) => {
    const from = stackOf(item).slot;
    call(['click-slot', from]);
    for (let left = amount; left > 0; left -= 1) call(['click-slot', to, 'right']);
    if (call(['menu']).carried?.item) call(['click-slot', from]);
    wait(3);
  };
  /** Clica no botao do circuito ate chegar ao numero. */
  const turn = (block, at, circuit) => { while (number(at, 'Circuit') !== circuit) { game.press(SCREEN, DIAL[block]); wait(4); } };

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
  check('quatro pistoes, duas esteiras e dois bracos dao a dobradeira e a montadora', !broken.length && !cheated.length && count(BENDER) === 1 && count(ASSEMBLER) === 1, { broken, cheated });

  // Duas linhas, cada uma com turbina, cabo e maquina.
  const line = (dz) => [[x - 1, y, z + dz], [x, y, z + dz], [x + 1, y, z + dz]];
  const lines = { [BENDER]: line(-3), [ASSEMBLER]: line(3) };
  command('clear @s');
  game.give([BENDER, 1], [ASSEMBLER, 1], [CABLE, 4], [STICK, 1]);
  for (const [block, [turbine, cable, machine]] of Object.entries(lines)) {
    command(`tp @s ${x + 0.5} ${y} ${z + 0.5} ${block === BENDER ? 180 : 0} 30`);
    wait(5);
    set(turbine, `${TURBINE}[facing=east]`);
    call(['place', ...machine, '--item', block]);
    wait(3);
    call(['place', ...cable, '--item', CABLE, '--sneak']);
    wait(3);
    steam(turbine);
  }
  const placed = Object.entries(lines).map(([block, [, cable, machine]]) => game.block(machine).includes(block) && /east\W+true/.test(game.block(cable)) && /west\W+true/.test(game.block(cable)));
  check('o cabo se liga a cada uma das maquinas novas', placed.every(Boolean), placed);

  // A dobradeira.
  const [bent, bender] = [lines[BENDER][0], lines[BENDER][2]];
  command(`tp @s ${x + 0.5} ${y} ${z + 0.5} 200 30`);
  wait(5);
  command('clear @s frg:tin_cable');
  game.give([INGOT, 3]);
  open(bender);
  drop(INGOT, FIRST, 3);
  wait(40);
  check('sem circuito a dobradeira nao comeca', slot(FIRST)?.count === 3 && !game.isLit(bender), slot(FIRST));
  turn(BENDER, bender, 1);
  wait(5);
  const going = { aceso: game.isLit(bender), lingotes: slot(FIRST)?.count };
  const from = [number(bender, 'Progress'), number(bender, 'Energy')];
  picture('bender');
  check('com o circuito 1 ela acende e gasta um lingote', going.aceso && going.lingotes === 2, { ...going, progresso: from[0], energia: from[1] });
  steam(bent);
  game.until(() => slot(OUTPUT[BENDER])?.count === 3, 400);
  check('tres lingotes de aco dao tres chapas', slot(OUTPUT[BENDER])?.item === PLATE && slot(OUTPUT[BENDER])?.count === 3 && !slot(FIRST)?.item, slot(OUTPUT[BENDER]));
  take(OUTPUT[BENDER]);
  close();

  // A montadora: os itens do motor em cinco espacos, com o cabo repartido em dois.
  const [spun, assembler] = [lines[ASSEMBLER][0], lines[ASSEMBLER][2]];
  command('clear @s');
  command(`tp @s ${x + 0.5} ${y} ${z + 0.5} -20 30`);
  wait(5);
  game.give([STICK, 1], [CABLE, 4], ['frg:iron_rod', 4], ['frg:magnetic_iron_rod', 2], ['frg:copper_wire', 10], [PLATE, 9], ['frg:glass_tube', 1], ['frg:resin_circuit_board', 1]);
  open(assembler);
  const motor = () => { for (const [item, at, amount] of [[CABLE, 0, 1], [CABLE, 8, 1], ['frg:iron_rod', 1, 2], ['frg:magnetic_iron_rod', 4, 1], ['frg:copper_wire', 6, 4]]) drop(item, FIRST + at, amount); };
  motor();
  game.until(() => game.isLit(assembler), 100);
  wait(10);
  picture('assembler');
  // A dica do circuito diz o que cada receita pede.
  game.press(SCREEN, DIAL[ASSEMBLER], 'right');
  wait(5);
  const back = number(assembler, 'Circuit');
  game.press(SCREEN, DIAL[ASSEMBLER]);
  wait(5);
  picture('recipes');
  const left = Array.from({ length: 9 }, (_, at) => slot(FIRST + at)?.count ?? 0);
  check('com tudo em cinco espacos, a montadora comeca o motor sem circuito, e gasta de cada um', left.every((amount) => !amount) && game.isLit(assembler), left);
  check('o clique direito volta o circuito, de 0 para 32', back === 32 && number(assembler, 'Circuit') === 0, back);
  steam(spun);
  game.until(() => slot(OUTPUT[ASSEMBLER])?.item === MOTOR, 400);
  check('e o motor sai', slot(OUTPUT[ASSEMBLER])?.item === MOTOR && slot(OUTPUT[ASSEMBLER])?.count === 1, slot(OUTPUT[ASSEMBLER]));
  take(OUTPUT[ASSEMBLER]);
  drop(PLATE, FIRST, 5);
  drop(PLATE, FIRST + 5, 4);
  wait(40);
  const idle = !game.isLit(assembler);
  turn(ASSEMBLER, assembler, 8);
  game.until(() => slot(OUTPUT[ASSEMBLER])?.item === CASING, 300);
  check('oito chapas so viram caixa com o circuito 8, e a nona fica', idle && slot(OUTPUT[ASSEMBLER])?.item === CASING && (slot(FIRST)?.count ?? 0) + (slot(FIRST + 5)?.count ?? 0) === 1, { idle, saida: slot(OUTPUT[ASSEMBLER]), sobra: [slot(FIRST)?.count, slot(FIRST + 5)?.count] });
  for (const at of [OUTPUT[ASSEMBLER], FIRST, FIRST + 5]) if (slot(at)?.item) take(at);
  steam(spun);
  turn(ASSEMBLER, assembler, 1);
  for (const [item, at, amount] of [['frg:glass_tube', 0, 1], ['frg:resin_circuit_board', 1, 1], ['frg:copper_wire', 2, 2]]) drop(item, FIRST + at, amount);
  game.until(() => slot(OUTPUT[ASSEMBLER])?.item === TUBE, 400);
  check('tubo, placa de resina e dois fios dao duas valvulas, sem prensa nem braco', slot(OUTPUT[ASSEMBLER])?.item === TUBE && slot(OUTPUT[ASSEMBLER])?.count === 2, slot(OUTPUT[ASSEMBLER]));
  take(OUTPUT[ASSEMBLER]);

  // Um motor pela metade, e o mundo reaberto.
  steam(spun);
  motor();
  game.until(() => number(assembler, 'Progress') > 20, 200);
  close();
  const before = { progresso: number(assembler, 'Progress'), circuito: number(assembler, 'Circuit'), receita: read(assembler, 'Recipe') };
  game.reopen();
  steam(spun);
  open(assembler);
  game.until(() => slot(OUTPUT[ASSEMBLER])?.item === MOTOR, 400);
  // As pecas ja tinham sido gastas: se o trabalho se perdesse, nao sairia motor.
  const after = { saida: slot(OUTPUT[ASSEMBLER]), circuito: number(assembler, 'Circuit') };
  check('mundo reaberto, a montadora termina o motor que estava pela metade', before.progresso > 20 && before.progresso < 100 && after.saida?.item === MOTOR && after.saida.count === 1 && after.circuito === 1, { before, after });
  close();

  command('gamemode creative');
  command('clear @s');
  for (const item of ['steel_small_gear', 'lv_electric_piston', 'lv_conveyor_module', 'lv_robot_arm', 'bender', 'assembler', 'wiremill', 'steam_turbine']) call(['give', full(item), 1]);
  command(`tp @s ${x + 0.5} ${y + 1} ${z - 0.5} 180 25`);
  wait(20);
  picture('line');
  call(['open-inventory']);
  wait(10);
  picture('items');
  close();
}, { draws: true });
