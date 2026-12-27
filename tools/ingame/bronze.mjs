// Solda, forja e usa bronze de bismuto no jogo de verdade, clicando na tela, e grava imagens.
// Uso: node tools/ingame/bronze.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
// A liga no vaso e provada em alloy.mjs, e a tela da bigorna, em anvil.mjs.
import { join } from 'node:path';
import { SCREEN, STEPS, cell, solve } from './forging.mjs';
import { play } from './harness.mjs';
import { target } from './targets.mjs';

const HAMMER = 'tfg:stone_hammer';
const FLUX = 'tfg:flux';
const INGOT = 'tfg:bismuth_bronze_ingot';
const DOUBLE = 'tfg:bismuth_bronze_double_ingot';
const PLATE = 'tfg:bismuth_bronze_plate';
const ANVIL = 'tfg:bismuth_bronze_anvil';
const STICK = 'minecraft:stick';
const TOOLS = ['pickaxe', 'axe', 'shovel', 'hoe'];
const head = (tool) => `tfg:bismuth_bronze_${tool}_head`;
const bronze = (tool) => `tfg:bismuth_bronze_${tool}`;
/** Durabilidade do bronze de bismuto no TerraFirmaGreg. */
const USES = 975;

// Medidas da tela, em src/anvil.rs, e o numero que o jogo da ao primeiro espaco de um menu.
const [MAIN, SECOND, HAMMER_SLOT, FLUX_SLOT] = [300, 301, 302, 303];
const WELD = [146, 54];

await play('bronze', (game, pos) => {
  const { call, check, command, wait } = game;
  const [x, y, z] = pos;
  const set = (block) => { command(`setblock ${pos.join(' ')} ${block}`); wait(3); };
  const slot = (number) => (call(['screen']).slots ?? []).find((seen) => seen.slot === number);
  const picture = (what) => call(['screenshot', join(game.home, `bronze-${what}-${game.stamp}.png`)]);
  const press = (at) => { game.press(SCREEN, at); wait(4); };
  const close = () => { call(['close']); wait(5); };
  const open = () => { game.click(pos, STICK); wait(5); };
  const notice = () => {
    command(`data get block ${pos.join(' ')} Notice`);
    wait(2);
    return game.message(/block data: "(\w+)"/)?.[1];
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

  // Moldes ja cheios, que esfriam durante a parte da bigorna.
  const time = now();
  for (const tool of ['axe', 'shovel', 'hoe']) {
    command(`give @s tfg:ceramic_${tool}_head_mold[tfg:mold={Kind:"bismuth_bronze",Metal:144,Temperature:900000000L,MeasuredAt:${time}L}]`);
  }
  game.give([HAMMER, 1], [FLUX, 2], [STICK, 5], [INGOT, 2]);
  command('gamemode survival');

  // A pedra e fraca ate para soldar bronze; o cobre solda, mas nao forja.
  set('tfg:rock_anvil[rock=granite]');
  open();
  for (const to of [MAIN, SECOND]) put(INGOT, to);
  put(HAMMER, HAMMER_SLOT);
  put(FLUX, FLUX_SLOT);
  press(WELD);
  check('a bigorna de pedra nao solda bronze', slot(MAIN)?.item === INGOT && notice() === 'too_weak', notice());
  for (const from of [MAIN, SECOND, HAMMER_SLOT, FLUX_SLOT]) take(from);
  close();
  command(`clear @s ${INGOT}`);

  set('tfg:copper_anvil');
  // Abaixo dos 864 graus do cobre e acima dos 788 do bronze.
  hot(INGOT, 860, 2);
  open();
  for (const to of [MAIN, SECOND]) put(INGOT, to);
  put(HAMMER, HAMMER_SLOT);
  put(FLUX, FLUX_SLOT);
  press(WELD);
  check('a bigorna de cobre solda bronze no ponto dele', slot(MAIN)?.item === DOUBLE && !slot(SECOND)?.item, { peca: slot(MAIN)?.item, aviso: notice() });
  press(cell(0));
  strike(['punch']);
  check('a bigorna de cobre nao forja bronze', slot(MAIN)?.item === DOUBLE && notice() === 'too_weak', notice());
  picture('weak');
  for (const from of [MAIN, HAMMER_SLOT, FLUX_SLOT]) take(from);
  close();

  set('minecraft:crafting_table');
  command(`clear @s ${DOUBLE}`);
  game.give([DOUBLE, 7]);
  open();
  game.fill(DOUBLE, [0, 1, 2, 4, 6, 7, 8]);
  picture('craft');
  game.craft();
  check('sete lingotes duplos fazem a bigorna de bronze', game.count(ANVIL) === 1 && game.count(DOUBLE) === 0);
  set('minecraft:air');
  call(['place', ...pos, '--item', ANVIL]);
  wait(5);
  check('a bigorna de bronze fica no chao', game.block(pos).includes(ANVIL), game.block(pos).slice(0, 120));
  command(`setblock ${x} ${y} ${z + 1} tfg:copper_anvil`);
  command(`setblock ${x} ${y} ${z - 1} tfg:small_bismuthinite`);
  command(`setblock ${x - 1} ${y} ${z - 1} tfg:small_sphalerite`);
  command(`setblock ${x - 1} ${y} ${z + 1} tfg:small_native_copper`);
  wait(5);
  call(['look', -90, 35]);
  // F1 esconde o texto que cobriria os blocos.
  call(['key', 'f1', 'tap']);
  wait(5);
  picture('blocks');
  call(['key', 'f1', 'tap']);
  for (const [dx, dz] of [[0, 1], [0, -1], [-1, -1], [-1, 1]]) command(`setblock ${x + dx} ${y} ${z + dz} minecraft:air`);

  // Chapa: a unica receita do lingote duplo, entao o plano se escolhe sozinho.
  game.give([DOUBLE, 1]);
  open();
  put(HAMMER, HAMMER_SLOT);
  put(DOUBLE, MAIN);
  strike(['punch']);
  picture('cold');
  check('fria, a peca pede calor', notice() === 'cold', notice());
  take(MAIN);
  command(`clear @s ${DOUBLE}`);
  hot(DOUBLE, 940);
  put(DOUBLE, MAIN);
  const toPlate = solve(target(7, 'bismuth_bronze_sheet'), [['hitLight', 'hitLight', 'hitLight'], ['hitLight', 'hitLight', 'hitMedium'], ['hitHard', 'hitHard', 'hitHard'], ['hitLight', 'hitMedium', 'hitMedium']]);
  strike(toPlate);
  check('na bigorna de bronze o lingote duplo vira chapa', slot(MAIN)?.item === PLATE, { peca: slot(MAIN)?.item, golpes: toPlate });
  take(MAIN);

  // Cabeca de picareta, abaixo dos 648 graus que o cobre pediria. Congelado, o calor nao cai.
  hot(INGOT, 645);
  put(INGOT, MAIN);
  picture('choices');
  press(cell(0));
  command('tick freeze');
  const toHead = solve(target(7, 'bismuth_bronze_pickaxe_head'), [['bend', 'draw', 'punch'], ['draw', 'bend', 'punch']]);
  strike(toHead);
  const forged = slot(MAIN);
  command('tick unfreeze');
  check('a 645 graus o bronze ja se forja, com bonus perfeito', forged?.item === head('pickaxe') && /forging_bonus["\s:=]*4/.test(forged?.components),
    { peca: forged?.item, golpes: toHead, aviso: notice() });
  take(MAIN);
  take(HAMMER_SLOT);
  close();

  // As outras tres cabecas saem dos moldes, e as quatro viram ferramenta.
  game.sprint(600);
  for (const tool of ['axe', 'shovel', 'hoe']) {
    call(['select', `tfg:ceramic_${tool}_head_mold`]);
    game.use();
  }
  const heads = TOOLS.map((tool) => game.count(head(tool)));
  check('os moldes entregam as cabecas de bronze', heads.join() === '1,1,1,1', heads);
  // Abre lugar na barra para as quatro ferramentas.
  for (const item of [HAMMER, FLUX, PLATE, ...TOOLS.map((tool) => `tfg:ceramic_${tool}_head_mold`)]) command(`clear @s ${item}`);
  wait(5);
  for (const tool of TOOLS) {
    call(['open-inventory']);
    wait(5);
    game.fill(head(tool), [0]);
    game.fill(STICK, [3]);
    game.craft();
  }
  const uses = (tool) => { const held = stackOf(bronze(tool)); return held && (held.durability_left ?? USES); };
  check('cabeca e graveto montam as quatro ferramentas de bronze', TOOLS.every((tool) => uses(tool) === USES), TOOLS.map(uses));
  check('a picareta herda o bonus da cabeca', /forging_bonus["\s:=]*4/.test(stackOf(bronze('pickaxe'))?.components ?? ''));

  const dig = (tool, block) => {
    set(block);
    call(['select', bronze(tool)]);
    return call(['break', ...pos]).ticks;
  };
  // Dureza x 30 / velocidade, para cima: 1,5 a 6,7 x 1,8 na pedra e 2 a 4,7 na tora, mais os 5
  // ticks de espera entre dois blocos. Com a maquina ocupada, a contagem pode passar um tick.
  const stone = dig('pickaxe', 'minecraft:stone');
  const log = dig('axe', 'minecraft:oak_log');
  check('pedra e tora saem no tempo da referencia', [4, 5].includes(stone) && [18, 19].includes(log), { pedra: stone, tora: log });
  set('minecraft:grass_block');
  game.click(pos, bronze('shovel'));
  game.until(() => uses('shovel') === USES - 1);
  check('a pa faz caminho', game.block(pos).includes('dirt_path') && uses('shovel') === USES - 1, uses('shovel'));
  set('minecraft:dirt');
  game.click(pos, bronze('hoe'));
  game.until(() => uses('hoe') === USES - 1);
  check('a enxada ara a terra', game.block(pos).includes('farmland') && uses('hoe') === USES - 1, uses('hoe'));
  set('minecraft:oak_log');
  game.click(pos, bronze('axe'));
  game.until(() => game.block(pos).includes('stripped_oak_log'));
  check('o machado descasca a tora', game.block(pos).includes('stripped_oak_log'));

  call(['select', bronze('pickaxe')]);
  // O braco leva alguns ticks para subir com o item novo.
  wait(20);
  picture('held');
  call(['open-inventory']);
  wait(5);
  const { slot: at } = stackOf(bronze('pickaxe'));
  for (let i = 0; i < 2; i += 1) { game.press([176, 166], [16 + 18 * at, 150]); wait(20); }
  picture('tooltip');
  close();
}, { draws: true });
