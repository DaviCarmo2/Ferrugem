// Aquece pecas de cobre na forja de verdade, sem janela, ate elas derreterem no vaso.
// Uso: node tools/ingame/hot-metal.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { play } from './harness.mjs';

const CHARCOAL = 'minecraft:charcoal';
const FLINT = 'minecraft:flint_and_steel';
const INGOT = 'minecraft:copper_ingot';
const PLATE = 'frg:copper_plate';
const VESSEL = 'frg:ceramic_vessel';
const MOLD = 'frg:ceramic_ingot_mold';
const STICK = 'minecraft:stick';

await play('hot-metal', (game, pos) => {
  const [x, y, z] = pos;
  const { call, check, command, count, sprint, wait } = game;
  const heat = (stack) => Number(/Temperature:(\d+)L/.exec(stack?.components ?? '')?.[1] ?? 0) / 1e6;
  const stackOf = (item) => game.slots().find((seen) => seen.item === item);
  const look = () => {
    game.click(pos, STICK);
    wait(5);
    const pieces = game.message(/Pieces in the forge: (\d+) of 5, the hottest at (\d+)/);
    const metal = game.message(/Vessel: \d+ °C, \d+ items, (\d+) mB/);
    return { pieces: Number(pieces?.[1]), hottest: Number(pieces?.[2]), metal: Number(metal?.[1]) };
  };
  const takeOut = () => { call(['select', game.emptySlot()]); call(['interact', ...pos, 'up']); wait(5); };

  // Um lingote morno, de um tick atras, perde o calor sozinho e volta a empilhar.
  game.give([INGOT, 5]);
  command('gamemode survival');
  command('time query gametime');
  wait(2);
  const now = Number(game.message(/time is (\d+)/i)?.[1]);
  command(`give @s ${INGOT}[frg:heat={Temperature:20000000L,MeasuredAt:${now}L}] 1`);
  wait(5);
  const warm = game.slots().filter((seen) => seen.item === INGOT).length;
  wait(80);
  const cooled = game.slots().filter((seen) => seen.item === INGOT);
  check('a peca morna fica a parte e perde o calor ao esfriar', warm === 2 && cooled.every((seen) => heat(seen) === 0), { pilhas: warm, depois: cooled.map((seen) => seen.components) });

  // O molde entrega a peca com o calor do metal.
  command('time query gametime');
  wait(2);
  const later = Number(game.message(/time is (\d+)/i)?.[1]);
  command(`clear @s ${INGOT}`);
  command(`give @s ${MOLD}[frg:mold={Metal:144,Temperature:900000000L,MeasuredAt:${later}L}]`);
  wait(5);
  call(['select', MOLD]);
  game.use();
  check('o lingote sai quente do molde', heat(stackOf(INGOT)) > 850 && heat(stackOf(INGOT)) < 900, heat(stackOf(INGOT)));
  command('clear @s');

  game.give([CHARCOAL, 5], [FLINT, 1], [VESSEL, 1], [INGOT, 6], [PLATE, 1], [STICK, 1]);
  for (const wall of [[x - 1, y, z], [x + 1, y, z], [x, y, z + 1], [x, y, z - 1]]) command(`setblock ${wall.join(' ')} minecraft:stone`);
  command(`setblock ${pos.join(' ')} frg:charcoal_pile[layers=7]`);
  call(['tp', x - 0.5, y + 1, z + 0.5]);
  wait(5);
  command('tick freeze');
  game.click(pos, FLINT);
  wait(3);
  for (let i = 0; i < 5; i += 1) { game.click(pos, CHARCOAL); wait(3); }
  game.click(pos, PLATE);
  wait(3);
  for (let i = 0; i < 6; i += 1) { game.click(pos, INGOT); wait(3); }
  check('a forja aceita 5 pecas e recusa a sexta', count(PLATE) === 0 && count(INGOT) === 2, { chapa: count(PLATE), lingotes: count(INGOT) });

  sprint(700);
  const early = look();
  check('as pecas esquentam com a forja', early.pieces === 5 && early.hottest > 300, early);
  takeOut();
  const out = stackOf(INGOT) && game.slots().filter((seen) => seen.item === INGOT).map(heat).sort((a, b) => b - a)[0];
  check('de mao vazia sai uma peca, com o calor dela', count(INGOT) === 3 && Math.abs(out - early.hottest) <= 2, { calor: out, forja: early.hottest });

  // Sem vaso, o que derrete se perde. Com vaso, escorre para ele.
  game.click(pos, VESSEL);
  wait(3);
  let seen = look();
  for (let i = 0; i < 40 && seen.pieces > 1; i += 1) { sprint(100); seen = look(); }
  check('o lingote derrete antes da chapa, mais pesada', seen.pieces === 1 && seen.metal === 3 * 144, seen);
  for (let i = 0; i < 40 && seen.metal === 3 * 144; i += 1) { sprint(100); seen = look(); }
  check('o vaso recolhe todo o metal', seen.metal === 4 * 144, seen);
  command('tick unfreeze');
  call(['select', game.emptySlot()]);
  call(['break', ...pos]);
  call(['tp', x + 0.5, y, z + 0.5]);
  wait(40);
  check('quebrar a forja devolve o vaso', count(VESSEL) === 1);
});
