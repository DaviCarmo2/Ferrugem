// A fornalha de ligas e o compressor a vapor, no jogo de verdade: vapor da caldeira encostada, as
// quatro receitas, o molde que fica e a saida de vapor. Grava imagens.
// Uso: node tools/ingame/steam-machines.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { play } from './harness.mjs';

const [BOILER, SMELTER, COMPRESSOR] = ['frg:steam_boiler', 'frg:steam_alloy_smelter', 'frg:steam_compressor'];
const [SULFUR, RAW, INGOT, SHEET] = ['frg:sulfur_powder', 'frg:raw_rubber', 'frg:rubber_ingot', 'frg:rubber_plate'];
const [PLATE_MOLD, BALL_MOLD, GLASS, TUBE] = ['frg:plate_mold', 'frg:ball_mold', 'frg:glass_dust', 'frg:glass_tube'];
const [CHIPBOARD, WOOD] = ['frg:chipboard_composite', 'frg:wood_plate'];
const STICK = 'minecraft:stick';
/** Os espacos do menu: duas entradas e a saida. */
const [LEFT, RIGHT, OUTPUT] = [300, 301, 302];

await play('steam-machines', (game, pos) => {
  const { call, check, command, count, wait } = game;
  const [x, y, z] = pos;
  const [boiler, smelter, compressor] = [pos, [x + 1, y, z], [x - 1, y, z]];
  const set = (at, block) => { command(`setblock ${at.join(' ')} ${block}`); wait(2); };
  const picture = (what) => call(['screenshot', join(game.home, `steam-machines-${what}-${game.stamp}.png`)]);
  const read = (at, path = '') => (command(`data get block ${at.join(' ')} ${path}`).chat ?? []).join(' ').match(/block data: (.*)/)?.[1];
  const number = (at, path) => Number(/^-?\d+/.exec(read(at, path) ?? '')?.[0] ?? NaN);
  const steam = (at) => number(at, 'fluids[0].Amount');
  const fill = (at, mb) => { command(`data merge block ${at.join(' ')} {fluids:[{Fluid:"frg:steam",Amount:${mb}}]}`); wait(2); };
  const open = (at) => { call(['select', STICK]); call(['interact', ...at, 'south']); wait(5); };
  const close = () => { call(['close']); wait(5); };
  const slot = (number) => (call(['screen']).slots ?? []).find((seen) => seen.slot === number);
  const put = (item, to) => { call(['click-slot', game.slots().find((seen) => seen.item === item).slot]); call(['click-slot', to]); wait(3); };
  const take = () => { call(['click-slot', OUTPUT, 'shift']); wait(3); };
  const health = () => { command('data get entity @s Health'); wait(2); return Number(game.message(/entity data: ([\d.]+)f/)?.[1]); };

  // O vapor passa da caldeira para as duas.
  set(boiler, `${BOILER}[facing=south]`);
  for (const [at, block] of [[smelter, SMELTER], [compressor, COMPRESSOR]]) set(at, `${block}[facing=south]`);
  // A caldeira da tudo o que tem ao primeiro vizinho com lugar, e so entao passa ao outro.
  const pushed = [0, 1].map(() => {
    command(`data merge block ${boiler.join(' ')} {fluids:[{Fluid:"minecraft:water",Amount:16000},{Fluid:"frg:steam",Amount:16000}]}`);
    wait(10);
    return [steam(smelter), steam(compressor)];
  });
  check('a caldeira encostada enche uma maquina de vapor, e depois a outra', pushed[0].filter((mb) => mb > 15_000).length === 1 && pushed[1].every((mb) => mb > 15_000), pushed);
  set(boiler, 'frg:steel_brick_casing');
  for (const at of [smelter, compressor]) fill(at, 16_000);
  command('gamemode survival');
  command(`tp @s ${x + 0.5} ${y} ${z + 3.2} 180 20`);
  game.give([STICK, 1], [SULFUR, 8], [RAW, 6], [PLATE_MOLD, 1], [BALL_MOLD, 1], [GLASS, 1], [CHIPBOARD, 3]);
  wait(5);

  // Borracha: enxofre e borracha crua viram lingote, e dois lingotes, uma placa.
  open(smelter);
  put(SULFUR, LEFT);
  put(RAW, RIGHT);
  game.until(() => number(smelter, 'Progress') > 30, 80);
  picture('smelter');
  const running = { aceso: game.isLit(smelter), enxofre: slot(LEFT)?.count, crua: slot(RIGHT)?.count };
  check('a fornalha acende e gasta quatro de enxofre e tres borrachas cruas', running.aceso && running.enxofre === 4 && running.crua === 3, running);
  const before = steam(smelter);
  const from = number(smelter, 'Progress');
  wait(20);
  const [spent, done] = [before - steam(smelter), number(smelter, 'Progress') - from];
  check('cada tick gasta 14 mB de vapor', Math.abs(spent - 14 * done) <= 42 && spent > 0, { vapor: spent, ticks: done });
  game.sprint(200);
  check('duas rodadas dao dois lingotes de borracha', slot(OUTPUT)?.item === INGOT && slot(OUTPUT)?.count === 2 && !slot(LEFT)?.item && !slot(RIGHT)?.item, slot(OUTPUT));
  call(['click-slot', game.slots().find((seen) => seen.item === STICK).slot]);
  call(['click-slot', OUTPUT]);
  const refused = slot(OUTPUT)?.item === INGOT;
  call(['click-slot', game.slots().find((seen) => !seen.item).slot]);
  wait(3);
  check('nada entra pela saida', refused, slot(OUTPUT)?.item);
  take();
  put(INGOT, LEFT);
  put(PLATE_MOLD, RIGHT);
  game.until(() => slot(OUTPUT)?.item === SHEET, 60);
  check('dois lingotes e o molde de chapa dao uma placa, e o molde fica', slot(OUTPUT)?.item === SHEET && slot(OUTPUT)?.count === 1 && slot(RIGHT)?.item === PLATE_MOLD && !slot(LEFT)?.item, { saida: slot(OUTPUT)?.item, molde: slot(RIGHT)?.item });
  take();
  call(['click-slot', RIGHT, 'shift']);
  wait(3);
  check('a placa e o molde vao para a mochila', count(SHEET) === 1 && count(PLATE_MOLD) === 1);
  put(GLASS, LEFT);
  put(BALL_MOLD, RIGHT);
  game.until(() => number(smelter, 'Progress') > 0);
  game.sprint(165);
  check('po de vidro e o molde de bola dao um tubo de vidro', slot(OUTPUT)?.item === TUBE && slot(RIGHT)?.item === BALL_MOLD, slot(OUTPUT)?.item);
  take();
  close();

  // O compressor, e a falta de vapor.
  fill(compressor, 1_000);
  open(compressor);
  put(CHIPBOARD, LEFT);
  game.sprint(120);
  picture('starved');
  const dry = { vapor: steam(compressor), passo: number(compressor, 'Progress') };
  check('sem vapor, o trabalho volta ao comeco e a tela avisa', dry.vapor < 14 && dry.passo <= 1 && !slot(OUTPUT)?.item, dry);
  fill(compressor, 16_000);
  game.sprint(205);
  check('com vapor, um aglomerado vira uma placa de madeira', slot(OUTPUT)?.item === WOOD && slot(OUTPUT)?.count === 1, slot(OUTPUT)?.item);

  // A saida tampada segura a proxima rodada. A segunda ja corre; falta a terceira.
  const mouth = [x - 1, y, z + 1];
  set(mouth, 'minecraft:stone');
  game.sprint(210);
  const held = { prontas: slot(OUTPUT)?.count, resta: slot(LEFT)?.count, passo: number(compressor, 'Progress'), solta: number(compressor, 'Vents') };
  picture('blocked');
  check('com a saida tampada, ela termina e nao comeca outra', held.prontas === 2 && held.resta === 1 && held.solta === 1 && !game.isLit(compressor), held);
  close();
  set(mouth, 'minecraft:air');
  check('livre, ela solta o vapor e segue', !!game.until(() => game.isLit(compressor) && number(compressor, 'Vents') === 0, 40), { solta: number(compressor, 'Vents') });
  // Quem esta na frente se queima.
  command('gamerule natural_health_regeneration false');
  game.sprint(110);
  command(`tp @s ${mouth[0] + 0.5} ${y} ${mouth[2] + 0.5} 180 20`);
  wait(5);
  const whole = health();
  game.until(() => !game.isLit(compressor), 160);
  wait(5);
  const hurt = health();
  check('o vapor queima quem esta na frente', whole === 20 && hurt === 8, { antes: whole, depois: hurt });
  game.reopen();
  check('mundo reaberto, a maquina guarda o que tinha', /wood_plate/.test(read(compressor, 'Items') ?? '') && steam(compressor) > 0, { itens: read(compressor, 'Items'), vapor: steam(compressor) });
  command('gamemode creative');
  command(`tp @s ${x + 0.5} ${y + 1} ${z + 3.4} 180 30`);
  wait(20);
  picture('machines');
}, { draws: true });
