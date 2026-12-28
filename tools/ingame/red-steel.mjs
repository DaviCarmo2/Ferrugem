// Do aco negro ao vermelho, no jogo de verdade: ouro rosa, liga de estanho e aco vermelho fraco no
// cadinho, solda na bigorna de aco negro, e a bigorna e as ferramentas de aco vermelho. Passa tambem
// pelas hastes de aco e pelas chapas de estanho. Clica na tela e grava imagens.
// Uso: node tools/ingame/red-steel.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { ENDINGS, SCREEN, STEPS, cell, solve } from './forging.mjs';
import { play } from './harness.mjs';
import { target } from './targets.mjs';

const HAMMER = 'frg:stone_hammer';
const FLUX = 'frg:flux';
const STICK = 'minecraft:stick';
const TABLE = 'minecraft:crafting_table';
const MOLD = 'frg:ceramic_ingot_mold';
const BELLOWS = 'frg:bellows';
const FORGE = 'frg:charcoal_forge';
const CRUCIBLE = 'frg:crucible';
const [COPPER, GOLD, BRASS, TIN, STEEL, IRON] = ['minecraft:copper_ingot', 'minecraft:gold_ingot', 'frg:brass_ingot', 'frg:tin_ingot', 'frg:steel_ingot', 'frg:wrought_iron_ingot'];
const [ROSE, WEAK, BLACK, HIGH] = ['frg:rose_gold_ingot', 'frg:weak_red_steel_ingot', 'frg:black_steel_ingot', 'frg:high_carbon_red_steel_ingot'];
const [INGOT, DOUBLE, PLATE, DOUBLE_PLATE, ANVIL] = ['ingot', 'double_ingot', 'plate', 'double_plate', 'anvil'].map((part) => `frg:red_steel_${part}`);
const TOOLS = ['pickaxe', 'axe', 'shovel', 'hoe'];
/** Durabilidade no TerraFirmaGreg: 1560 vezes 5. */
const USES = { red_steel: 7800 };

// Medidas da tela, em src/anvil.rs, e o numero que o jogo da ao primeiro espaco de um menu.
const [MAIN, SECOND, HAMMER_SLOT, FLUX_SLOT] = [300, 301, 302, 303];
const OUTPUT = 309;
const WELD = [146, 54];

await play('red-steel', (game, pos) => {
  const { call, check, command, count, wait } = game;
  const [x, y, z] = pos;
  const set = (at, block) => { command(`setblock ${at.join(' ')} ${block}`); wait(3); };
  const slot = (number) => (call(['screen']).slots ?? []).find((seen) => seen.slot === number);
  const picture = (what) => call(['screenshot', join(game.home, `red-steel-${what}-${game.stamp}.png`)]);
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
  const bonus = (made) => /forging_bonus["\s:=]*4/.test(made?.components ?? '');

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

  melt([[COPPER, 1], [GOLD, 4]], 720);
  const rose = pour();
  check('um cobre e quatro ouros dao ouro rosa no cadinho', /"?rose_gold/.test(rose), rose.slice(0, 200));
  close();

  const alloy = melt([[TIN, 1], [IRON, 1]], 288, 144);
  check('a 1350 graus so o estanho derrete', alloy.still.metal === 144, alloy.still);
  const cano = pour();
  check('com o fole, estanho e ferro dao liga de estanho', alloy.metal === 288 && /"?tin_alloy/.test(cano), { ...alloy, itens: cano.slice(0, 200) });
  close();

  const weak = melt([[BLACK, 4], [STEEL, 2], [BRASS, 1], [ROSE, 1]], 1152, 288);
  check('a 1350 graus so o latao e o ouro rosa derretem', weak.still.metal === 288, weak.still);
  const red = pour();
  picture('weak-red-steel');
  check('aco negro, aco, latao e ouro rosa dao aco vermelho fraco, que vai ao molde', weak.metal === 1152 && weak.graus >= 1540 && /"?weak_red_steel/.test(red), { ...weak, itens: red.slice(0, 200) });
  close();
  for (const at of [pot, bellows, pos, ...walls]) set(at, 'minecraft:air');
  command('kill @e[type=item]');
  command('clear @s');
  command(`tp @s ${x - 1.5} ${y} ${z + 0.5}`);
  wait(5);

  for (const [kind, item] of [['rose_gold', ROSE], ['weak_red_steel', WEAK], ['tin_alloy', 'frg:tin_alloy_ingot'], ['red_steel', INGOT]]) {
    // O molde usado volta vazio.
    command(`clear @s ${MOLD}`);
    command(`give @s ${MOLD}[frg:mold={Kind:"${kind}",Metal:144,Temperature:0L,MeasuredAt:${now()}L}]`);
    wait(5);
    call(['select', MOLD]);
    game.use();
    check(`o molde de ${kind} da o lingote dele`, count(item) === 1, count(item));
  }
  command('clear @s');

  // A solda pede a bigorna de aco negro.
  command(`give @s ${HAMMER}[minecraft:max_damage=4000] 1`);
  game.give([FLUX, 32], [STICK, 6]);
  const swap = (anvil) => { set(pos, 'minecraft:air'); set(pos, anvil); open(); ready(); };
  const leave = () => { for (const from of [MAIN, SECOND, HAMMER_SLOT, FLUX_SLOT]) if (slot(from)?.item) take(from); close(); };
  swap('frg:steel_anvil');
  hot(WEAK, 1300);
  hot(BLACK, 1300);
  weldPair(WEAK, BLACK);
  check('a bigorna de aco nao solda aco vermelho fraco com aco negro', slot(MAIN)?.item === WEAK && notice() === 'too_weak', { peca: slot(MAIN)?.item, aviso: notice() });
  leave();
  for (const item of [WEAK, BLACK]) command(`clear @s ${item}`);
  swap('frg:black_steel_anvil');
  const welded = [[WEAK, BLACK], [BLACK, WEAK]].map((pair) => {
    for (const item of pair) hot(item, 1300);
    weldPair(...pair);
    if (pair[0] === WEAK) picture('weld');
    const made = slot(MAIN)?.item;
    const left = slot(SECOND)?.item;
    take(MAIN);
    if (left) take(SECOND);
    return { made, left };
  });
  check('a de aco negro os solda em aco vermelho de alto carbono, em qualquer ordem', welded.every(({ made, left }) => made === HIGH && !left), welded);
  command(`clear @s ${HIGH}`);
  hot(HIGH, 1300);
  put(HIGH, MAIN);
  const steel = forge('red_steel_ingot', ENDINGS.sheet);
  check('tres batidas dao o aco vermelho', steel?.item === INGOT && !bonus(steel), steel?.item ?? notice());
  take(MAIN);
  command(`clear @s ${INGOT}`);
  hot(INGOT, 1300, 2);
  weldPair(INGOT);
  check('a bigorna de aco negro solda aco vermelho', slot(MAIN)?.item === DOUBLE && !slot(SECOND)?.item, { peca: slot(MAIN)?.item, aviso: notice() });
  strike(['punch']);
  check('mas nao o forja', slot(MAIN)?.item === DOUBLE && notice() === 'too_weak', notice());
  leave();
  command(`clear @s ${DOUBLE}`);

  // A bigorna de aco vermelho e o que so ela faz.
  set(pos, TABLE);
  game.give([DOUBLE, 7]);
  open();
  game.fill(DOUBLE, [0, 1, 2, 4, 6, 7, 8]);
  game.craft();
  check('sete lingotes duplos fazem a bigorna de aco vermelho', count(ANVIL) === 1 && count(DOUBLE) === 0);
  set(pos, 'minecraft:air');
  call(['place', ...pos, '--item', ANVIL]);
  wait(5);
  open();
  ready();
  hot(DOUBLE, 1300);
  put(DOUBLE, MAIN);
  const plate = forge('red_steel_sheet', ENDINGS.sheet);
  check('nela o lingote duplo vira a chapa da carcaca', plate?.item === PLATE, plate?.item ?? notice());
  picture('plate');
  take(MAIN);
  command(`clear @s ${PLATE}`);
  hot(PLATE, 1300, 2);
  weldPair(PLATE);
  const nozzle = slot(MAIN)?.item === DOUBLE_PLATE && forge('red_steel_tuyere', ENDINGS.tuyere);
  check('e duas chapas viram a ventaneira', nozzle?.item === 'frg:red_steel_tuyere' && bonus(nozzle), nozzle?.item ?? notice());
  take(MAIN);
  const forged = TOOLS.map((tool, choice) => {
    hot(INGOT, 1100);
    put(INGOT, MAIN);
    const made = forge(`red_steel_${tool}_head`, ENDINGS[tool], choice);
    take(MAIN);
    return made;
  });
  check('do lingote saem as quatro cabecas, com bonus perfeito', forged.every((head, i) => head?.item === `frg:red_steel_${TOOLS[i]}_head` && bonus(head)), forged.map((made) => made?.item));

  // As pecas da caldeira e do cabo. A haste e a quinta escolha do lingote de aco.
  hot(STEEL, 1100);
  put(STEEL, MAIN);
  const rods = forge('steel_rod', [['draw']], 4);
  check('um lingote de aco vira duas hastes', rods?.item === 'frg:steel_rod' && rods.count === 2, rods);
  take(MAIN);
  command('clear @s frg:red_steel_tuyere');
  for (const [metal, degrees] of [['tin', 225], ['tin_alloy', 1200]]) {
    hot(`frg:${metal}_ingot`, degrees, 2);
    weldPair(`frg:${metal}_ingot`);
    const pair = slot(MAIN)?.item;
    const sheet = forge(`${metal}_sheet`, ENDINGS.sheet);
    check(`dois lingotes de ${metal} soldados viram a chapa`, pair === `frg:${metal}_double_ingot` && sheet?.item === `frg:${metal}_plate`, { duplo: pair, chapa: sheet?.item, aviso: notice() });
    take(MAIN);
    command(`clear @s frg:${metal}_plate`);
  }
  leave();
  /** Monta as quatro ferramentas, confere os usos e as tira da barra, que so tem nove espacos. */
  const assemble = (metal) => {
    for (const tool of TOOLS) {
      call(['open-inventory']);
      wait(5);
      game.fill(`frg:${metal}_${tool}_head`, [0]);
      game.fill(STICK, [3]);
      game.craft();
    }
    const uses = TOOLS.map((tool) => { const held = stackOf(`frg:${metal}_${tool}`); return held && (held.durability_left ?? USES[metal]); });
    check(`cabeca e graveto montam as quatro ferramentas de ${metal}`, uses.every((left) => left === USES[metal]), uses);
    for (const tool of TOOLS) command(`clear @s frg:${metal}_${tool}`);
  };
  game.give([STICK, 12]);
  assemble('red_steel');

  command('clear @s');
  command('kill @e[type=item]');
  game.give(['frg:red_steel_pickaxe', 1]);
  const dig = (block) => {
    set(pos, block);
    call(['select', 'frg:red_steel_pickaxe']);
    return call(['break', ...pos]).ticks;
  };
  // Sem bonus de forja, como em `black-steel.mjs`: dureza x 30 / 10, e um tick de folga.
  const near = (ticks, expected) => ticks === expected || ticks === expected + 1;
  const [obsidian, iron] = [dig('minecraft:obsidian'), dig('minecraft:iron_block')];
  check('obsidiana e bloco de ferro saem no tempo da referencia', near(obsidian, 150) && near(iron, 20), { obsidiana: obsidian, ferro: iron });

  command('clear @s');
  for (const [dz, block] of [[-1, 'frg:black_steel_anvil'], [0, ANVIL]]) set([x + 1, y, z + dz], block);
  command(`tp @s ${x - 2} ${y} ${z + 0.5} -90 20`);
  game.give(['frg:red_steel_pickaxe', 1]);
  call(['select', 'frg:red_steel_pickaxe']);
  wait(20);
  picture('blocks');
}, { draws: true });
