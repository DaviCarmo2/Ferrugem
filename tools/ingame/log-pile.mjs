// Empilha toras, cobre, acende e recolhe o carvao, no jogo de verdade, sem janela.
// Uso: node tools/ingame/log-pile.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { play } from './harness.mjs';

const FLINT = 'minecraft:flint_and_steel';
const LOG = 'minecraft:oak_log';
const BIRCH = 'minecraft:birch_log';
const PILE = 'frg:log_pile';
// Fim da queima, em src/sim/log_pile.rs.
const BURN = 18_000;

await play('log-pile', (game, pos) => {
  const { call, check, command, sprint, count } = game;
  const [x, y, z] = pos;
  const floor = [x, y - 1, z];
  const top = [x, y + 1, z];
  const lid = [x, y + 2, z];
  const set = (at, block) => { command(`setblock ${at.join(' ')} ${block}`); game.wait(3); };
  const property = (at, name) => new RegExp(`${name}\\\\?"?\\s*[:=]\\s*\\\\?"?(\\w+)`).exec(game.block(at))?.[1];
  const stage = (at = pos) => (game.block(at).includes(PILE) ? property(at, 'stage') : undefined);
  const layers = (at) => (game.block(at).includes('frg:charcoal_pile') ? Number(property(at, 'layers')) : 0);
  /** Toras salvas na pilha. */
  const logs = (at = pos) => {
    command(`data get block ${at.join(' ')}`);
    game.wait(2);
    const text = game.message(/has the following block data: (.*)/)?.[1] ?? '';
    return (text.match(/minecraft:\w+_log/g) ?? []).length;
  };
  const clear = (at) => set(at, 'minecraft:air');

  game.give([LOG, 40], [BIRCH, 1], [FLINT, 1]);
  command('gamemode survival');
  game.wait(5);

  game.click(floor, LOG);
  game.wait(3);
  check('sem agachar, a tora vira bloco', game.block(pos).includes(LOG) && count(LOG) === 39);
  clear(pos);
  game.sneak(floor, LOG);
  check('agachado, a tora comeca uma pilha', stage() === 'stacked' && logs() === 1 && count(LOG) === 38, { toras: logs(), na_mao: count(LOG) });
  game.click(pos, BIRCH);
  game.wait(3);
  check('o clique comum poe uma tora de cada vez', logs() === 2 && count(BIRCH) === 0 && !!game.message(/2 of 16/), logs());
  call(['select', game.emptySlot()]);
  call(['interact', ...pos, 'up']);
  game.wait(3);
  check('a mao vazia tira a ultima', logs() === 1 && count(BIRCH) === 1, { toras: logs(), betula: count(BIRCH) });
  game.sneak(pos, LOG);
  check('agachado, entra tudo o que couber', logs() === 16 && count(LOG) === 23, { toras: logs(), na_mao: count(LOG) });
  game.click(pos, LOG);
  game.wait(3);
  check('cheia, a pilha nao aceita mais', logs() === 16 && count(LOG) === 23);
  game.sneak(pos, LOG);
  check('agachado sobre a cheia, comeca outra em cima', stage(top) === 'stacked' && logs(top) === 1 && count(LOG) === 22);
  call(['select', game.emptySlot()]);
  call(['break', ...top]);
  call(['collect', 6], { allowError: true });
  game.wait(5);
  check('quebrar devolve as toras', count(LOG) === 23 && !game.block(top).includes(PILE), count(LOG));
  call(['tp', x + 0.5, y + 1, z + 0.5]);
  game.wait(10);
  game.sneak(pos, LOG);
  check('a pilha nao nasce em cima do jogador', !game.block(top).includes(PILE) && count(LOG) === 23, count(LOG));
  call(['tp', x - 1.5, y, z + 0.5]);
  game.wait(5);
  game.sneak(pos, LOG);
  game.sneak(top, LOG, { face: 'west' });
  check('a segunda pilha tambem enche', logs(top) === 16 && count(LOG) === 7, { toras: logs(top), na_mao: count(LOG) });

  // Pilha longe da primeira, cercada de tabuas: o fogo passa por elas.
  const bad = [x - 2, y, z + 4];
  const around = ([a, b, c]) => [[a + 1, b, c], [a - 1, b, c], [a, b, c + 1], [a, b, c - 1]];
  game.sneak([bad[0], bad[1] - 1, bad[2]], LOG);
  game.sneak(bad, LOG);
  // Cobre a coluna, menos o lado do jogador, a oeste.
  const [east, open, ...ends] = around(pos);
  const [farEast, window, ...farEnds] = around(top);
  for (const wall of [east, ...ends, farEast, ...farEnds, lid]) set(wall, 'minecraft:dirt');
  call(['select', FLINT]);
  call(['interact', ...pos, 'west']);
  game.wait(3);
  check('o isqueiro acende a pilha e o fogo sai pelo lado aberto', stage() === 'lit' && game.block(open).includes('minecraft:fire'),
    { pilha: stage(), lado: game.block(open).match(/minecraft:\w+/)?.[0] });
  for (const wall of [open, window]) set(wall, 'minecraft:dirt');
  game.wait(35);
  check('a pilha vizinha pega fogo 30 ticks depois', stage(top) === 'lit', stage(top));
  // Fogo encostado tambem acende.
  set([bad[0] + 1, bad[1], bad[2]], 'minecraft:fire');
  game.wait(5);
  // Acesa com um lado descoberto, ela tem uma chance em sete de se perder na hora, e o fogo
  // encostado conta como descoberto. So a pilha acesa vira fogo no proprio lugar.
  const caught = game.block(bad);
  check('fogo encostado acende a pilha', /stage=lit|minecraft:fire/.test(caught), caught.slice(0, 160));
  for (const wall of around(bad)) set(wall, 'minecraft:oak_planks');
  set([bad[0], bad[1] + 1, bad[2]], 'minecraft:stone');

  sprint(BURN / 2);
  game.reopen();
  call(['select', game.emptySlot()]);
  clear(window);
  call(['interact', ...top, 'west']);
  game.wait(3);
  const progress = Number(game.message(/burning, (\d+)%/)?.[1]);
  set(window, 'minecraft:dirt');
  check('fechar e abrir o mundo guarda o andamento', progress >= 50 && progress <= 53 && stage() === 'lit', progress);
  sprint(BURN / 2 - 1000);
  check('antes da hora ainda queima', stage() === 'lit' && stage(top) === 'lit');
  sprint(1200);
  const made = [layers(pos), layers(top)];
  check('32 toras viram de 8 a 14 carvoes, assentados de baixo para cima', made[0] === 8 && made[1] <= 6 && !stage() && !stage(top), made);
  check('cercada de madeira, a pilha se perde', !stage(bad) && layers(bad) === 0, game.block(bad).match(/minecraft:\w+/)?.[0]);

  for (const at of [bad, [bad[0], bad[1] + 1, bad[2]], ...around(bad)]) clear(at);
  game.give([LOG, 4]);
  game.sneak([bad[0], bad[1] - 1, bad[2]], LOG);
  const kept = count(LOG);
  call(['select', FLINT]);
  if (stage(bad) === 'stacked') call(['interact', ...bad, 'up']);
  game.wait(3);
  const burning = stage(bad);
  call(['select', game.emptySlot()]);
  call(['break', ...bad]);
  game.wait(5);
  check('acesa, a pilha quebrada nao devolve toras', burning === 'lit' && game.owned(LOG) === kept, { pilha: burning, toras: game.owned(LOG) });
});
