// O fio de cobre feito a mao no jogo de verdade: hastes, mola, chave de fenda e alicate forjados na
// bigorna, a chapa cortada em fio e o fio posto no mundo. Os lingotes sao dados ja quentes: a
// fundicao e provada em journey.mjs e o aquecimento em hot-metal.mjs. Grava imagens.
// Uso: node tools/ingame/wire.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { SCREEN, STEPS, cell, solve } from './forging.mjs';
import { play } from './harness.mjs';
import { target } from './targets.mjs';

const HAMMER = 'tfg:stone_hammer';
const INGOT = 'minecraft:copper_ingot';
const DOUBLE = 'tfg:copper_double_ingot';
const PLATE = 'tfg:copper_plate';
const ROD = 'tfg:copper_rod';
const SPRING = 'tfg:copper_small_spring';
const TIP = 'tfg:copper_screwdriver_tip';
const HEAD = 'tfg:copper_wire_cutter_head';
const SCREWDRIVER = 'tfg:copper_screwdriver';
const CUTTER = 'tfg:copper_wire_cutter';
const WIRE = 'tfg:copper_wire';
const STICK = 'minecraft:stick';
const USES = 660;
const CRAFT_WEAR = 4;
const [MAIN, HAMMER_SLOT] = [300, 302];

const BLOWS = ['hitLight', 'hitMedium', 'hitHard'];
const pairs = (last, one) => one.flatMap((a) => one.map((b) => [a, b, last]));
/** Peca, nome da receita, posicao na lista de escolhas e finais que cumprem as regras. */
const RECIPES = {
  [ROD]: ['copper_rod', 4, [['draw']]],
  [TIP]: ['copper_screwdriver_tip', 5, pairs('draw', BLOWS)],
  [HEAD]: ['copper_wire_cutter_head', 1, pairs('draw', BLOWS)],
  [SPRING]: ['copper_small_spring', undefined, BLOWS.map((blow) => ['bend', 'bend', blow])],
  [PLATE]: ['copper_sheet', 0, BLOWS.flatMap((blow) => pairs(blow, BLOWS))],
};

await play('wire', (game, pos) => {
  const { call, check, command, wait } = game;
  const picture = (what) => call(['screenshot', join(game.home, `wire-${what}-${game.stamp}.png`)]);
  const slot = (number) => (call(['screen']).slots ?? []).find((seen) => seen.slot === number);
  const press = (at) => { game.press(SCREEN, at); wait(4); };
  const stackOf = (item) => game.slots().find((seen) => seen.item === item);
  const put = (item, to) => {
    call(['click-slot', stackOf(item).slot]);
    call(['click-slot', to]);
    if (call(['menu']).carried?.item) call(['click-slot', stackOf(item)?.slot ?? game.slots().find((seen) => !seen.item).slot]);
    wait(4);
  };
  const temperature = (stack) => Number(/Temperature:(\d+)L/.exec(stack?.components)?.[1] ?? 0) / 1e6;
  const hot = (item, degrees, count = 1) => {
    command('time query gametime');
    wait(2);
    const now = Number(game.message(/time is (\d+)/i)?.[1]);
    command(`give @s ${item}[tfg:heat={Temperature:${degrees}000000L,MeasuredAt:${now}L}] ${count}`);
    wait(5);
  };
  /** Forja `made` com a peca `from` na bigorna aberta e a leva para o inventario. */
  const forge = (from, made, photo) => {
    const [name, choice, endings] = RECIPES[made];
    put(from, MAIN);
    if (photo) picture(photo);
    if (choice !== undefined) press(cell(choice));
    for (const step of solve(target(7, name), endings)) press(cell(STEPS[step][1]));
    const seen = slot(MAIN);
    call(['click-slot', MAIN, 'shift']);
    wait(5);
    return seen;
  };

  game.give([HAMMER, 1], [STICK, 1]);
  command('gamemode survival');
  command(`setblock ${pos.join(' ')} tfg:copper_anvil`);
  wait(3);

  // Tres lingotes e um duplo: as pecas do alicate.
  hot(INGOT, 1070, 3);
  hot(DOUBLE, 1070);
  game.click(pos, STICK);
  wait(5);
  put(HAMMER, HAMMER_SLOT);
  const rods = forge(INGOT, ROD, 'choices');
  check('um lingote vira duas hastes quentes', rods?.item === ROD && rods.count === 2 && temperature(rods) > 648, rods);
  const more = forge(INGOT, ROD);
  check('outro lingote, mais duas', more?.item === ROD && game.count(ROD) === 4, game.count(ROD));
  const tip = forge(INGOT, TIP);
  check('o terceiro vira a ponta da chave de fenda', tip?.item === TIP, tip);
  const spring = forge(ROD, SPRING);
  check('uma haste vira a mola pequena', spring?.item === SPRING && game.count(ROD) === 3, spring);
  const head = forge(DOUBLE, HEAD);
  check('o lingote duplo vira a cabeca do alicate, com bonus perfeito', head?.item === HEAD && /forging_bonus["\s:=]*4/.test(head.components), head);
  call(['close']);
  wait(5);

  call(['open-inventory']);
  wait(5);
  game.fill(TIP, [0]);
  game.fill(ROD, [1]);
  game.craft();
  check('ponta e haste fazem a chave de fenda', game.count(SCREWDRIVER) === 1 && game.count(ROD) === 2, game.count(SCREWDRIVER));

  command(`setblock ${pos.join(' ')} minecraft:crafting_table`);
  game.click(pos, STICK);
  wait(5);
  game.fill(HEAD, [1]);
  game.fill(SCREWDRIVER, [2]);
  // Uma de cada vez: hastes com calor diferente nao empilham.
  for (const place of [3, 5]) game.fill(ROD, [place]);
  game.fill(SPRING, [4]);
  picture('cutter');
  game.craft();
  // Le do servidor: o cliente as vezes mostra a peca recolhida sem os dados que o gancho da bancada
  // pos nela, ate a proxima tela abrir.
  command('data get entity @s Inventory');
  wait(3);
  const cutter = game.message(new RegExp(`\\{components: \\{([^}]*\\{[^}]*\\})?[^{}]*\\}, count: 1, Slot: \\d+b, id: "${CUTTER}"\\}`))?.[0];
  check('cabeca, chave, mola e duas hastes fazem o alicate, que herda o bonus', /forging_bonus": 4/.test(cutter), cutter);
  check('a chave de fenda volta gasta em 4', stackOf(SCREWDRIVER)?.durability_left === USES - CRAFT_WEAR, stackOf(SCREWDRIVER)?.durability_left);

  // Um duplo vira chapa, e a chapa vira fio.
  command(`setblock ${pos.join(' ')} tfg:copper_anvil`);
  if (!game.count(HAMMER)) game.give([HAMMER, 1]);
  hot(DOUBLE, 1070);
  game.click(pos, STICK);
  wait(5);
  put(HAMMER, HAMMER_SLOT);
  const plate = forge(DOUBLE, PLATE);
  check('o lingote duplo ainda vira chapa', plate?.item === PLATE, plate);
  call(['close']);
  wait(5);
  call(['open-inventory']);
  wait(5);
  game.fill(PLATE, [0]);
  game.fill(CUTTER, [1]);
  game.craft();
  check('chapa e alicate fazem um fio de cobre', game.count(WIRE) === 1 && game.count(PLATE) === 0, game.count(WIRE));
  check('o alicate volta gasto em 4', stackOf(CUTTER)?.durability_left === USES - CRAFT_WEAR, stackOf(CUTTER)?.durability_left);
  call(['open-inventory']);
  wait(5);
  picture('inventory');
  call(['close']);
  wait(5);

  command(`setblock ${pos.join(' ')} minecraft:air`);
  wait(3);
  call(['place', ...pos, '--item', WIRE]);
  wait(5);
  check('o fio vai para o mundo', game.block(pos).includes(WIRE), game.block(pos).slice(0, 90));
  call(['break', ...pos]);
  wait(10);
  check('e volta inteiro ao ser quebrado', game.owned(WIRE) === 1, game.owned(WIRE));
}, { draws: true });
