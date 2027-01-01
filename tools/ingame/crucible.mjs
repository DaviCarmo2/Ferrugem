// Do caulim e do grafite ao cadinho, no jogo de verdade: disco no chao, mo, argila refrataria,
// caulim assado no vaso, cadinho queimado, bronze sobre a forja e metal que viaja com ele. Grava
// imagens.
// Uso: node tools/ingame/crucible.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { play } from './harness.mjs';

const TABLE = 'minecraft:crafting_table';
const STICK = 'minecraft:stick';
const ANDESITE = 'minecraft:andesite';
const POLISHED = 'minecraft:polished_andesite';
const HAMMER = 'frg:stone_hammer';
const HANDSTONE = 'frg:handstone';
const QUERN = 'frg:quern';
const [RAW, CRUSHED, DUST, GRAPHITE] = ['frg:raw_graphite', 'frg:crushed_graphite', 'frg:graphite_dust', 'frg:graphite_powder'];
const [KAOLIN, KAOLINITE] = ['frg:kaolin_clay', 'frg:kaolinite_powder'];
const FIRE_CLAY = 'frg:fire_clay';
const UNFIRED = 'frg:unfired_crucible';
const CRUCIBLE = 'frg:crucible';
const VESSEL = 'frg:ceramic_vessel';
const MOLD = 'frg:ceramic_ingot_mold';
const FORGE = 'frg:charcoal_forge';
/** Ticks de uma volta da mo, em src/sim/quern.rs. */
const TURN = 90;
const FIRST = 300;
const OUTPUT = FIRST + 9;

await play('crucible', (game, pos) => {
  const { call, check, command, count, wait } = game;
  const [x, y, z] = pos;
  const set = (at, block) => { command(`setblock ${at.join(' ')} ${block}`); wait(3); };
  const picture = (what) => call(['screenshot', join(game.home, `crucible-${what}-${game.stamp}.png`)]);
  const slot = (number) => (call(['screen']).slots ?? []).find((seen) => seen.slot === number);
  const close = () => { call(['close']); wait(5); };
  const stackOf = (item) => game.slots().find((seen) => seen.item === item);
  const put = (item, to) => {
    call(['click-slot', stackOf(item).slot]);
    call(['click-slot', to, 'right']);
    if (call(['menu']).carried?.item) call(['click-slot', stackOf(item)?.slot ?? game.slots().find((seen) => !seen.item).slot]);
    wait(2);
  };
  const read = (at, path) => {
    const said = command(`data get block ${at.join(' ')} ${path}`).chat ?? [];
    return said.join(' ').match(/block data: (.*)/)?.[1];
  };
  const now = () => { command('time query gametime'); wait(2); return Number(game.message(/time is (\d+)/i)?.[1]); };
  /** Mira o ponto do bloco `at` e clica, com `item` na mao ou de mao vazia. */
  const aim = (at, [dx, dy, dz], item) => {
    call(['select', item ?? game.emptySlot()]);
    call(['look-at', at[0] + dx, at[1] + dy, at[2] + dz]);
    call(['use-item']);
    wait(3);
  };
  const stand = (to) => { command(`tp @s ${to.join(' ')}`); wait(5); };

  const walls = [[x - 1, y, z], [x + 1, y, z], [x, y, z + 1], [x, y, z - 1]];
  const coal = Array(5).fill('"minecraft:charcoal"').join(',');
  const light = (degrees, ticks = 1800) => set(pos, `${FORGE}[lit=true]{DataVersion:1,Temperature:${degrees}000,BurnTemperature:1350000,BurnTicks:${ticks},Lit:1b,Fuel:[${coal}]}`);

  // O cadinho sobre a forja.
  const pot = [x, y + 1, z];
  for (const wall of walls) set(wall, 'minecraft:stone');
  light(1300);
  game.give([CRUCIBLE, 1]);
  stand([x - 0.5, y + 1, z + 0.5]);
  // Sem agachar, o clique abre a forja.
  call(['place', ...pot, '--item', CRUCIBLE, '--sneak']);
  wait(25);
  check('a forja continua acesa com o cadinho em cima', game.block(pot).includes(CRUCIBLE) && game.isLit(pos), game.block(pot).slice(0, 100));
  const heat = Number(read(pot, 'Temperature')) / 1000;
  check('ele toma o calor da forja na hora', heat >= 1300 && heat <= 1350, heat);
  command('clear @s');
  game.give(['minecraft:copper_ingot', 5], ['frg:bismuth_ingot', 1], ['frg:zinc_ingot', 2], [MOLD, 2], [STICK, 1]);
  game.click(pot, STICK);
  wait(5);
  for (let i = 0; i < 5; i += 1) put('minecraft:copper_ingot', FIRST + i);
  put('frg:bismuth_ingot', FIRST + 5);
  for (const at of [6, 7]) put('frg:zinc_ingot', FIRST + at);
  check('cada espaco leva um item', slot(FIRST)?.count === 1 && count('minecraft:copper_ingot') === 0, slot(FIRST));
  picture('melting');
  game.until(() => Number(read(pot, 'Metal')) === 1152, 900);
  // Antes disso o molde levaria bismuto puro, que derrete primeiro.
  put(MOLD, OUTPUT);
  check('a saida aceita um molde', slot(OUTPUT)?.item === MOLD, slot(OUTPUT)?.item);
  wait(20);
  picture('bronze');
  game.until(() => /Metal: ?144/.test(read(pot, 'Items') ?? ''), 400);
  const left = Number(read(pot, 'Metal'));
  const parts = read(pot, 'Parts') ?? '';
  check('oito lingotes viram bronze, e o molde da saida se enche', left === 1152 - 144 && ['copper', 'bismuth', 'zinc'].every((metal) => parts.includes(metal)) && /bismuth_bronze/.test(read(pot, 'Items') ?? ''), { resta: left, itens: (read(pot, 'Items') ?? '').slice(0, 220) });
  // O molde derretido volta para a entrada e escorre de novo: nada se perde.
  call(['click-slot', OUTPUT]);
  call(['click-slot', FIRST]);
  wait(5);
  game.until(() => Number(read(pot, 'Metal')) === 1152, 900);
  check('na entrada, o molde derretido escorre de volta', Number(read(pot, 'Metal')) === 1152, Number(read(pot, 'Metal')));
  close();

  // Fora do fogo, esfria um grau por tick.
  set(pos, 'minecraft:stone');
  command('tick freeze');
  const before = Number(read(pot, 'Temperature'));
  command('tick step 20');
  wait(25);
  const after = Number(read(pot, 'Temperature'));
  command('tick unfreeze');
  check('fora do fogo, perde um grau por tick', before - after === 20_000, { antes: before, depois: after });

  // Quebrado, o metal vai junto; os itens caem.
  command('clear @s');
  call(['break', ...pot]);
  game.until(() => game.owned(CRUCIBLE) === 1);
  call(['collect', 6], { allowError: true });
  wait(5);
  const carried = stackOf(CRUCIBLE);
  check('quebrado, o cadinho leva o metal e solta o molde', count(CRUCIBLE) === 1 && count(MOLD) === 1 && /1152/.test(JSON.stringify(carried)), JSON.stringify(carried)?.slice(0, 260));
  call(['open-inventory']);
  wait(5);
  if (carried) for (let i = 0; i < 2; i += 1) { game.press([195, 136], [17 + 18 * carried.slot, 120]); wait(20); }
  picture('carried');
  close();
  call(['place', ...pot, '--item', CRUCIBLE]);
  wait(5);
  check('posto de novo, ele ainda tem o bronze', Number(read(pot, 'Metal')) === 1152 && (read(pot, 'Parts') ?? '').includes('bismuth'), read(pot, 'Metal'));
  game.reopen();
  check('mundo reaberto, o metal esta la', Number(read(pot, 'Metal')) === 1152, read(pot, 'Metal'));
  game.give([STICK, 1]);
  game.click(pot, STICK);
  wait(10);
  picture('solid');
  close();
  for (const at of [pot, pos, ...walls]) set(at, 'minecraft:air');
  command('clear @s');

  // O disco de caulim, em um torrao de terra ao lado do piso.
  const [cx, top, cz] = [x + 22, y - 1, z];
  command(`fill ${cx - 12} ${top - 10} ${cz - 12} ${cx + 12} ${top - 1} ${cz + 12} minecraft:dirt`);
  command(`fill ${cx - 12} ${top} ${cz - 12} ${cx + 12} ${top} ${cz + 12} minecraft:grass_block`);
  wait(5);
  command(`place feature frg:kaolin_disc ${cx} ${top + 1 - 3} ${cz}`);
  wait(5);
  const name = (at) => call(['block', ...at]).block.replace('minecraft:', '').replace('_kaolin_clay', '');
  const column = [0, 1, 2, 3, 4, 5, 6, 7].map((depth) => name([cx, top - depth, cz]));
  check('o disco troca a terra em tres cores, da vermelha a branca', column.join(' ') === 'frg:red frg:red frg:pink frg:pink frg:white frg:white frg:white dirt', column);
  const lily = [cx - 2, top + 1, cz];
  set(lily, 'frg:blood_lily');
  command(`fill ${cx - 9} ${top - 6} ${cz - 9} ${cx - 3} ${top} ${cz + 9} minecraft:air`);
  stand([cx - 7.5, top - 3, cz + 0.5]);
  command(`setblock ${cx - 8} ${top - 5} ${cz} minecraft:stone`);
  command('gamemode creative');
  call(['look-at', cx - 2, top - 1, cz + 0.5]);
  wait(10);
  picture('kaolin');
  stand([cx + 1.5, top + 1, cz + 0.5]);
  command('gamemode survival');
  game.give(['minecraft:iron_shovel', 1], ['minecraft:iron_pickaxe', 1]);
  call(['select', 'minecraft:iron_shovel']);
  for (const dz of [-1, 0, 1]) call(['break', cx, top, cz + dz]);
  call(['collect', 6], { allowError: true });
  game.until(() => game.owned(KAOLIN) >= 3);
  check('cada bloco de caulim da de uma a quatro argilas', game.owned(KAOLIN) >= 3 && game.owned(KAOLIN) <= 12, game.owned(KAOLIN));

  // Grafite.
  stand([x - 1.5, y, z + 0.5]);
  set(pos, 'frg:graphite_ore');
  call(['select', 'minecraft:iron_pickaxe']);
  call(['break', ...pos]);
  call(['collect', 6], { allowError: true });
  game.until(() => game.owned(RAW) === 1);
  check('o minerio de grafite da um grafite bruto', game.owned(RAW) === 1, game.owned(RAW));
  // O que ainda esta no chao seria recolhido depois da limpeza.
  command('kill @e[type=item]');
  command('clear @s');
  // Quem recolhe itens anda ate eles.
  stand([x - 1.5, y, z + 0.5]);

  // A mo.
  game.give([ANDESITE, 6], [POLISHED, 3], [STICK, 1], [RAW, 2], [HAMMER, 1]);
  set(pos, TABLE);
  game.click(pos, STICK);
  wait(5);
  game.fill(STICK, [0]);
  game.fill(ANDESITE, [3, 4, 5]);
  game.craft();
  game.click(pos, HANDSTONE);
  wait(5);
  game.fill(POLISHED, [0, 1, 2]);
  game.fill(ANDESITE, [3, 4, 5]);
  game.craft();
  check('a bancada faz a pedra de mao e a mo', count(HANDSTONE) === 1 && count(QUERN) === 1, { pedra: count(HANDSTONE), mo: count(QUERN) });
  set(pos, 'minecraft:air');
  call(['place', ...pos, '--item', QUERN]);
  wait(5);
  const [ABOVE, PILE, RIM, SIDE] = [[0.5, 0.625, 0.5], [0.5, 0.86, 0.5], [0.72, 0.86, 0.5], [0, 0.3, 0.5]];
  aim(pos, ABOVE);
  check('sem a pedra, a mo diz o que falta', !!game.until(() => game.message(/needs a handstone/), 40));
  aim(pos, ABOVE, HANDSTONE);
  check('a pedra de mao encaixa em cima', /handstone\\?"?\s*[:=]\s*\\?"?true/.test(game.block(pos)) && count(HANDSTONE) === 0, game.block(pos).slice(0, 140));
  aim(pos, ABOVE, RAW);
  check('o grafite entra na mo', count(RAW) === 0 && !!game.until(() => game.message(/Quern: 2 to grind, 0 ready/), 40));
  call(['look-at', x + 0.5, y + 0.5, z + 0.5]);
  wait(5);
  picture('quern');
  /** Gira a mo uma volta, contando os ticks ate ela parar. */
  const turn = () => {
    command('tick freeze');
    aim(pos, RIM);
    let left = Number(read(pos, 'Turning'));
    const ticks = left;
    command(`tick step ${left}`);
    game.until(() => { left = Number(read(pos, 'Turning')); return left === 0; }, 200);
    command('tick unfreeze');
    return ticks;
  };
  /** Clica na base ate sair de la tudo o que a mo ja moeu. */
  const collect = (item, wanted) => { aim(pos, SIDE); game.until(() => count(item) >= wanted); };
  const first = turn();
  collect(CRUSHED, 1);
  check('uma volta leva 90 ticks e moi um grafite', first === TURN && count(CRUSHED) === 1, { ticks: first, triturado: count(CRUSHED) });
  turn();
  collect(CRUSHED, 2);
  check('cada volta gasta um uso da pedra', count(CRUSHED) === 2 && /damage": ?2|damage: ?2/.test(read(pos, 'Items') ?? ''), read(pos, 'Items'));
  set([x, y, z + 2], TABLE);
  for (let i = 0; i < 2; i += 1) {
    game.click([x, y, z + 2], HAMMER);
    wait(5);
    game.fill(CRUSHED, [0]);
    game.fill(HAMMER, [1]);
    game.craft();
  }
  check('o martelo separa o po do grafite triturado', count(DUST) === 2 && count(HAMMER) === 1, { po: count(DUST), martelo: count(HAMMER) });
  aim(pos, ABOVE, DUST);
  turn();
  turn();
  collect(GRAPHITE, 8);
  check('cada po da quatro pos finos', count(GRAPHITE) === 8, count(GRAPHITE));
  game.give([DUST, 1]);
  aim(pos, ABOVE, DUST);
  aim(pos, PILE);
  game.until(() => count(DUST) === 1);
  check('de mao vazia, o monte volta', count(DUST) === 1, count(DUST));
  call(['select', game.emptySlot()]);
  call(['look-at', x + RIM[0], y + RIM[1], z + RIM[2]]);
  call(['key', 'shift', 'down']);
  wait(3);
  call(['use-item']);
  call(['key', 'shift', 'up']);
  wait(5);
  check('agachado, a pedra sai', count(HANDSTONE) === 1 && /handstone\\?"?\s*[:=]\s*\\?"?false/.test(game.block(pos)), count(HANDSTONE));
  aim(pos, ABOVE, HANDSTONE);
  call(['break', ...pos]);
  game.until(() => game.owned(QUERN) === 1);
  check('quebrada, a mo devolve a pedra', game.owned(HANDSTONE) === 1 && game.owned(QUERN) === 1, { pedra: game.owned(HANDSTONE), mo: game.owned(QUERN) });
  call(['collect', 6], { allowError: true });
  command('clear @s');

  // Caulim no vaso, dentro da forja.
  for (const wall of walls) set(wall, 'minecraft:stone');
  // Um vaso cheio de argila pesa: 32 levam uns 12 mil ticks ate os 500 graus.
  light(1000, 30_000);
  stand([x - 0.1, y + 1, z + 0.5]);
  game.give([VESSEL, 1], [KAOLIN, 32], [STICK, 1]);
  call(['select', KAOLIN]);
  game.swapHands();
  call(['select', VESSEL]);
  game.use();
  const stored = game.until(() => count(KAOLIN) === 0 && game.message(/Inside: 16 Kaolin Clay, 16 Kaolin Clay/));
  check('o vaso guarda 32 argilas de caulim', !!stored, stored?.[0] ?? count(KAOLIN));
  game.click(pos, VESSEL);
  wait(3);
  let baked = 0;
  for (let i = 0; i < 20 && !baked; i += 1) {
    game.sprint(1000);
    baked = [...(read(pos, 'Vessel') ?? '').matchAll(/kaolinite_powder", ?Count: ?(\d+)|Count: ?(\d+), ?Item: ?"frg:kaolinite_powder/g)].reduce((sum, found) => sum + Number(found[1] ?? found[2]), 0);
  }
  // Em 32 tentativas de 20%, a media e 6,4 e o desvio 2,3.
  check('a 500 graus, perto de um quinto do caulim vira po', baked >= 1 && baked <= 15, { po: baked });
  set(pos, 'minecraft:air');
  command('clear @s');
  command('kill @e[type=item]');

  // Argila refrataria e o cadinho cru.
  game.give([KAOLINITE, 20], [GRAPHITE, 20], ['minecraft:clay_ball', 5], [STICK, 1]);
  for (let i = 0; i < 5; i += 1) {
    game.click([x, y, z + 2], STICK);
    wait(5);
    game.fill(KAOLINITE, [0, 2, 6, 8]);
    game.fill(GRAPHITE, [1, 3, 5, 7]);
    game.fill('minecraft:clay_ball', [4]);
    game.craft();
  }
  check('vinte pos de cada e cinco argilas dao cinco argilas refratarias', count(FIRE_CLAY) === 5 && count(KAOLINITE) === 0, count(FIRE_CLAY));
  call(['select', FIRE_CLAY]);
  game.use();
  game.carve([1, 2, 3].flatMap((column) => [0, 1, 2, 3].map((row) => [column, row])));
  picture('knapping');
  close();
  check('o desenho em U da um cadinho cru', count(UNFIRED) === 1 && count(FIRE_CLAY) === 0, { cadinho: count(UNFIRED), argila: count(FIRE_CLAY) });

  // Queima no forno de cova, com o relogio adiantado.
  stand([x - 0.1, y + 1, z + 0.5]);
  game.give(['frg:straw', 8], ['minecraft:oak_log', 8], ['minecraft:flint_and_steel', 1]);
  game.click([x, y - 1, z], UNFIRED);
  for (let i = 0; i < 8; i += 1) game.click(pos, 'frg:straw');
  for (let i = 0; i < 8; i += 1) game.click(pos, 'minecraft:oak_log');
  game.click(pos, 'minecraft:flint_and_steel');
  wait(3);
  const lit = game.block(pos).includes('lit');
  command(`data merge block ${pos.join(' ')} {LitAt:${now() - 7990}L}`);
  game.until(() => !game.block(pos).includes('lit'), 100);
  command(`setblock ${x} ${y + 1} ${z} minecraft:air`);
  call(['select', game.emptySlot()]);
  call(['interact', ...pos, 'up']);
  wait(5);
  check('o forno de cova queima o cadinho', lit && count(CRUCIBLE) === 1, { aceso: lit, cadinho: count(CRUCIBLE) });
}, { draws: true });
