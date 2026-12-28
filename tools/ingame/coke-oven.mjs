#!/usr/bin/env node
/**
 * Prova no jogo os tijolos e o forno de coque: a forma de madeira, os dois tijolos queimados no
 * forno de cova, os blocos com argamassa, a chave de boca, e o carvao que vira coque no cubo.
 *
 *   node tools/ingame/coke-oven.mjs .runtime/launcher/versions/native-0342a42-XXXXXXXXXXXX
 */
import { join } from 'node:path';
import { play } from './harness.mjs';

const FORM = 'tfg:brick_wooden_form';
const EMPTY_FORM = 'tfg:empty_wooden_form';
const SAW = 'tfg:copper_saw';
const KNIFE = 'tfg:stone_knife';
const FIRE_CLAY = 'tfg:fire_clay';
const [RAW_FIRE_BRICK, FIRE_BRICK, FIRE_BRICKS] = ['tfg:unfired_fire_brick', 'tfg:fire_brick', 'tfg:fire_bricks'];
const [RAW_COKE_BRICK, COKE_BRICK, COKE_BRICKS] = ['tfg:compressed_coke_clay', 'tfg:coke_oven_brick', 'tfg:coke_oven_bricks'];
const MORTAR = 'tfg:mortar';
const WRENCH = 'tfg:copper_wrench';
const OVEN = 'tfg:coke_oven';
const [COAL, COKE, LOG, CHARCOAL] = ['minecraft:coal', 'tfg:coke', 'minecraft:oak_log', 'minecraft:charcoal'];
const STICK = 'minecraft:stick';
const [INPUT, OUTPUT] = [300, 301];

await play('coke-oven', (game, pos) => {
  const { call, check, command, count, wait } = game;
  const [x, y, z] = pos;
  const read = (at, path) => (command(`data get block ${at.join(' ')} ${path}`).chat ?? []).join(' ').match(/block data: (.*)/)?.[1];
  const now = () => { command('time query gametime'); wait(2); return Number(game.message(/time is (\d+)/i)?.[1]); };
  const picture = (what) => call(['screenshot', join(game.home, `coke-oven-${what}-${game.stamp}.png`)]);
  const close = () => { call(['close']); wait(5); };
  const slot = (number) => (call(['screen']).slots ?? []).find((seen) => seen.slot === number);
  /** Monta na bancada, que fica duas casas atras: pares [item, espacos da grade]. */
  const bench = [x, y, z + 2];
  const assemble = (...parts) => {
    command(`setblock ${bench.join(' ')} minecraft:crafting_table`);
    game.click(bench, STICK);
    wait(5);
    for (const [item, slots] of parts) game.fill(item, slots);
    game.craft();
  };
  const has = (item) => JSON.stringify(game.slots().find((seen) => seen.item === item) ?? null);

  // A forma de tijolo, e os dois tijolos crus. No criativo, lascar nao gasta a argila.
  command('gamemode survival');
  game.give(['minecraft:oak_planks', 4], [SAW, 1], [KNIFE, 1], [STICK, 1]);
  assemble(['minecraft:oak_planks', [1, 2, 4, 5]], [SAW, [3]]);
  check('quatro tabuas e a serra dao a forma vazia', count(EMPTY_FORM) === 1 && /damage/.test(has(SAW)), has(SAW));
  assemble([KNIFE, [0]], [EMPTY_FORM, [4]]);
  check('a faca faz dela uma forma de tijolo', count(FORM) === 1 && count(KNIFE) === 1, { forma: count(FORM), faca: has(KNIFE) });
  game.give(['minecraft:clay_ball', 6], ['minecraft:sand', 10], [FIRE_CLAY, 5]);
  for (let i = 0; i < 2; i += 1) assemble(['minecraft:clay_ball', [0, 1, 2]], ['minecraft:sand', [3, 5, 6, 7, 8]], [FORM, [4]]);
  check('tres argilas e cinco areias dao uma argila de coque, e a forma fica', count(RAW_COKE_BRICK) === 2 && count(FORM) === 1, { argila: count(RAW_COKE_BRICK), forma: count(FORM) });
  call(['select', FIRE_CLAY]);
  game.use();
  // Tres faixas: lasca as linhas 1 e 3.
  game.carve([1, 3].flatMap((row) => [0, 1, 2, 3, 4].map((column) => [column, row])));
  close();
  check('cinco argilas refratarias lascadas dao tres tijolos crus', count(RAW_FIRE_BRICK) === 3 && count(FIRE_CLAY) === 0, { tijolos: count(RAW_FIRE_BRICK), argila: count(FIRE_CLAY) });

  // Os dois no mesmo forno de cova.
  const walls = [[x - 1, y, z], [x + 1, y, z], [x, y, z + 1], [x, y, z - 1]];
  for (const wall of walls) command(`setblock ${wall.join(' ')} minecraft:stone`);
  // Em cima da parede oeste, olhando para dentro da cova, com a barra livre.
  command(`tp @s ${x - 0.5} ${y + 1} ${z + 0.5}`);
  command('clear @s');
  wait(5);
  game.give([RAW_COKE_BRICK, 2], [RAW_FIRE_BRICK, 3], ['tfg:straw', 8], [LOG, 8], ['minecraft:flint_and_steel', 1]);
  const floor = [x, y - 1, z];
  game.click(floor, RAW_COKE_BRICK);
  wait(3);
  game.click(pos, RAW_FIRE_BRICK);
  wait(3);
  check('os dois tijolos dividem a cova', count(RAW_COKE_BRICK) === 1 && count(RAW_FIRE_BRICK) === 2, { coque: count(RAW_COKE_BRICK), refratario: count(RAW_FIRE_BRICK), cova: game.block(pos).slice(0, 90) });
  for (let i = 0; i < 8; i += 1) game.click(pos, 'tfg:straw');
  for (let i = 0; i < 8; i += 1) game.click(pos, LOG);
  game.click(pos, 'minecraft:flint_and_steel');
  wait(3);
  command(`data merge block ${pos.join(' ')} {LitAt:${now() - 7990}L}`);
  game.until(() => !game.block(pos).includes('lit'), 100);
  command(`setblock ${x} ${y + 1} ${z} minecraft:air`);
  call(['break', ...pos], { allowError: true });
  game.until(() => game.owned(COKE_BRICK) === 1 && game.owned(FIRE_BRICK) === 1);
  check('o forno de cova queima os dois', game.owned(COKE_BRICK) === 1 && game.owned(FIRE_BRICK) === 1, { coque: game.owned(COKE_BRICK), refratario: game.owned(FIRE_BRICK) });
  for (const wall of walls) command(`setblock ${wall.join(' ')} minecraft:air`);
  command('clear @s');
  command('kill @e[type=item]');
  command(`tp @s ${x + 0.5} ${y} ${z + 3.5}`);
  wait(5);

  // Blocos, chave e forno.
  game.give([FIRE_BRICK, 5], [COKE_BRICK, 4], [MORTAR, 9], [STICK, 1]);
  assemble([FIRE_BRICK, [0, 2, 4, 6, 8]], [MORTAR, [1, 3, 5, 7]]);
  assemble([COKE_BRICK, [1, 3, 5, 7]], [MORTAR, [0, 2, 4, 6, 8]]);
  check('argamassa une cinco refratarios em dois blocos e quatro de coque em um', count(FIRE_BRICKS) === 2 && count(COKE_BRICKS) === 1 && count(MORTAR) === 0, { refratario: count(FIRE_BRICKS), coque: count(COKE_BRICKS), argamassa: count(MORTAR) });
  game.give(['tfg:copper_wrench_head', 1], ['tfg:copper_rod', 2], ['tfg:copper_screwdriver', 1], ['tfg:copper_bolt', 1], [COKE_BRICKS, 3], ['tfg:wrought_iron_plate', 4]);
  assemble(['tfg:copper_wrench_head', [0]], ['tfg:copper_rod', [1, 4]], ['tfg:copper_screwdriver', [2]], ['tfg:copper_bolt', [3]]);
  check('cabeca, hastes e parafuso dao a chave de boca', count(WRENCH) === 1 && count('tfg:copper_screwdriver') === 1, has(WRENCH));
  assemble([COKE_BRICKS, [0, 2, 6, 8]], ['tfg:wrought_iron_plate', [1, 3, 5, 7]], [WRENCH, [4]]);
  check('quatro blocos, quatro chapas e a chave dao o forno de coque', count(OVEN) === 1 && count(WRENCH) === 1 && /damage/.test(has(WRENCH)), has(WRENCH));

  // O cubo, com o controlador virado para o jogador.
  command(`fill ${x - 1} ${y} ${z - 2} ${x + 1} ${y + 2} ${z} ${COKE_BRICKS}`);
  const [door, core] = [[x, y + 1, z], [x, y + 1, z - 1]];
  command(`setblock ${core.join(' ')} minecraft:air`);
  command(`setblock ${door.join(' ')} minecraft:air`);
  wait(5);
  call(['place', ...door, '--item', OVEN]);
  wait(25);
  check('o controlador fecha o cubo', read(door, 'Built') === '1', { bloco: game.block(door).slice(0, 120), inteiro: read(door, 'Built') });
  command('clear @s');
  game.give([COAL, 3], [LOG, 1], ['minecraft:bucket', 1], [STICK, 1]);
  /** A frente e a unica face que o cubo deixa a mostra. */
  const knock = (item) => { call(['select', item]); call(['interact', ...door, 'south']); wait(5); };
  const open = () => knock(STICK);
  const put = (item, to) => { call(['click-slot', game.slots().find((seen) => seen.item === item).slot]); call(['click-slot', to]); wait(3); };
  open();
  put(COAL, INPUT);
  wait(10);
  picture('working');
  close();
  check('o carvao entra um por vez, sem combustivel', /coal_to_coke/.test(read(door, 'Recipe') ?? '') && game.isLit(door), { receita: read(door, 'Recipe'), aceso: game.isLit(door) });
  // Quase tudo em ritmo acelerado, e o fim contado tick a tick com o relogio parado.
  const progress = () => Number(read(door, 'Progress'));
  game.sprint(700);
  command('tick freeze');
  wait(5);
  command(`tick step ${899 - progress()}`);
  game.until(() => progress() === 899, 400);
  const before = `${progress()} ${read(door, 'Items')}`;
  command('tick step 1');
  game.until(() => /tfg:coke/.test(read(door, 'Items') ?? ''), 40);
  const after = read(door, 'Items') ?? '';
  command('tick unfreeze');
  check('no tick 900 sai um coque', /^899 /.test(before) && !/tfg:coke/.test(before) && /tfg:coke/.test(after), { antes: before.slice(0, 120), depois: after.slice(0, 160) });
  game.sprint(1850);
  const creosote = () => Number((read(door, 'fluids[0]') ?? '').match(/Amount: ?(\d+)/)?.[1] ?? 0);
  check('tres carvoes dao tres coques e 1500 mB de creosoto', /count: 3[^}]*tfg:coke/.test(read(door, 'Items') ?? '') && creosote() === 1500, { itens: read(door, 'Items'), creosoto: creosote() });
  knock('minecraft:bucket');
  check('o balde leva o creosoto', count('tfg:creosote_bucket') === 1 && creosote() === 500, { balde: count('tfg:creosote_bucket'), resta: creosote() });
  open();
  call(['click-slot', OUTPUT]);
  call(['click-slot', game.slots().find((seen) => !seen.item).slot]);
  check('o coque vai para a mao', count(COKE) === 3 && !slot(OUTPUT)?.item, count(COKE));
  put(LOG, INPUT);
  close();

  // Um tijolo a menos abre o forno: o que assava se perde.
  wait(20);
  const working = game.isLit(door);
  command(`setblock ${x} ${y + 2} ${z - 1} minecraft:air`);
  wait(30);
  open();
  picture('open');
  check('sem um tijolo, ele apaga e perde o que assava', working && !game.isLit(door) && read(door, 'Built') === '0' && !read(door, 'Recipe'), { aceso: working, inteiro: read(door, 'Built') });
  close();
  command(`setblock ${x} ${y + 2} ${z - 1} ${COKE_BRICKS}`);
  game.give([LOG, 1]);
  open();
  put(LOG, INPUT);
  close();
  game.reopen();
  game.until(() => game.isLit(door), 100);
  game.sprint(920);
  check('fechado de novo e com o mundo reaberto, a tora vira carvao vegetal', new RegExp(CHARCOAL).test(read(door, 'Items') ?? '') && creosote() === 750, { itens: read(door, 'Items'), creosoto: creosote() });
  check('sem mais nada na entrada, ele apaga', !!game.until(() => !game.isLit(door)), game.block(door).slice(0, 120));
  // De frente para o cubo, sem a bancada no caminho.
  command(`setblock ${bench.join(' ')} minecraft:air`);
  command(`tp @s ${x + 2.5} ${y + 1} ${z + 4.5} 150 5`);
  wait(20);
  picture('built');
}, { draws: true });
