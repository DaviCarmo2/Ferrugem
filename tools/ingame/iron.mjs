// Bate a lupa ate virar ferro forjado, faz a bigorna de ferro e usa as ferramentas dela, no jogo de
// verdade, clicando na tela, e grava imagens.
// Uso: node tools/ingame/iron.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
// A forja de lupas e provada em bloomery.mjs.
import { join } from 'node:path';
import { SCREEN, STEPS, cell, solve } from './forging.mjs';
import { play } from './harness.mjs';
import { target } from './targets.mjs';

const HAMMER = 'tfg:stone_hammer';
const FLUX = 'tfg:flux';
const STICK = 'minecraft:stick';
const BRONZE_PLATE = 'tfg:bismuth_bronze_plate';
const BRONZE_DOUBLE_PLATE = 'tfg:bismuth_bronze_double_plate';
const RAW = 'tfg:raw_iron_bloom';
const REFINED = 'tfg:refined_iron_bloom';
const INGOT = 'tfg:wrought_iron_ingot';
const DOUBLE = 'tfg:wrought_iron_double_ingot';
const PLATE = 'tfg:wrought_iron_plate';
const ANVIL = 'tfg:wrought_iron_anvil';
const MOLD = 'tfg:ceramic_ingot_mold';
const TOOLS = ['pickaxe', 'axe', 'shovel', 'hoe'];
const head = (tool) => `tfg:wrought_iron_${tool}_head`;
const iron = (tool) => `tfg:wrought_iron_${tool}`;
/** Durabilidade do ferro forjado no TerraFirmaGreg. */
const USES = 1920;

const HITS = ['hitLight', 'hitMedium', 'hitHard'];
/** As ultimas batidas que cada receita aceita. */
const ENDINGS = {
  sheet: HITS.flatMap((a) => HITS.flatMap((b) => HITS.map((c) => [a, b, c]))),
  pickaxe: [['bend', 'draw', 'punch'], ['draw', 'bend', 'punch']],
  axe: HITS.map((hit) => ['upset', hit, 'punch']),
  shovel: HITS.map((hit) => [hit, 'punch']),
  hoe: HITS.flatMap((hit) => [[hit, 'bend', 'punch'], ['bend', hit, 'punch']]),
};

// Medidas da tela, em src/anvil.rs, e o numero que o jogo da ao primeiro espaco de um menu.
const [MAIN, SECOND, HAMMER_SLOT, FLUX_SLOT] = [300, 301, 302, 303];
const WELD = [146, 54];

await play('iron', (game, pos) => {
  const { call, check, command, wait } = game;
  const [x, y, z] = pos;
  const set = (block) => { command(`setblock ${pos.join(' ')} ${block}`); wait(3); };
  const slot = (number) => (call(['screen']).slots ?? []).find((seen) => seen.slot === number);
  const picture = (what) => call(['screenshot', join(game.home, `iron-${what}-${game.stamp}.png`)]);
  const press = (at) => { game.press(SCREEN, at); wait(4); };
  const close = () => { call(['close']); wait(5); };
  const open = () => { game.click(pos, STICK); wait(5); };
  const notice = () => {
    // So a resposta deste pedido: sem aviso, a conversa ainda tem a do anterior.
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
    command(`give @s ${item}[tfg:heat={Temperature:${degrees}000000L,MeasuredAt:${now()}L}] ${count}`);
    wait(5);
  };
  /** Bate `item`, ja na bigorna, ate a receita `name` e devolve o que ficou nela. */
  const forge = (name, endings, choice) => {
    if (choice !== undefined) press(cell(choice));
    command('tick freeze');
    strike(solve(target(7, name), endings));
    const made = slot(MAIN);
    command('tick unfreeze');
    return made;
  };
  const weldPair = (item) => { for (const to of [MAIN, SECOND]) put(item, to); press(WELD); };

  game.give([HAMMER, 1], [FLUX, 4], [STICK, 6]);
  command('gamemode survival');

  // Cobre, nivel 1: solda chapa de bronze, mas nao abre a lupa.
  set('tfg:copper_anvil');
  hot(BRONZE_PLATE, 860, 2);
  hot(RAW, 1300);
  open();
  put(HAMMER, HAMMER_SLOT);
  put(FLUX, FLUX_SLOT);
  weldPair(BRONZE_PLATE);
  check('duas chapas de bronze soldam em uma chapa dupla', slot(MAIN)?.item === BRONZE_DOUBLE_PLATE && !slot(SECOND)?.item, { peca: slot(MAIN)?.item, aviso: notice() });
  take(MAIN);
  put(RAW, MAIN);
  strike(['punch']);
  check('a bigorna de cobre nao abre a lupa', slot(MAIN)?.item === RAW && notice() === 'too_weak', notice());
  for (const from of [MAIN, HAMMER_SLOT, FLUX_SLOT]) take(from);
  close();
  command(`clear @s ${RAW}`);

  // Bronze, nivel 2: da lupa ao lingote, e solda ferro.
  set('tfg:bismuth_bronze_anvil');
  open();
  put(HAMMER, HAMMER_SLOT);
  put(FLUX, FLUX_SLOT);
  hot(RAW, 900);
  put(RAW, MAIN);
  strike(['punch']);
  picture('cold');
  check('abaixo de 921 graus a lupa nao se bate', slot(MAIN)?.item === RAW && notice() === 'cold', notice());
  take(MAIN);
  command(`clear @s ${RAW}`);
  hot(RAW, 1500);
  put(RAW, MAIN);
  check('o aviso sai com a peca de que falava', notice() === undefined, notice());
  picture('bloom');
  const refined = forge('refined_iron_bloom', ENDINGS.sheet);
  check('tres batidas refinam a lupa', refined?.item === REFINED, refined?.item);
  const ingot = forge('wrought_iron_from_bloom', ENDINGS.sheet);
  check('mais tres dao o lingote de ferro forjado', ingot?.item === INGOT && !/forging_bonus/.test(ingot?.components ?? ''), ingot?.item);
  take(MAIN);
  command(`clear @s ${INGOT}`);
  hot(INGOT, 1300, 2);
  weldPair(INGOT);
  check('a bigorna de bronze solda ferro forjado', slot(MAIN)?.item === DOUBLE && !slot(SECOND)?.item, { peca: slot(MAIN)?.item, aviso: notice() });
  strike(['punch']);
  check('mas nao o forja', slot(MAIN)?.item === DOUBLE && notice() === 'too_weak', notice());
  for (const from of [MAIN, HAMMER_SLOT, FLUX_SLOT]) take(from);
  close();

  // A bigorna de ferro.
  command(`clear @s ${DOUBLE}`);
  set('minecraft:crafting_table');
  game.give([DOUBLE, 7]);
  open();
  game.fill(DOUBLE, [0, 1, 2, 4, 6, 7, 8]);
  picture('craft');
  game.craft();
  check('sete lingotes duplos fazem a bigorna de ferro', game.count(ANVIL) === 1 && game.count(DOUBLE) === 0);
  set('minecraft:air');
  call(['place', ...pos, '--item', ANVIL]);
  wait(5);
  check('a bigorna de ferro fica no chao', game.block(pos).includes(ANVIL), game.block(pos).slice(0, 120));
  command(`setblock ${x} ${y} ${z + 1} tfg:bismuth_bronze_anvil`);
  command(`setblock ${x} ${y} ${z - 1} tfg:small_hematite`);
  command(`setblock ${x - 1} ${y} ${z - 1} tfg:small_limonite`);
  command(`setblock ${x - 1} ${y} ${z + 1} tfg:small_magnetite`);
  wait(5);
  call(['look', -90, 35]);
  // F1 esconde o texto que cobriria os blocos.
  call(['key', 'f1', 'tap']);
  wait(5);
  picture('blocks');
  call(['key', 'f1', 'tap']);
  for (const [dx, dz] of [[0, 1], [0, -1], [-1, -1], [-1, 1]]) command(`setblock ${x + dx} ${y} ${z + dz} minecraft:air`);

  hot(DOUBLE, 1200);
  open();
  put(HAMMER, HAMMER_SLOT);
  put(DOUBLE, MAIN);
  const plate = forge('wrought_iron_sheet', ENDINGS.sheet);
  check('na bigorna de ferro o lingote duplo vira chapa', plate?.item === PLATE, plate?.item);
  take(MAIN);
  // O martelo de pedra dura 48 golpes, e a lupa e a chapa ja levaram 26.
  take(HAMMER_SLOT);
  command(`clear @s ${HAMMER}`);
  game.give([HAMMER, 1]);
  put(HAMMER, HAMMER_SLOT);
  const forged = TOOLS.map((tool, choice) => {
    // Ate congelar o jogo, o lingote perde uns 20 graus. O limite e 921.
    hot(INGOT, 1000);
    put(INGOT, MAIN);
    if (choice === 0) picture('choices');
    const made = forge(`wrought_iron_${tool}_head`, ENDINGS[tool], choice);
    take(MAIN);
    return made;
  });
  check('do lingote saem as quatro cabecas, com bonus perfeito',
    forged.every((made, i) => made?.item === head(TOOLS[i]) && /forging_bonus["\s:=]*4/.test(made.components)),
    forged.map((made) => made?.item));
  take(HAMMER_SLOT);
  close();

  for (const item of [HAMMER, FLUX, PLATE, BRONZE_DOUBLE_PLATE]) command(`clear @s ${item}`);
  wait(5);
  for (const tool of TOOLS) {
    call(['open-inventory']);
    wait(5);
    game.fill(head(tool), [0]);
    game.fill(STICK, [3]);
    game.craft();
  }
  const uses = (tool) => { const held = stackOf(iron(tool)); return held && (held.durability_left ?? USES); };
  check('cabeca e graveto montam as quatro ferramentas de ferro', TOOLS.every((tool) => uses(tool) === USES), TOOLS.map(uses));

  const dig = (tool, block) => {
    set(block);
    call(['select', iron(tool)]);
    return call(['break', ...pos]).ticks;
  };
  // Dureza x 30 / velocidade, para cima, com o bonus de 1,8: 5 a 8 x 1,8 no bloco de ferro e 2 a
  // 6 x 1,8 na tora, mais os 5 ticks de espera entre dois blocos. Com a maquina ocupada, a
  // contagem pode passar um tick.
  const hard = dig('pickaxe', 'minecraft:iron_block');
  const log = dig('axe', 'minecraft:oak_log');
  check('bloco de ferro e tora saem no tempo da referencia', [11, 12].includes(hard) && [11, 12].includes(log), { ferro: hard, tora: log });
  // O bonus perfeito poupa metade do desgaste: gasta zero ou um.
  const spent = (tool, before) => [0, 1].includes(before - uses(tool));
  set('minecraft:grass_block');
  let before = uses('shovel');
  game.click(pos, iron('shovel'));
  game.until(() => game.block(pos).includes('dirt_path'));
  check('a pa faz caminho', game.block(pos).includes('dirt_path') && spent('shovel', before), uses('shovel'));
  set('minecraft:dirt');
  before = uses('hoe');
  game.click(pos, iron('hoe'));
  game.until(() => game.block(pos).includes('farmland'));
  check('a enxada ara a terra', game.block(pos).includes('farmland') && spent('hoe', before), uses('hoe'));
  set('minecraft:oak_log');
  game.click(pos, iron('axe'));
  game.until(() => game.block(pos).includes('stripped_oak_log'));
  check('o machado descasca a tora', game.block(pos).includes('stripped_oak_log'));
  set('minecraft:air');

  call(['select', iron('pickaxe')]);
  // O braco leva alguns ticks para subir com o item novo.
  wait(20);
  picture('held');
  call(['open-inventory']);
  wait(5);
  const { slot: at } = stackOf(iron('pickaxe'));
  for (let i = 0; i < 2; i += 1) { game.press([176, 166], [16 + 18 * at, 150]); wait(20); }
  picture('tooltip');
  close();

  // Ferro fundido: do molde sai o lingote do jogo base.
  command(`give @s ${MOLD}[tfg:mold={Kind:"cast_iron",Metal:144,Temperature:1200000000L,MeasuredAt:${now()}L}]`);
  wait(5);
  call(['select', MOLD]);
  game.use();
  check('o molde de ferro fundido da o lingote de ferro', game.count('minecraft:iron_ingot') === 1, game.count('minecraft:iron_ingot'));
}, { draws: true });
