// A mesa de artesao, no jogo de verdade: a grade que se abre com os materiais e as ferramentas, o
// desenho que fica no bloco, a placa impressa, os dois moldes e a mesa quebrada. Grava imagens.
// Uso: node tools/ingame/artisan-table.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { CRAFTS, CUTTER, DRIVER, HAMMER, MALLET, carve, cellAt, full, takeAt } from './bench.mjs';
import { play } from './harness.mjs';

const TABLE = 'frg:artisan_table';
const [BOARD, WIRE, PRINTED, EMPTY] = ['resin_circuit_board', 'copper_wire', 'resin_printed_circuit_board', 'empty_mold'].map(full);
const STICK = 'minecraft:stick';
/** Dois materiais e duas ferramentas. */
const [LEFT, RIGHT, FIRST, SECOND] = [300, 301, 302, 303];

await play('artisan-table', (game, pos) => {
  const { call, check, command, count, wait } = game;
  const [x, y, z] = pos;
  const picture = (what) => call(['screenshot', join(game.home, `artisan-table-${what}-${game.stamp}.png`)]);
  const read = (path = '') => (command(`data get block ${pos.join(' ')} ${path}`).chat ?? []).join(' ').match(/block data: (.*)/)?.[1];
  /** Quantas celulas ainda estao na grade. `undefined` com ela fechada. */
  const cells = () => {
    const bits = /^-?\d+/.exec(read('Pattern') ?? '')?.[0];
    return bits && BigInt(bits).toString(2).replaceAll('0', '').length;
  };
  const open = () => { call(['select', STICK]); call(['interact', ...pos, 'up']); wait(5); };
  const close = () => { call(['close']); wait(5); };
  const slot = (number) => (call(['screen']).slots ?? []).find((seen) => seen.slot === number);
  const stackOf = (item) => game.slots().find((seen) => seen.item === item);
  /** Leva a pilha para o espaco. O que nao coube volta para a mochila. */
  const put = (item, to) => {
    call(['click-slot', stackOf(item).slot]);
    call(['click-slot', to]);
    if (call(['menu']).carried?.item) call(['click-slot', game.slots().find((seen) => !seen.item).slot]);
    wait(3);
  };
  const take = (from) => { call(['click-slot', from, 'shift']); wait(3); };
  const uses = (item) => Number(/damage\D*(\d+)/.exec(stackOf(item)?.components ?? '')?.[1] ?? 0);

  command('gamemode survival');
  game.give([TABLE, 1], [STICK, 1], [full(DRIVER), 1], [full(CUTTER), 1], [BOARD, 3], [WIRE, 7]);
  command(`tp @s ${x + 0.5} ${y} ${z + 2.6} 180 35`);
  wait(5);
  call(['select', TABLE]);
  call(['place', ...pos]);
  wait(5);
  check('a mesa vai ao chao com a mao', game.block(pos).includes(TABLE) && count(TABLE) === 0);
  picture('block');

  // Fechada: cada espaco so aceita o que serve nele.
  open();
  put(STICK, LEFT);
  put(full(DRIVER), RIGHT);
  put(BOARD, FIRST);
  const refused = [LEFT, RIGHT, FIRST].map((at) => slot(at)?.item).filter(Boolean);
  check('graveto, ferramenta no lugar do material e material no da ferramenta nao entram', refused.length === 0, refused);
  put(WIRE, LEFT);
  put(BOARD, RIGHT);
  put(full(CUTTER), FIRST);
  put(full(DRIVER), SECOND);
  picture('closed');
  check('com sete fios a grade nao abre', cells() === undefined, cells());
  close();
  game.give([WIRE, 17]);
  open();
  put(WIRE, LEFT);
  check('com oito fios ela abre cheia, em qualquer ordem dos espacos', cells() === 36, { celulas: cells(), fios: slot(LEFT)?.count });

  // Aberta: nada entra, e o desenho fica no bloco.
  const board = CRAFTS.resin_printed_circuit_board;
  const holes = board.rows.flatMap((row, at) => [...row].flatMap((cell, column) => (cell === ' ' ? [[column, at]] : [])));
  close();
  game.give([BOARD, 1]);
  open();
  call(['click-slot', stackOf(BOARD).slot, 'shift']);
  wait(3);
  check('com a grade aberta nenhum material entra', slot(RIGHT)?.count === 3 && count(BOARD) === 1, slot(RIGHT));
  for (const cell of holes.slice(0, 5)) cellAt(game, cell);
  cellAt(game, holes[0]);
  check('cada clique tira uma celula, e a que saiu nao volta', cells() === 31, cells());
  picture('half');
  close();
  game.reopen();
  open();
  check('o desenho continua no bloco depois de fechar a tela e o mundo', cells() === 31, cells());
  takeAt(game);
  check('sem o desenho completo nao ha o que pegar', count(PRINTED) === 0 && slot(RIGHT)?.count === 3);
  for (const cell of holes.slice(5)) cellAt(game, cell);
  picture('done');
  takeAt(game);
  const left = { placas: slot(RIGHT)?.count, fios: slot(LEFT)?.count, impressas: count(PRINTED), celulas: cells() };
  check('a placa impressa gasta uma placa e oito fios, e a grade recomeca cheia', left.impressas === 1 && left.placas === 2 && left.fios === 16 && left.celulas === 36, left);

  // Espelhado, o desenho vale igual.
  carve(game, 'resin_printed_circuit_board', { mirror: true });
  check('o desenho espelhado da a mesma placa', count(PRINTED) === 2 && slot(RIGHT)?.count === 1, count(PRINTED));

  // Tirar uma ferramenta apaga o desenho.
  cellAt(game, [0, 0]);
  take(FIRST);
  const cleared = cells();
  put(full(CUTTER), FIRST);
  check('tirar o alicate apaga o desenho, e devolve-lo abre uma grade nova', cleared === undefined && cells() === 36, { sem: cleared, com: cells() });
  carve(game, 'resin_printed_circuit_board');
  const empty = [LEFT, RIGHT].map((at) => slot(at)?.item).filter(Boolean);
  check('sem material a grade fecha', count(PRINTED) === 3 && empty.length === 0 && cells() === undefined, { impressas: count(PRINTED), sobrou: empty });
  for (const at of [FIRST, SECOND]) take(at);
  close();
  const worn = [uses(full(DRIVER)), uses(full(CUTTER))];
  check('cada peca gasta um uso de cada ferramenta', worn.join() === '3,3', worn);

  // Os dois moldes, com martelo e maco.
  game.give([EMPTY, 2], [full(HAMMER), 1], [full(MALLET), 1]);
  open();
  put(full(MALLET), FIRST);
  put(full(HAMMER), SECOND);
  put(EMPTY, RIGHT);
  carve(game, 'plate_mold', { keep: true });
  picture('mold');
  takeAt(game);
  carve(game, 'ball_mold');
  check('o molde vazio vira o de chapa e o de bola', count('frg:plate_mold') === 1 && count('frg:ball_mold') === 1 && count(EMPTY) === 0);

  // Quebrada com um desenho pronto, ela devolve o que se pos, e nao a peca.
  for (const at of [FIRST, SECOND]) take(at);
  close();
  command('clear @s');
  game.give([STICK, 1], [EMPTY, 1], [full(HAMMER), 1], [full(MALLET), 1]);
  open();
  put(EMPTY, LEFT);
  put(full(HAMMER), FIRST);
  put(full(MALLET), SECOND);
  carve(game, 'plate_mold', { keep: true });
  close();
  call(['break', ...pos]);
  wait(20);
  const back = Object.fromEntries([TABLE, EMPTY, full(HAMMER), full(MALLET), 'frg:plate_mold'].map((item) => [item, game.owned(item)]));
  check('quebrada, a mesa devolve o que estava nela e nada do desenho', Object.values(back).join() === '1,1,1,1,0', back);
}, { draws: true });
