// Do aco negro ao azul e as pecas pequenas da prensa, no jogo de verdade: prata de lei, aco azul
// fraco e liga vermelha no cadinho, solda, haste longa e mola, pinos, parafusos, engrenagens, lima e
// cinzel. Clica na tela e grava imagens.
// Uso: node tools/ingame/blue-steel.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { ENDINGS, SCREEN, STEPS, cell, solve } from './forging.mjs';
import { play } from './harness.mjs';
import { target } from './targets.mjs';

const HAMMER = 'frg:stone_hammer';
const FLUX = 'frg:flux';
const STICK = 'minecraft:stick';
const MOLD = 'frg:ceramic_ingot_mold';
const BELLOWS = 'frg:bellows';
const FORGE = 'frg:charcoal_forge';
const CRUCIBLE = 'frg:crucible';
const [COPPER, GOLD, REDSTONE] = ['minecraft:copper_ingot', 'minecraft:gold_ingot', 'minecraft:redstone'];
const [SILVER, STERLING, BISMUTH, BRASS, WROUGHT, STEEL, BLACK] = ['silver', 'sterling_silver', 'bismuth_bronze', 'brass', 'wrought_iron', 'steel', 'black_steel'].map((metal) => `frg:${metal}_ingot`);
const [WEAK, HIGH, INGOT, ROD, LONG, SPRING] = ['weak_blue_steel_ingot', 'high_carbon_blue_steel_ingot', 'blue_steel_ingot', 'blue_steel_rod', 'blue_steel_long_rod', 'blue_steel_spring'].map((item) => `frg:${item}`);

// Medidas da tela, em src/anvil.rs, e o numero que o jogo da ao primeiro espaco de um menu.
const [MAIN, SECOND, HAMMER_SLOT, FLUX_SLOT] = [300, 301, 302, 303];
const OUTPUT = 309;
const WELD = [146, 54];
/** Receita, de que peca, graus, golpes, a escolha na bigorna e o que sai. */
const PIECES = [
  ['copper_file_head', COPPER, 1000, 'file', 9, 'copper_file_head', 1],
  ['copper_chisel_head', COPPER, 1000, 'chisel', 10, 'copper_chisel_head', 1],
  ['bronze_rod', 'frg:bronze_ingot', 850, 'rod', 4, 'bronze_rod', 2],
  ['bismuth_bronze_screw_from_ingot', 'frg:bismuth_bronze_ingot', 850, 'screw', 5, 'bismuth_bronze_screw', 8],
  ['black_steel_rod', BLACK, 1300, 'rod', 4, 'black_steel_rod', 2],
  ['gold_rod', GOLD, 950, 'rod', undefined, 'gold_rod', 2],
  ['iron_rod', 'minecraft:iron_ingot', 1300, 'rod', undefined, 'iron_rod', 2],
  ['gold_small_spring', 'frg:gold_rod', 950, 'spring', undefined, 'gold_small_spring', 1],
  ['brass_bolt_from_ingot', BRASS, 850, 'bolt', 0, 'brass_bolt', 8],
  ['brass_small_gear', BRASS, 850, 'gear', 1, 'brass_small_gear', 1],
  ['wrought_iron_bolt_from_ingot', WROUGHT, 1300, 'bolt', 4, 'wrought_iron_bolt', 8],
  ['wrought_iron_small_gear', WROUGHT, 1300, 'gear', 5, 'wrought_iron_small_gear', 1],
  ['steel_bolt_from_ingot', STEEL, 1300, 'bolt', 5, 'steel_bolt', 8],
  ['steel_screw_from_ingot', STEEL, 1300, 'screw', 6, 'steel_screw', 8],
];

await play('blue-steel', (game, pos) => {
  const { call, check, command, count, wait } = game;
  const [x, y, z] = pos;
  const set = (at, block) => { command(`setblock ${at.join(' ')} ${block}`); wait(3); };
  const slot = (number) => (call(['screen']).slots ?? []).find((seen) => seen.slot === number);
  const picture = (what) => call(['screenshot', join(game.home, `blue-steel-${what}-${game.stamp}.png`)]);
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
  const strike = (names) => { for (const name of names) press(cell(STEPS[name][1])); };
  const now = () => { command('time query gametime'); wait(2); return Number(game.message(/time is (\d+)/i)?.[1]); };
  const hot = (item, degrees, amount = 1) => {
    command(`give @s ${item}[frg:heat={Temperature:${degrees}000000L,MeasuredAt:${now()}L}] ${amount}`);
    wait(5);
  };
  /** Bate a peca que esta na bigorna ate a receita `name` e devolve o que ficou nela. */
  const forge = (name, endings, choice) => {
    if (choice !== undefined) press(cell(choice));
    command('tick freeze');
    strike(solve(target(7, name), endings));
    const made = slot(MAIN);
    command('tick unfreeze');
    return made;
  };
  const weldPair = (first, second = first) => { put(first, MAIN); put(second, SECOND); press(WELD); };
  const ready = () => { put(HAMMER, HAMMER_SLOT); put(FLUX, FLUX_SLOT); };

  // Forja acesa, fole e cadinho em cima.
  const walls = [[x - 1, y, z], [x + 1, y, z], [x, y, z + 1], [x, y, z - 1]];
  const [pot, bellows] = [[x, y + 1, z], [x, y + 1, z + 1]];
  const coal = Array(5).fill('"minecraft:charcoal"').join(',');
  for (const wall of walls) set(wall, 'minecraft:stone');
  /** Acende a forja, poe um cadinho novo e derrete nele `load`. Sem o fole, so `soft` derrete. */
  const melt = (load, wanted, soft = wanted) => {
    set(pot, 'minecraft:air');
    set(pos, 'minecraft:stone');
    set(pos, `${FORGE}[lit=true]{DataVersion:1,Temperature:1340000,BurnTemperature:1350000,BurnTicks:1800,Lit:1b,Fuel:[${coal}]}`);
    set(pot, CRUCIBLE);
    game.give(...load.map(([item, amount]) => [item, amount]));
    open(pot);
    let at = MAIN;
    for (const [item, amount] of load) for (let i = 0; i < amount; i += 1) { put(item, at, 'right'); at += 1; }
    close();
    game.until(() => Number(read(pot, 'Metal')) === soft, 600);
    if (soft === wanted) return undefined;
    // Sem o fole a forja para nos 1350 graus, por mais que se espere.
    wait(300);
    const still = { metal: Number(read(pot, 'Metal')), graus: Number(read(pot, 'Temperature')) / 1000 };
    let pushes = 0;
    while (pushes < 40 && Number(read(pot, 'Metal')) !== wanted) {
      game.click(bellows, STICK);
      pushes += 1;
      wait(40);
    }
    return { still, pushes, metal: Number(read(pot, 'Metal')), graus: Number(read(pot, 'Temperature')) / 1000 };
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

  // Cobre e prata; redstone e cobre; e o aco azul fraco, que pede o fole.
  melt([[COPPER, 1], [SILVER, 2]], 432);
  const sterling = pour();
  check('um cobre e duas pratas dao prata de lei', /"?sterling_silver/.test(sterling), sterling.slice(0, 200));
  close();
  melt([[REDSTONE, 4], [COPPER, 1]], 720);
  const red = pour();
  check('quatro redstones e um cobre dao liga vermelha', /"?red_alloy/.test(red), red.slice(0, 200));
  close();
  const weak = melt([[BLACK, 4], [STEEL, 2], [BISMUTH, 1], [STERLING, 1]], 1152, 288);
  const blue = pour();
  picture('weak-blue-steel');
  check('aco negro, aco, bronze de bismuto e prata de lei dao aco azul fraco, com o fole', weak.still.metal === 288 && weak.metal === 1152 && weak.graus >= 1540 && /"?weak_blue_steel/.test(blue), { ...weak, itens: blue.slice(0, 200) });
  close();
  for (const at of [pot, bellows, pos, ...walls]) set(at, 'minecraft:air');
  command('kill @e[type=item]');
  command('clear @s');
  command(`tp @s ${x - 1.5} ${y} ${z + 0.5}`);
  wait(5);
  for (const [kind, item] of [['sterling_silver', STERLING], ['weak_blue_steel', WEAK], ['red_alloy', 'frg:red_alloy_ingot'], ['blue_steel', INGOT]]) {
    command(`clear @s ${MOLD}`);
    command(`give @s ${MOLD}[frg:mold={Kind:"${kind}",Metal:144,Temperature:0L,MeasuredAt:${now()}L}]`);
    wait(5);
    call(['select', MOLD]);
    game.use();
    const came = game.until(() => count(item) === 1, 40);
    check(`o molde de ${kind} da o lingote dele`, came, { lingotes: count(item), servidor: command(`clear @s ${item} 0`).chat?.join(' ').slice(0, 120), avisos: call(['messages', 6]).chat });
  }
  command('clear @s');

  // A bigorna de aco negro solda e bate o primeiro aco azul.
  command(`give @s ${HAMMER}[minecraft:max_damage=8000] 1`);
  game.give([FLUX, 32], [STICK, 1]);
  const swap = (anvil) => { set(pos, 'minecraft:air'); set(pos, anvil); open(); ready(); };
  const leave = () => { for (const from of [MAIN, SECOND, HAMMER_SLOT, FLUX_SLOT]) if (slot(from)?.item) take(from); close(); };
  swap('frg:black_steel_anvil');
  hot(WEAK, 1300);
  hot(BLACK, 1300);
  weldPair(WEAK, BLACK);
  const welded = slot(MAIN)?.item;
  check('aco azul fraco e aco negro se soldam em aco azul de alto carbono', welded === HIGH && !slot(SECOND)?.item, { peca: welded, aviso: notice() });
  take(MAIN);
  command(`clear @s ${HIGH}`);
  hot(HIGH, 1300);
  put(HIGH, MAIN);
  const steel = forge('blue_steel_ingot', ENDINGS.sheet);
  check('tres batidas dao o aco azul', steel?.item === INGOT, steel?.item ?? notice());
  take(MAIN);
  command(`clear @s ${INGOT}`);

  // As pecas pequenas, cada uma do lingote ou da haste dela.
  const made = PIECES.map(([name, input, degrees, ending, choice, result, amount]) => {
    hot(input, degrees);
    put(input, MAIN);
    if (name === 'steel_screw_from_ingot') picture('choices');
    const piece = forge(name, ENDINGS[ending], choice);
    take(MAIN);
    command('clear @s #c:rods');
    // A etiqueta das hastes leva junto o graveto que abre a bigorna.
    game.give([STICK, 1]);
    for (const item of [input, `frg:${result}`]) command(`clear @s ${item}`);
    return { ok: piece?.item === `frg:${result}` && piece.count === amount, name, saiu: piece?.item, quantos: piece?.count };
  });
  check(`as ${PIECES.length} pecas pequenas saem da bigorna, na quantidade do pack`, made.every(({ ok }) => ok), made.filter(({ ok }) => !ok));
  for (const [metal, degrees] of [['gold', 950], ['red_alloy', 710]]) {
    const ingot = metal === 'gold' ? GOLD : `frg:${metal}_ingot`;
    hot(ingot, degrees, 2);
    weldPair(ingot);
    const pair = slot(MAIN)?.item;
    const sheet = forge(`${metal}_sheet`, ENDINGS.sheet);
    check(`dois lingotes de ${metal} soldados viram a chapa`, pair === `frg:${metal}_double_ingot` && sheet?.item === `frg:${metal}_plate`, { duplo: pair, chapa: sheet?.item, aviso: notice() });
    take(MAIN);
    command(`clear @s frg:${metal}_plate`);
  }
  hot(INGOT, 1300);
  put(INGOT, MAIN);
  strike(['draw']);
  check('a haste de aco azul pede uma bigorna melhor', slot(MAIN)?.item === INGOT && notice() === 'too_weak', notice());
  take(MAIN);
  command(`clear @s ${INGOT}`);
  leave();

  // Na de aco vermelho: haste, haste longa e mola.
  swap('frg:red_steel_anvil');
  hot(INGOT, 1300);
  put(INGOT, MAIN);
  const rods = forge('blue_steel_rod', ENDINGS.rod);
  check('na de aco vermelho, o lingote vira duas hastes', rods?.item === ROD && rods.count === 2, rods);
  take(MAIN);
  command(`clear @s ${ROD}`);
  hot(ROD, 1300, 2);
  weldPair(ROD);
  check('duas hastes soldadas dao a haste longa', slot(MAIN)?.item === LONG && !slot(SECOND)?.item, { peca: slot(MAIN)?.item, aviso: notice() });
  const spring = forge('blue_steel_spring', ENDINGS.spring);
  check('que se dobra na mola da prensa', spring?.item === SPRING, spring?.item ?? notice());
  leave();
  command('clear @s');
  for (const item of [SILVER, STERLING, WEAK, HIGH, INGOT, 'frg:red_alloy_ingot', 'frg:red_alloy_double_ingot', 'frg:red_alloy_plate', 'frg:red_alloy_wire', 'frg:gold_double_ingot', 'frg:gold_plate', ROD, LONG, SPRING, ...PIECES.map(([, , , , , result]) => `frg:${result}`),
    'frg:copper_file', 'frg:copper_chisel', 'frg:bronze_mortar', 'frg:fluid_pipe', 'frg:steel_mechanical_pump', 'frg:brass_hand', 'frg:electron_tube']) call(['give', item, 1]);
  call(['open-inventory']);
  wait(10);
  picture('items');
  call(['close']);
}, { draws: true });
