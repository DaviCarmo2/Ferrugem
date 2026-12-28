// Da cobaltita e da mica a turbina, no jogo de verdade: os dois minerios e o latao-cobalto no
// cadinho soprado, a chapa, o parafuso e o anel na bigorna, o rotor e a turbina na bancada, e ela
// movendo a trefila. Clica na tela e grava imagens.
// Uso: node tools/ingame/turbine.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { RECIPES, TOOLS, full } from './bench.mjs';
import { ENDINGS, SCREEN, STEPS, cell, solve } from './forging.mjs';
import { play } from './harness.mjs';
import { target } from './targets.mjs';

const [HAMMER, FLUX, STICK, MOLD] = ['frg:stone_hammer', 'frg:flux', 'minecraft:stick', 'frg:ceramic_ingot_mold'];
const [BELLOWS, FORGE, CRUCIBLE] = ['frg:bellows', 'frg:charcoal_forge', 'frg:crucible'];
const [BRASS, COBALT, SILICATE, ALLOY] = ['brass', 'cobalt', 'aluminium_silicate', 'cobalt_brass'].map((metal) => `frg:${metal}_ingot`);
const [DOUBLE, PLATE, SCREW, RING, ROTOR] = ['double_ingot', 'plate', 'screw', 'ring', 'rotor'].map((piece) => `frg:cobalt_brass_${piece}`);
const [TURBINE, MILL, CABLE] = ['frg:steam_turbine', 'frg:wiremill', 'frg:tin_cable'];
const [COPPER, WIRE] = ['minecraft:copper_ingot', 'frg:copper_wire'];
// O numero que o jogo da ao primeiro espaco de um menu, e a medida do botao de soldar.
const [MAIN, SECOND, HAMMER_SLOT, FLUX_SLOT] = [300, 301, 302, 303];
const OUTPUT = 309;
const WELD = [146, 54];
// Da tela da trefila, em src/panel.rs e src/wiremill.rs.
const [MILL_SCREEN, DIAL] = [[176, 166], [88, 61]];

await play('turbine', (game, pos) => {
  const { call, check, command, count, wait } = game;
  const [x, y, z] = pos;
  const set = (at, block) => { command(`setblock ${at.join(' ')} ${block}`); wait(3); };
  const slot = (number) => (call(['screen']).slots ?? []).find((seen) => seen.slot === number);
  const picture = (what) => call(['screenshot', join(game.home, `turbine-${what}-${game.stamp}.png`)]);
  const press = (at) => { game.press(SCREEN, at); wait(4); };
  const close = () => { call(['close']); wait(5); };
  const open = (at = pos) => { game.click(at, STICK); wait(5); };
  const read = (at, path) => (command(`data get block ${at.join(' ')} ${path}`).chat ?? []).join(' ').match(/block data: (.*)/)?.[1];
  const notice = () => read(pos, 'Notice')?.match(/"(\w+)"/)?.[1];
  const stackOf = (item) => game.slots().find((seen) => seen.item === item);
  const put = (item, to, button) => {
    call(['click-slot', stackOf(item).slot]);
    call(['click-slot', to, ...(button ? [button] : [])]);
    if (call(['menu']).carried?.item) call(['click-slot', stackOf(item)?.slot ?? game.slots().find((seen) => !seen.item).slot]);
    wait(3);
  };
  const take = (from) => { call(['click-slot', from, 'shift']); wait(5); };
  const now = () => { command('time query gametime'); wait(2); return Number(game.message(/time is (\d+)/i)?.[1]); };
  const hot = (item, degrees, amount = 1) => {
    command(`give @s ${item}[frg:heat={Temperature:${degrees}000000L,MeasuredAt:${now()}L}] ${amount}`);
    wait(5);
  };
  /** Bate a peca que esta na bigorna ate a receita `name` e devolve o que ficou nela. */
  const forge = (name, endings, choice) => {
    if (choice !== undefined) press(cell(choice));
    command('tick freeze');
    for (const step of solve(target(7, name), endings)) press(cell(STEPS[step][1]));
    const made = slot(MAIN);
    command('tick unfreeze');
    return made;
  };

  // Forja acesa, fole e cadinho em cima.
  const walls = [[x - 1, y, z], [x + 1, y, z], [x, y, z + 1], [x, y, z - 1]];
  const [pot, bellows] = [[x, y + 1, z], [x, y + 1, z + 1]];
  const coal = Array(5).fill('"minecraft:charcoal"').join(',');
  for (const wall of walls) set(wall, 'minecraft:stone');
  const metal = () => Number(read(pot, 'Metal') ?? 0) || 0;
  /** Derrete `load` em um cadinho novo. `soft` e o que derrete sem o fole. */
  const melt = (load, soft, wanted) => {
    set(pot, 'minecraft:air');
    set(pos, 'minecraft:stone');
    set(pos, `${FORGE}[lit=true]{DataVersion:1,Temperature:1340000,BurnTemperature:1350000,BurnTicks:1800,Lit:1b,Fuel:[${coal}]}`);
    set(pot, CRUCIBLE);
    game.give(...load);
    open(pot);
    let at = MAIN;
    for (const [item, amount] of load) for (let i = 0; i < amount; i += 1) { put(item, at, 'right'); at += 1; }
    close();
    if (soft) game.until(() => metal() === soft, 600);
    // Sem o fole a forja para nos 1350 graus, por mais que se espere.
    wait(soft ? 200 : 500);
    const still = metal();
    let pushes = 0;
    while (pushes < 40 && metal() !== wanted) { game.click(bellows, STICK); pushes += 1; wait(40); }
    return { still, pushes, metal: metal(), graus: Number(read(pot, 'Temperature')) / 1000 };
  };
  /** Enche um molde na saida do cadinho e o devolve. */
  const pour = () => {
    game.give([MOLD, 1]);
    open(pot);
    put(MOLD, OUTPUT);
    game.until(() => /Metal: ?144/.test(read(pot, 'Items') ?? ''), 400);
    return read(pot, 'Items') ?? '';
  };

  command(`tp @s ${x - 0.5} ${y + 1} ${z + 0.5}`);
  game.give([STICK, 6], [BELLOWS, 1]);
  call(['place', ...bellows, '--item', BELLOWS]);
  wait(5);
  command('gamemode survival');
  const cobalt = melt([['frg:rich_cobaltite', 3], ['frg:normal_cobaltite', 1]], 0, 150);
  const blue = pour();
  check('quatro cobaltitas dao 150 mB de cobalto, e so com o fole', cobalt.still === 0 && cobalt.metal === 150 && cobalt.graus >= 1495 && /"?cobalt"/.test(blue), { ...cobalt, itens: blue.slice(0, 200) });
  close();
  const silicate = melt([['frg:rich_mica', 7], ['frg:normal_mica', 1], ['frg:poor_mica', 1]], 0, 148);
  const pale = pour();
  check('nove micas dao 148 mB de silicato de aluminio', silicate.still === 0 && silicate.metal === 148 && silicate.graus >= 1540 && /"?aluminium_silicate/.test(pale), { ...silicate, itens: pale.slice(0, 200) });
  close();
  const blend = melt([[BRASS, 7], [COBALT, 1], [SILICATE, 1]], 1008, 1296);
  const green = pour();
  picture('cobalt-brass');
  check('sete latoes, um cobalto e um silicato dao latao-cobalto', blend.still === 1008 && blend.metal === 1296 && /"?cobalt_brass/.test(green), { ...blend, itens: green.slice(0, 200) });
  close();
  for (const at of [pot, bellows, pos, ...walls]) set(at, 'minecraft:air');
  command('kill @e[type=item]');
  command('clear @s');
  command(`tp @s ${x - 1.5} ${y} ${z + 0.5}`);
  wait(5);
  for (const [kind, item] of [['cobalt', COBALT], ['aluminium_silicate', SILICATE], ['cobalt_brass', ALLOY]]) {
    command(`clear @s ${MOLD}`);
    command(`give @s ${MOLD}[frg:mold={Kind:"${kind}",Metal:144,Temperature:0L,MeasuredAt:${now()}L}]`);
    wait(5);
    call(['select', MOLD]);
    game.use();
    check(`o molde de ${kind} da o lingote dele`, game.until(() => count(item) === 1, 40), count(item));
  }
  command('clear @s');

  // Na de bronze ele nao se forja; na de ferro forjado, sim.
  command(`give @s ${HAMMER}[minecraft:max_damage=8000] 1`);
  game.give([FLUX, 8], [STICK, 1]);
  const swap = (anvil) => { set(pos, 'minecraft:air'); set(pos, anvil); open(); put(HAMMER, HAMMER_SLOT); put(FLUX, FLUX_SLOT); };
  const leave = () => { for (const from of [MAIN, SECOND, HAMMER_SLOT, FLUX_SLOT]) if (slot(from)?.item) take(from); close(); };
  swap('frg:bronze_anvil');
  hot(ALLOY, 950);
  put(ALLOY, MAIN);
  press(cell(1));
  press(cell(STEPS.punch[1]));
  check('a bigorna de bronze nao basta', slot(MAIN)?.item === ALLOY && notice() === 'too_weak', notice());
  take(MAIN);
  command(`clear @s ${ALLOY}`);
  leave();
  swap('frg:wrought_iron_anvil');
  hot(ALLOY, 950, 2);
  put(ALLOY, MAIN);
  put(ALLOY, SECOND);
  press(WELD);
  const pair = slot(MAIN)?.item;
  const sheet = forge('cobalt_brass_sheet', ENDINGS.sheet);
  check('dois lingotes soldados viram a chapa', pair === DOUBLE && sheet?.item === PLATE && sheet.count === 1, { duplo: pair, chapa: sheet?.item, aviso: notice() });
  take(MAIN);
  for (const [choice, name, endings, result, amount] of [[0, 'cobalt_brass_screw_from_ingot', ENDINGS.screw, SCREW, 8], [1, 'cobalt_brass_ring_from_ingot', ENDINGS.sheet, RING, 4]]) {
    hot(ALLOY, 950);
    put(ALLOY, MAIN);
    if (!choice) picture('anvil');
    const made = forge(name, endings, choice);
    check(`um lingote da ${amount} de ${result.split('_').pop()}`, made?.item === result && made.count === amount, made ?? notice());
    take(MAIN);
  }
  leave();
  command('clear @s');

  // A bancada: dois rotores, a turbina e a trefila.
  const bench = [x, y, z - 2];
  set(pos, 'minecraft:air');
  set(bench, 'minecraft:crafting_table');
  command(`tp @s ${x - 1.5} ${y} ${z - 1.5}`);
  wait(5);
  const craft = (result, seen) => {
    const [, grid] = RECIPES[result];
    const missing = grid.map(([item, slots]) => [full(item), slots.length - count(full(item))]).filter(([, short]) => short > 0);
    game.give(...missing);
    game.click(bench);
    wait(4);
    for (const [item, slots] of grid) game.fill(full(item), slots);
    if (seen) picture(seen);
    game.craft();
    return { feitos: count(full(result)), ferramentas: grid.filter(([item]) => TOOLS.includes(item)).every(([item]) => count(full(item)) === 1), dado: missing.map(([item]) => item) };
  };
  craft('cobalt_brass_rotor', 'rotor');
  const rotors = craft('cobalt_brass_rotor');
  check('quatro chapas, o parafuso e o anel dao um rotor, e as tres ferramentas ficam', rotors.feitos === 2 && rotors.ferramentas, rotors);
  for (const tool of TOOLS) command(`clear @s ${full(tool)}`);
  const turbine = craft('steam_turbine', 'recipe');
  check('os rotores, o circuito, a carcaca, os motores, os canos e o cabo dao a turbina', turbine.feitos === 1 && !turbine.dado.includes(ROTOR) && count(ROTOR) === 0, turbine);
  const mill = craft('wiremill');
  check('e a trefila sai da mesma bancada', mill.feitos === 1, mill);

  // As duas vao ao chao, com um cabo no meio.
  command('clear @s frg:tin_cable');
  game.give([CABLE, 1], [COPPER, 2], [STICK, 1]);
  set(bench, 'minecraft:air');
  const line = [[x - 1, y, z - 3], [x, y, z - 3], [x + 1, y, z - 3]];
  command(`tp @s ${x + 0.5} ${y} ${z - 0.5} 180 35`);
  wait(5);
  for (const [at, item] of [[line[0], TURBINE], [line[2], MILL]]) { call(['place', ...at, '--item', item]); wait(5); }
  check('postas a mao, as duas ficam no mundo', game.block(line[0]).includes(TURBINE) && game.block(line[2]).includes(MILL) && count(TURBINE) + count(MILL) === 0);
  // A frente da turbina, por onde a energia sai, tem de olhar para o cabo.
  set(line[0], 'minecraft:air');
  set(line[0], `${TURBINE}[facing=east]`);
  call(['place', ...line[1], '--item', CABLE, '--sneak']);
  wait(5);
  game.click(line[2], STICK);
  wait(5);
  put(COPPER, MAIN);
  // A trefila so comeca com o circuito 1 escolhido na tela.
  game.press(MILL_SCREEN, DIAL);
  wait(4);
  close();
  command(`data merge block ${line[0].join(' ')} {fluids:[{Fluid:"frg:steam",Amount:8000}]}`);
  wait(40);
  picture('running');
  const wires = game.until(() => (read(line[2], 'Items') ?? '').includes(WIRE), 1_200);
  check('com vapor, a turbina move a trefila, que tira fio do cobre', !!wires, { itens: read(line[2], 'Items'), energia: read(line[2], 'Energy') });

  command('gamemode creative');
  command('clear @s');
  for (const item of ['frg:poor_cobaltite', 'frg:normal_cobaltite', 'frg:rich_cobaltite', 'frg:small_cobaltite', 'frg:cobaltite_ore', 'frg:poor_mica', 'frg:normal_mica', 'frg:rich_mica', 'frg:small_mica', 'frg:mica_ore',
    COBALT, SILICATE, ALLOY, DOUBLE, PLATE, SCREW, RING, ROTOR, TURBINE, MILL]) call(['give', item, 1]);
  call(['open-inventory']);
  wait(10);
  picture('items');
  close();
}, { draws: true });
