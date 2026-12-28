// Leva o ferro-gusa ao aco na bigorna, faz a ventaneira, a bigorna de aco e as ferramentas dela, no
// jogo de verdade, clicando na tela, e grava imagens.
// Uso: node tools/ingame/steel.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
// O alto-forno e provado em blast-furnace.mjs.
import { join } from 'node:path';
import { ENDINGS, SCREEN, STEPS, cell, solve } from './forging.mjs';
import { play } from './harness.mjs';
import { target } from './targets.mjs';

const HAMMER = 'frg:stone_hammer';
const FLUX = 'frg:flux';
const STICK = 'minecraft:stick';
const PIG = 'frg:pig_iron_ingot';
const HIGH = 'frg:high_carbon_steel_ingot';
const INGOT = 'frg:steel_ingot';
const DOUBLE = 'frg:steel_double_ingot';
const PLATE = 'frg:steel_plate';
const DOUBLE_PLATE = 'frg:steel_double_plate';
const COPPER_PLATE = 'frg:copper_plate';
const COPPER_DOUBLE_PLATE = 'frg:copper_double_plate';
const ANVIL = 'frg:steel_anvil';
const MOLD = 'frg:ceramic_ingot_mold';
const TOOLS = ['pickaxe', 'axe', 'shovel', 'hoe'];
const head = (tool) => `frg:steel_${tool}_head`;
const steel = (tool) => `frg:steel_${tool}`;
/** Durabilidade do aco no TerraFirmaGreg. */
const USES = 2560;

// Medidas da tela, em src/anvil.rs, e o numero que o jogo da ao primeiro espaco de um menu.
const [MAIN, SECOND, HAMMER_SLOT, FLUX_SLOT] = [300, 301, 302, 303];
const WELD = [146, 54];

await play('steel', (game, pos) => {
  const { call, check, command, wait } = game;
  const [x, y, z] = pos;
  const set = (block) => { command(`setblock ${pos.join(' ')} ${block}`); wait(3); };
  const slot = (number) => (call(['screen']).slots ?? []).find((seen) => seen.slot === number);
  const picture = (what) => call(['screenshot', join(game.home, `steel-${what}-${game.stamp}.png`)]);
  const press = (at) => { game.press(SCREEN, at); wait(4); };
  const close = () => { call(['close']); wait(5); };
  const open = () => { game.click(pos, STICK); wait(5); };
  const notice = () => {
    const said = command(`data get block ${pos.join(' ')} Notice`).chat ?? [];
    return said.join(' ').match(/block data: "(\w+)"/)?.[1];
  };
  const stackOf = (item) => game.slots().find((seen) => seen.item === item);
  const put = (item, to) => {
    call(['click-slot', stackOf(item).slot]);
    call(['click-slot', to]);
    if (call(['menu']).carried?.item) call(['click-slot', stackOf(item)?.slot ?? game.slots().find((seen) => !seen.item).slot]);
    wait(4);
  };
  const take = (from) => { call(['click-slot', from, 'shift']); wait(5); };
  const strike = (names) => { for (const name of names) press(cell(STEPS[name][1])); };
  const now = () => { command('time query gametime'); wait(2); return Number(game.message(/time is (\d+)/i)?.[1]); };
  const hot = (item, degrees, count = 1) => {
    command(`give @s ${item}[frg:heat={Temperature:${degrees}000000L,MeasuredAt:${now()}L}] ${count}`);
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
  const weldPair = (item) => { for (const to of [MAIN, SECOND]) put(item, to); press(WELD); };
  const ready = () => { put(HAMMER, HAMMER_SLOT); put(FLUX, FLUX_SLOT); };
  const bonus = (made) => /forging_bonus["\s:=]*4/.test(made?.components ?? '');

  // O martelo de pedra dura 48 golpes, e aqui sao mais de cem.
  command(`give @s ${HAMMER}[minecraft:max_damage=4000] 1`);
  game.give([FLUX, 16], [STICK, 6]);
  command('gamemode survival');

  // Bigorna de ferro forjado, nivel 3: do gusa ao aco, e a ventaneira de cobre.
  set('frg:wrought_iron_anvil');
  open();
  ready();
  hot(PIG, 1500);
  put(PIG, MAIN);
  picture('pig');
  const high = forge('high_carbon_steel_ingot', ENDINGS.sheet);
  check('tres batidas levam o gusa ao aco de alto carbono', high?.item === HIGH, high?.item);
  const ingot = forge('steel_ingot', ENDINGS.sheet);
  check('mais tres dao o aco', ingot?.item === INGOT && !bonus(ingot), ingot?.item);
  take(MAIN);
  command(`clear @s ${INGOT}`);
  hot(INGOT, 1300, 2);
  weldPair(INGOT);
  check('a bigorna de ferro solda aco', slot(MAIN)?.item === DOUBLE && !slot(SECOND)?.item, { peca: slot(MAIN)?.item, aviso: notice() });
  strike(['punch']);
  check('mas nao o forja', slot(MAIN)?.item === DOUBLE && notice() === 'too_weak', notice());
  take(MAIN);
  command(`clear @s ${DOUBLE}`);
  hot(COPPER_PLATE, 1000, 2);
  weldPair(COPPER_PLATE);
  check('duas chapas de cobre soldam em uma chapa dupla', slot(MAIN)?.item === COPPER_DOUBLE_PLATE, { peca: slot(MAIN)?.item, aviso: notice() });
  const nozzle = forge('copper_tuyere', ENDINGS.tuyere);
  check('duas dobras fazem a ventaneira de cobre, com bonus', nozzle?.item === 'frg:copper_tuyere' && bonus(nozzle), nozzle?.item);
  picture('tuyere');
  for (const from of [MAIN, HAMMER_SLOT, FLUX_SLOT]) take(from);
  close();

  // A bigorna de aco.
  set('minecraft:crafting_table');
  game.give([DOUBLE, 7]);
  open();
  game.fill(DOUBLE, [0, 1, 2, 4, 6, 7, 8]);
  game.craft();
  check('sete lingotes duplos fazem a bigorna de aco', game.count(ANVIL) === 1 && game.count(DOUBLE) === 0);
  set('minecraft:air');
  call(['place', ...pos, '--item', ANVIL]);
  wait(5);
  check('a bigorna de aco fica no chao', game.block(pos).includes(ANVIL), game.block(pos).slice(0, 120));
  open();
  ready();
  hot(DOUBLE, 1300);
  put(DOUBLE, MAIN);
  const plate = forge('steel_sheet', ENDINGS.sheet);
  check('nela o lingote duplo vira chapa', plate?.item === PLATE, plate?.item);
  take(MAIN);
  command(`clear @s ${PLATE}`);
  hot(PLATE, 1300, 2);
  weldPair(PLATE);
  const best = slot(MAIN)?.item === DOUBLE_PLATE && forge('steel_tuyere', ENDINGS.tuyere);
  check('e duas chapas viram a ventaneira de aco', best?.item === 'frg:steel_tuyere' && bonus(best), best?.item ?? notice());
  take(MAIN);
  const forged = TOOLS.map((tool, choice) => {
    hot(INGOT, 1100);
    put(INGOT, MAIN);
    if (choice === 0) picture('choices');
    const made = forge(`steel_${tool}_head`, ENDINGS[tool], choice);
    take(MAIN);
    return made;
  });
  check('do lingote saem as quatro cabecas, com bonus perfeito', forged.every((made, i) => made?.item === head(TOOLS[i]) && bonus(made)), forged.map((made) => made?.item));
  for (const from of [HAMMER_SLOT, FLUX_SLOT]) take(from);
  close();

  for (const item of [HAMMER, FLUX, 'frg:copper_tuyere', 'frg:steel_tuyere']) command(`clear @s ${item}`);
  wait(5);
  for (const tool of TOOLS) {
    call(['open-inventory']);
    wait(5);
    game.fill(head(tool), [0]);
    game.fill(STICK, [3]);
    game.craft();
  }
  const uses = (tool) => { const held = stackOf(steel(tool)); return held && (held.durability_left ?? USES); };
  check('cabeca e graveto montam as quatro ferramentas de aco', TOOLS.every((tool) => uses(tool) === USES), TOOLS.map(uses));

  const dig = (tool, block) => {
    set(block);
    call(['select', steel(tool)]);
    return call(['break', ...pos]).ticks;
  };
  // Dureza x 30 / velocidade, para cima, com o bonus de 1,8: 50 a 9 x 1,8 na obsidiana, 5 a 9 x 1,8
  // no bloco de ferro e 2 a 7 x 1,8 na tora. Do segundo bloco em diante, mais os 5 ticks de espera
  // entre dois. Com a maquina ocupada, a contagem pode passar um tick.
  const near = (ticks, expected) => ticks === expected || ticks === expected + 1;
  const obsidian = dig('pickaxe', 'minecraft:obsidian');
  const iron = dig('pickaxe', 'minecraft:iron_block');
  const log = dig('axe', 'minecraft:oak_log');
  check('obsidiana, bloco de ferro e tora saem no tempo da referencia', near(obsidian, 93) && near(iron, 15) && near(log, 10), { obsidiana: obsidian, ferro: iron, tora: log });
  game.until(() => game.owned('minecraft:obsidian') === 1);
  check('a picareta de aco colhe obsidiana', game.owned('minecraft:obsidian') === 1);
  set('minecraft:grass_block');
  game.click(pos, steel('shovel'));
  game.until(() => game.block(pos).includes('dirt_path'));
  check('a pa faz caminho', game.block(pos).includes('dirt_path'));
  set('minecraft:dirt');
  game.click(pos, steel('hoe'));
  game.until(() => game.block(pos).includes('farmland'));
  check('a enxada ara a terra', game.block(pos).includes('farmland'));
  set('minecraft:oak_log');
  game.click(pos, steel('axe'));
  game.until(() => game.block(pos).includes('stripped_oak_log'));
  check('o machado descasca a tora', game.block(pos).includes('stripped_oak_log'));

  // A bigorna, os tijolos e o alto-forno lado a lado, com a picareta na mao.
  set(ANVIL);
  command(`setblock ${x} ${y} ${z + 1} frg:fire_bricks`);
  command(`setblock ${x} ${y} ${z - 1} frg:insulated_fire_bricks`);
  call(['look', -90, 35]);
  call(['select', steel('pickaxe')]);
  wait(20);
  picture('blocks');
  call(['open-inventory']);
  wait(5);
  const { slot: at } = stackOf(steel('pickaxe'));
  for (let i = 0; i < 2; i += 1) { game.press([176, 166], [16 + 18 * at, 150]); wait(20); }
  picture('tooltip');
  close();

  command(`give @s ${MOLD}[frg:mold={Kind:"steel",Metal:144,Temperature:1200000000L,MeasuredAt:${now()}L}]`);
  wait(5);
  call(['select', MOLD]);
  game.use();
  check('o molde de aco da o lingote de aco', game.count(INGOT) === 1, game.count(INGOT));
}, { draws: true });
