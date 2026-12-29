// O minerio triturado na mo e lavado na agua, no jogo de verdade: quanto sai do pobre, do normal e do
// rico, a lavagem no barril e na agua do mundo, os montinhos de po na bancada, e quanto metal cada
// forma da no vaso. Grava imagens.
// Uso: node tools/ingame/crushing.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { play } from './harness.mjs';

const ORE = 'native_copper';
const [POOR, NORMAL, RICH] = ['poor', 'normal', 'rich'].map((grade) => `frg:${grade}_${ORE}`);
const [CRUSHED, WASHED, SMALL, DUST] = [`frg:crushed_${ORE}`, `frg:washed_${ORE}`, `frg:small_${ORE}_dust`, `frg:${ORE}_dust`];
const [QUERN, HANDSTONE, BARREL, VESSEL] = ['frg:quern', 'frg:handstone', 'frg:barrel', 'frg:ceramic_vessel'];
const [CHARCOAL, FLINT, STICK, WATER] = ['minecraft:charcoal', 'minecraft:flint_and_steel', 'minecraft:stick', 'minecraft:water_bucket'];
/** O espaco do barril, na conta da tela. */
const BARREL_SLOT = 300;
/** O que cada forma rende, em mB, de recipes.material_ores.js do pack. */
const YIELD = { [WASHED]: 100, [CRUSHED]: 80, [SMALL]: 36, [DUST]: 144 };

await play('crushing', (game, [x, y, z]) => {
  const { call, check, command, count, sprint, wait } = game;
  const set = (at, block) => { command(`setblock ${at.join(' ')} ${block}`); wait(3); };
  const picture = (what) => call(['screenshot', join(game.home, `crushing-${what}-${game.stamp}.png`)]);
  const read = (at, path) => (command(`data get block ${at.join(' ')} ${path}`).chat ?? []).join(' ').match(/block data: (.*)/)?.[1];
  const aim = (at, [dx, dy, dz], item) => {
    call(['select', item ?? game.emptySlot()]);
    call(['look-at', at[0] + dx, at[1] + dy, at[2] + dz]);
    call(['use-item']);
    wait(3);
  };
  const [ABOVE, RIM, SIDE] = [[0.5, 0.625, 0.5], [0.72, 0.86, 0.5], [0, 0.3, 0.5]];

  // A mo.
  command('gamemode survival');
  command('clear @s');
  const quern = [x, y, z];
  command(`tp @s ${x - 1} ${y} ${z + 0.5} -90 40`);
  set(quern, QUERN);
  game.give([HANDSTONE, 1], [NORMAL, 3], [POOR, 2], [RICH, 1]);
  aim(quern, ABOVE, HANDSTONE);
  const grind = (item, times, result, wanted) => {
    aim(quern, ABOVE, item);
    for (let i = 0; i < times; i += 1) {
      aim(quern, RIM);
      game.until(() => Number(read(quern, 'Turning')) === 0, 200);
    }
    aim(quern, SIDE);
    game.until(() => count(result) >= wanted);
  };
  grind(NORMAL, 3, CRUSHED, 3);
  check('tres minerios normais dao tres triturados', count(CRUSHED) === 3 && count(NORMAL) === 0, count(CRUSHED));
  grind(RICH, 1, CRUSHED, 5);
  check('um rico da dois', count(CRUSHED) === 5, count(CRUSHED));
  grind(POOR, 2, SMALL, 4);
  check('dois pobres dao quatro punhados de po', count(SMALL) === 4, count(SMALL));

  // Quatro punhados sao um po.
  const table = [x, y, z - 2];
  set(table, 'minecraft:crafting_table');
  command(`tp @s ${x - 1} ${y} ${z - 1.5} -90 40`);
  wait(5);
  game.click(table);
  wait(5);
  game.fill(SMALL, [0, 1, 3, 4]);
  game.craft();
  check('quatro punhados viram um po na bancada', count(DUST) === 1 && count(SMALL) === 0, { po: count(DUST), punhados: count(SMALL) });

  // No barril aberto com agua, 10 mB cada.
  const barrel = [x, y, z + 3];
  set(barrel, BARREL);
  command(`tp @s ${x - 1} ${y} ${z + 3.5} -90 40`);
  wait(5);
  game.give([WATER, 1], [STICK, 1]);
  game.click(barrel, WATER);
  wait(5);
  game.click(barrel, STICK);
  wait(5);
  call(['click-slot', game.slots().find((seen) => seen.item === CRUSHED).slot]);
  call(['click-slot', BARREL_SLOT]);
  const bathed = () => (call(['screen']).slots ?? []).find((seen) => seen.slot === BARREL_SLOT);
  game.until(() => bathed()?.item === WASHED, 100);
  picture('barrel');
  const left = Number(/Amount: (\d+)/.exec(read(barrel, 'fluids[0]') ?? '')?.[1]);
  check('no barril, cinco triturados saem lavados e gastam 50 mB', bathed()?.item === WASHED && bathed().count === 5 && left === 950, { espaco: bathed(), left });
  call(['close']);
  wait(5);

  // Na agua do mundo.
  const pool = [x + 3, y - 1, z];
  for (const [dx, dz] of [[-1, 0], [1, 0], [0, -1], [0, 1]]) set([pool[0] + dx, pool[1], pool[2] + dz], 'minecraft:stone');
  set([pool[0], pool[1] - 1, pool[2]], 'minecraft:stone');
  set(pool, 'minecraft:water');
  const seen = () => call(['entities', 12, 'item']).entities.map((entity) => entity.item).filter(Boolean);
  // Duas pilhas ao mesmo tempo, uma no seco e outra na agua: a comparacao nao depende de tempo.
  const drop = ([ex, ey, ez], count) => command(`summon item ${ex + 0.5} ${ey} ${ez + 0.5} {Item:{id:"${CRUSHED}",count:${count}},PickupDelay:400}`);
  drop([x, y + 0.5, z + 2], 4);
  drop([pool[0], pool[1] + 2.5, pool[2]], 5);
  game.until(() => seen().some((item) => item.item === WASHED), 100);
  wait(20);
  const thrown = seen();
  const fell = (item, count) => thrown.some((stack) => stack.item === item && stack.count === count);
  command(`tp @s ${pool[0] - 1.5} ${y + 0.2} ${pool[2] + 2.5} -140 40`);
  wait(10);
  picture('pool');
  check('atirados na agua, cinco triturados saem lavados, e quatro no seco ficam como estavam', fell(WASHED, 5) && fell(CRUSHED, 4) && thrown.length === 2, thrown);
  // O bruto nao muda na agua.
  command(`summon item ${pool[0] + 0.5} ${pool[1] + 1} ${pool[2] + 0.5} {Item:{id:"${NORMAL}",count:1},PickupDelay:400}`);
  wait(40);
  check('o minerio bruto nao se lava', seen().some((item) => item.item === NORMAL), seen());
  command('kill @e[type=item]');

  // Quanto metal da cada forma: as quatro juntas no vaso, sobre a forja.
  command('clear @s');
  const forge = [x, y, z + 7];
  const [fx, fy, fz] = forge;
  for (const wall of [[fx - 1, fy, fz], [fx + 1, fy, fz], [fx, fy, fz + 1], [fx, fy, fz - 1], [fx, fy - 1, fz]]) set(wall, 'minecraft:stone');
  set(forge, 'frg:charcoal_pile[layers=7]');
  command(`tp @s ${fx - 0.5} ${fy + 1} ${fz + 0.5} -90 60`);
  wait(5);
  game.give([VESSEL, 1], [WASHED, 1], [CRUSHED, 1], [SMALL, 2], [DUST, 1], [CHARCOAL, 5], [FLINT, 1], [STICK, 1]);
  for (const item of [WASHED, CRUSHED, SMALL, DUST]) {
    call(['select', item]);
    game.swapHands();
    call(['select', VESSEL]);
    game.use();
  }
  const listed = game.message(/Inside: .*/)?.[0];
  check('o vaso guarda as quatro formas e as chama pelo nome', listed === 'Inside: 1 Washed Native Copper Ore, 1 Crushed Native Copper Ore, 2 Small Pile of Native Copper Dust, 1 Native Copper Dust', listed);
  picture('vessel');
  command('tick freeze');
  game.click(forge, FLINT);
  wait(3);
  game.click(forge, VESSEL);
  wait(3);
  for (let i = 0; i < 5; i += 1) { game.click(forge, CHARCOAL); wait(3); }
  const wanted = YIELD[WASHED] + YIELD[CRUSHED] + 2 * YIELD[SMALL] + YIELD[DUST];
  let metal;
  for (let round = 0; round < 12 && metal !== wanted; round += 1) {
    sprint(300);
    game.click(forge, STICK);
    wait(5);
    metal = Number(game.message(/items, (\d+) mB of copper, molten/)?.[1] ?? 0);
  }
  command('tick unfreeze');
  check(`juntas elas dao ${wanted} mB de cobre`, metal === wanted, metal);

  command('gamemode creative');
  command('clear @s');
  for (const ore of [ORE, 'hematite']) for (const item of [`normal_${ore}`, `crushed_${ore}`, `washed_${ore}`, `small_${ore}_dust`, `${ore}_dust`]) call(['give', `frg:${item}`, 1]);
  call(['open-inventory']);
  wait(10);
  picture('items');
  call(['close']);
}, { draws: true });
