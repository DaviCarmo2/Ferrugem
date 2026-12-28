// Do ouro, da prata e do niquel ao aco negro, no jogo de verdade: bronze negro e aco fraco no
// cadinho, solda com ferro-gusa, bigorna de aco, e a bigorna e as ferramentas de aco negro. Passa
// tambem pelas bigornas e ferramentas dos dois bronzes novos. Clica na tela e grava imagens.
// Uso: node tools/ingame/black-steel.mjs PASTA_DA_BUILD [--world NOME]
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
const [COPPER, GOLD, SILVER, NICKEL, STEEL] = ['minecraft:copper_ingot', 'minecraft:gold_ingot', 'frg:silver_ingot', 'frg:nickel_ingot', 'frg:steel_ingot'];
const [BLACK_BRONZE, WEAK, PIG, HIGH] = ['frg:black_bronze_ingot', 'frg:weak_steel_ingot', 'frg:pig_iron_ingot', 'frg:high_carbon_black_steel_ingot'];
const [INGOT, DOUBLE, PLATE, DOUBLE_PLATE, ANVIL] = ['ingot', 'double_ingot', 'plate', 'double_plate', 'anvil'].map((part) => `frg:black_steel_${part}`);
const TOOLS = ['pickaxe', 'axe', 'shovel', 'hoe'];
/** Durabilidade de cada metal no TerraFirmaGreg. */
const USES = { bronze: 1060, black_bronze: 940, black_steel: 3060 };

// Medidas da tela, em src/anvil.rs, e o numero que o jogo da ao primeiro espaco de um menu.
const [MAIN, SECOND, HAMMER_SLOT, FLUX_SLOT] = [300, 301, 302, 303];
const OUTPUT = 309;
const WELD = [146, 54];

await play('black-steel', (game, pos) => {
  const { call, check, command, count, wait } = game;
  const [x, y, z] = pos;
  const set = (at, block) => { command(`setblock ${at.join(' ')} ${block}`); wait(3); };
  const slot = (number) => (call(['screen']).slots ?? []).find((seen) => seen.slot === number);
  const picture = (what) => call(['screenshot', join(game.home, `black-steel-${what}-${game.stamp}.png`)]);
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
  /** Acende a forja, poe um cadinho novo e derrete nele `load`, soprando o fole se pedido. */
  const melt = (load, wanted, blown) => {
    set(pot, 'minecraft:air');
    set(pos, 'minecraft:stone');
    set(pos, `${FORGE}[lit=true]{DataVersion:1,Temperature:1340000,BurnTemperature:1350000,BurnTicks:1800,Lit:1b,Fuel:[${coal}]}`);
    set(pot, CRUCIBLE);
    game.give(...load.map(([item, amount]) => [item, amount]));
    open(pot);
    let at = MAIN;
    for (const [item, amount] of load) for (let i = 0; i < amount; i += 1) { put(item, at, 'right'); at += 1; }
    close();
    const stopped = () => game.until(() => Number(read(pot, 'Metal')) === wanted, 600);
    if (!blown) return stopped();
    // Sem o fole a forja para nos 1350 graus: so o bronze negro derrete, por mais que se espere.
    game.until(() => Number(read(pot, 'Metal')) === 144, 600);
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

  melt([[COPPER, 3], [GOLD, 1], [SILVER, 1]], 720);
  const first = pour();
  picture('black-bronze');
  check('tres cobres, um ouro e uma prata dao bronze negro no cadinho', /"?black_bronze/.test(first) && Number(read(pot, 'Metal')) === 576, { resta: read(pot, 'Metal'), itens: first.slice(0, 200) });
  close();

  const weak = melt([[STEEL, 3], [NICKEL, 1], [BLACK_BRONZE, 1]], 720, true);
  check('a 1350 graus so o bronze negro derrete', weak.still.metal === 144 && weak.still.graus <= 1350, weak.still);
  check('com o fole, derretem', weak.metal === 720 && weak.graus >= 1540, { sopros: weak.pushes, metal: weak.metal, graus: weak.graus });
  const second = pour();
  picture('weak-steel');
  check('aco, niquel e bronze negro dao aco fraco, que vai ao molde', /"?weak_steel/.test(second), second.slice(0, 200));
  close();
  for (const at of [pot, bellows, pos, ...walls]) set(at, 'minecraft:air');
  command('kill @e[type=item]');
  command('clear @s');
  command(`tp @s ${x - 1.5} ${y} ${z + 0.5}`);
  wait(5);

  // Os moldes de aco fraco e de bronze negro dao os lingotes.
  for (const [kind, item] of [['weak_steel', WEAK], ['black_bronze', BLACK_BRONZE], ['nickel', NICKEL], ['tin', 'frg:tin_ingot'], ['black_steel', INGOT]]) {
    // O molde usado volta vazio.
    command(`clear @s ${MOLD}`);
    command(`give @s ${MOLD}[frg:mold={Kind:"${kind}",Metal:144,Temperature:0L,MeasuredAt:${now()}L}]`);
    wait(5);
    call(['select', MOLD]);
    game.use();
    check(`o molde de ${kind} da o lingote dele`, count(item) === 1, count(item));
  }
  command('clear @s');

  // Na bigorna de aco: a solda, em qualquer ordem, e as tres batidas.
  command(`give @s ${HAMMER}[minecraft:max_damage=4000] 1`);
  game.give([FLUX, 32], [STICK, 6]);
  set(pos, 'frg:wrought_iron_anvil');
  open();
  ready();
  hot(WEAK, 1300);
  hot(PIG, 1300);
  weldPair(WEAK, PIG);
  check('a bigorna de ferro forjado nao solda aco fraco com gusa', slot(MAIN)?.item === WEAK && notice() === 'too_weak', { peca: slot(MAIN)?.item, aviso: notice() });
  for (const from of [MAIN, SECOND, HAMMER_SLOT, FLUX_SLOT]) take(from);
  close();
  for (const item of [WEAK, PIG]) command(`clear @s ${item}`);
  set(pos, 'minecraft:air');
  set(pos, 'frg:steel_anvil');
  open();
  ready();
  const welded = [[WEAK, PIG], [PIG, WEAK]].map((pair) => {
    for (const item of [WEAK, PIG]) hot(item, 1300);
    weldPair(...pair);
    if (pair[0] === WEAK) picture('weld');
    const made = slot(MAIN)?.item;
    const left = slot(SECOND)?.item;
    const said = notice();
    take(MAIN);
    if (left) take(SECOND);
    return { made, left, said };
  });
  check('a de aco os solda em aco negro de alto carbono, em qualquer ordem', welded.every(({ made, left }) => made === HIGH && !left), welded);
  command(`clear @s ${HIGH}`);
  hot(PIG, 1300, 2);
  weldPair(PIG);
  check('dois gusas nao soldam', slot(SECOND)?.item === PIG, { peca: slot(MAIN)?.item, aviso: notice() });
  for (const from of [MAIN, SECOND]) take(from);
  command(`clear @s ${PIG}`);
  hot(HIGH, 1300);
  put(HIGH, MAIN);
  const black = forge('black_steel_ingot', ENDINGS.sheet);
  check('tres batidas dao o aco negro', black?.item === INGOT && !bonus(black), black?.item ?? notice());
  take(MAIN);
  command(`clear @s ${INGOT}`);
  hot(INGOT, 1300, 2);
  weldPair(INGOT);
  check('a bigorna de aco solda aco negro', slot(MAIN)?.item === DOUBLE && !slot(SECOND)?.item, { peca: slot(MAIN)?.item, aviso: notice() });
  strike(['punch']);
  check('mas nao o forja', slot(MAIN)?.item === DOUBLE && notice() === 'too_weak', notice());
  for (const from of [MAIN, HAMMER_SLOT, FLUX_SLOT]) take(from);
  close();
  command(`clear @s ${DOUBLE}`);

  // A bigorna de aco negro e o que so ela faz.
  set(pos, TABLE);
  game.give([DOUBLE, 7]);
  open();
  game.fill(DOUBLE, [0, 1, 2, 4, 6, 7, 8]);
  game.craft();
  check('sete lingotes duplos fazem a bigorna de aco negro', count(ANVIL) === 1 && count(DOUBLE) === 0);
  set(pos, 'minecraft:air');
  call(['place', ...pos, '--item', ANVIL]);
  wait(5);
  open();
  ready();
  hot(DOUBLE, 1300);
  put(DOUBLE, MAIN);
  const plate = forge('black_steel_sheet', ENDINGS.sheet);
  check('nela o lingote duplo vira a chapa da caldeira', plate?.item === PLATE, plate?.item ?? notice());
  picture('plate');
  take(MAIN);
  command(`clear @s ${PLATE}`);
  hot(PLATE, 1300, 2);
  weldPair(PLATE);
  const nozzle = slot(MAIN)?.item === DOUBLE_PLATE && forge('black_steel_tuyere', ENDINGS.tuyere);
  check('e duas chapas viram a ventaneira', nozzle?.item === 'frg:black_steel_tuyere' && bonus(nozzle), nozzle?.item ?? notice());
  take(MAIN);
  const heads = (metal, degrees) => TOOLS.map((tool, choice) => {
    hot(`frg:${metal}_ingot`, degrees);
    put(`frg:${metal}_ingot`, MAIN);
    const made = forge(`${metal}_${tool}_head`, ENDINGS[tool], choice);
    take(MAIN);
    return made;
  });
  const isPerfect = (metal, made) => made.every((head, i) => head?.item === `frg:${metal}_${TOOLS[i]}_head` && bonus(head));
  const forged = heads('black_steel', 1100);
  check('do lingote saem as quatro cabecas de aco negro, com bonus perfeito', isPerfect('black_steel', forged), forged.map((made) => made?.item));
  for (const from of [HAMMER_SLOT, FLUX_SLOT]) take(from);
  close();
  command('clear @s frg:black_steel_tuyere');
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
  assemble('black_steel');

  // Os bronzes, cada um na sua bigorna.
  for (const [metal, degrees] of [['bronze', 800], ['black_bronze', 900]]) {
    set(pos, TABLE);
    game.give([`frg:${metal}_double_ingot`, 7]);
    open();
    game.fill(`frg:${metal}_double_ingot`, [0, 1, 2, 4, 6, 7, 8]);
    game.craft();
    set(pos, 'minecraft:air');
    call(['place', ...pos, '--item', `frg:${metal}_anvil`]);
    wait(5);
    open();
    ready();
    const made = heads(metal, degrees);
    check(`a bigorna de ${metal} se faz, se poe no chao e bate as cabecas dele`, isPerfect(metal, made), made.map((head) => head?.item ?? notice()));
    for (const from of [HAMMER_SLOT, FLUX_SLOT]) take(from);
    close();
    assemble(metal);
  }

  command('clear @s');
  command('kill @e[type=item]');
  game.give(['frg:black_steel_pickaxe', 1], ['frg:black_steel_axe', 1], ['frg:bronze_pickaxe', 1], ['frg:black_bronze_pickaxe', 1]);
  const dig = (tool, block) => {
    set(pos, block);
    call(['select', tool]);
    return call(['break', ...pos]).ticks;
  };
  // Dureza x 30 / velocidade, para cima. Estas nao foram forjadas, entao nao ha bonus: 50 a 10 na
  // obsidiana, 5 a 10 no bloco de ferro e 2 a 8 na tora. Do segundo bloco em diante, mais os 5
  // ticks de espera entre dois. Com a maquina ocupada, a contagem pode passar um tick.
  const near = (ticks, expected) => ticks === expected || ticks === expected + 1;
  const obsidian = dig('frg:black_steel_pickaxe', 'minecraft:obsidian');
  const iron = dig('frg:black_steel_pickaxe', 'minecraft:iron_block');
  const log = dig('frg:black_steel_axe', 'minecraft:oak_log');
  check('obsidiana, bloco de ferro e tora saem no tempo da referencia', near(obsidian, 150) && near(iron, 20) && near(log, 13), { obsidiana: obsidian, ferro: iron, tora: log });
  // Pedra, 1,5 a 7 e a 7,1.
  const stones = ['bronze', 'black_bronze'].map((metal) => dig(`frg:${metal}_pickaxe`, 'minecraft:stone'));
  check('e a pedra, com os bronzes', stones.every((ticks) => near(ticks, 12)), stones);

  // As tres bigornas, o minerio e a picareta na mao.
  for (const [dz, block] of [[-2, 'frg:bronze_anvil'], [-1, 'frg:black_bronze_anvil'], [0, ANVIL], [1, 'frg:garnierite_ore'], [2, 'frg:cassiterite_ore']]) set([x + 1, y, z + dz], block);
  for (const [dz, block] of [[1, 'frg:native_gold_ore'], [2, 'frg:native_silver_ore']]) set([x + 1, y + 1, z + dz], block);
  command(`tp @s ${x - 2} ${y} ${z + 0.5} -90 20`);
  call(['select', 'frg:black_steel_pickaxe']);
  wait(20);
  picture('blocks');
  command('clear @s');
  for (const item of [WEAK, HIGH, INGOT, DOUBLE, PLATE, DOUBLE_PLATE, 'frg:black_steel_tuyere', NICKEL, SILVER, 'frg:tin_ingot', BLACK_BRONZE, 'frg:bronze_ingot',
    ...['garnierite', 'native_gold', 'native_silver', 'cassiterite'].flatMap((ore) => ['poor', 'normal', 'rich', 'small'].map((grade) => `frg:${grade}_${ore}`))]) call(['give', item, 1]);
  call(['open-inventory']);
  wait(10);
  picture('items');
  close();
}, { draws: true });
