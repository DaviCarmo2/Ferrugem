// Do fundente e da alga a vidraca, no jogo de verdade: cal e barrilha no cadinho, a mistura na
// bancada, o molde de bloco na mesa de artesao, o vidro na fornalha de ligas e a serra que o corta.
// Confere tambem que a vidraca e o papel do jogo base nao saem mais de graca. Grava imagens.
// Uso: node tools/ingame/glass.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { HAMMER, MALLET, RECIPES, SAW, carve, full } from './bench.mjs';
import { play } from './harness.mjs';

const STICK = 'minecraft:stick';
const [CRUCIBLE, FORGE, SMELTER, TABLE] = ['crucible', 'charcoal_forge', 'steam_alloy_smelter', 'artisan_table'].map(full);
const [KELP, FLUX, SODA, LIME, BATCH, EMPTY, MOLD] = ['minecraft:kelp', 'flux', 'soda_ash', 'lime', 'silica_glass_batch', 'empty_mold', 'block_mold'].map(full);
const [SAND, GLASS, PANE, PAPER, CANE] = ['sand', 'glass', 'glass_pane', 'paper', 'sugar_cane'].map((name) => `minecraft:${name}`);
const [FIRST, SECOND, OUTPUT] = [300, 301, 302];

await play('glass', (game, pos) => {
  const { call, check, command, count, wait } = game;
  const [x, y, z] = pos;
  const set = (at, block) => { command(`setblock ${at.join(' ')} ${block}`); wait(3); };
  const picture = (what) => call(['screenshot', join(game.home, `glass-${what}-${game.stamp}.png`)]);
  const read = (at, path = '') => (command(`data get block ${at.join(' ')} ${path}`).chat ?? []).join(' ').match(/block data: (.*)/)?.[1];
  const slot = (number) => (call(['screen']).slots ?? []).find((seen) => seen.slot === number);
  const stackOf = (item) => game.slots().find((seen) => seen.item === item);
  const open = (at, face = 'up') => { call(['select', STICK]); call(['interact', ...at, face]); wait(5); };
  const close = () => { call(['close']); wait(5); };
  const put = (item, to, button) => {
    call(['click-slot', stackOf(item).slot]);
    call(['click-slot', to, ...(button ? [button] : [])]);
    if (call(['menu']).carried?.item) call(['click-slot', stackOf(item)?.slot ?? game.slots().find((seen) => !seen.item).slot]);
    wait(3);
  };
  const take = (from) => { call(['click-slot', from, 'shift']); wait(3); };

  // Duas algas e um fundente sobre a forja.
  command('gamemode survival');
  const pot = [x, y + 1, z];
  for (const wall of [[x - 1, y, z], [x + 1, y, z], [x, y, z + 1], [x, y, z - 1]]) set(wall, 'minecraft:stone');
  const coal = Array(5).fill('"minecraft:charcoal"').join(',');
  set(pos, 'minecraft:stone');
  set(pos, `${FORGE}[lit=true]{DataVersion:1,Temperature:700000,BurnTemperature:700000,BurnTicks:1800,Lit:1b,Fuel:[${coal}]}`);
  set(pot, CRUCIBLE);
  command(`tp @s ${x - 0.5} ${y + 1} ${z + 0.5}`);
  wait(5);
  game.give([STICK, 1], [KELP, 2], [FLUX, 1]);
  open(pot);
  put(KELP, FIRST, 'right');
  put(KELP, FIRST + 1, 'right');
  put(FLUX, FIRST + 2, 'right');
  game.until(() => slot(FIRST)?.item === SODA && slot(FIRST + 1)?.item === SODA, 900);
  const cooked = [0, 1, 2].map((at) => slot(FIRST + at)).map((seen) => [seen?.item, seen?.count]);
  check('a 500 graus cada alga vira tres barrilhas, e o fundente ainda nao vira cal', cooked.join() === [[SODA, 3], [SODA, 3], [FLUX, 1]].join(), { espacos: cooked, graus: Number(read(pot, 'Temperature')) / 1000 });
  picture('crucible');
  command(`data merge block ${pos.join(' ')} {Temperature:1200000,BurnTemperature:1300000,BurnTicks:1800}`);
  game.until(() => slot(FIRST + 2)?.item === LIME, 900);
  check('a 840 graus o fundente vira cal', slot(FIRST + 2)?.item === LIME && slot(FIRST + 2)?.count === 1, { espaco: slot(FIRST + 2), graus: Number(read(pot, 'Temperature')) / 1000 });
  for (const at of [0, 1, 2]) take(FIRST + at);
  close();
  check('tudo sai do cadinho para a mao', count(SODA) === 6 && count(LIME) === 1, { barrilha: count(SODA), cal: count(LIME) });

  // A mistura, na bancada.
  const bench = [x + 3, y, z];
  set(bench, 'minecraft:crafting_table');
  command(`tp @s ${x + 3.5} ${y} ${z + 2.2} 180 40`);
  wait(5);
  const lay = (grid) => { game.click(bench); wait(4); for (const [item, slots] of grid) game.fill(full(item), slots); };
  game.give([SAND, 4]);
  lay(RECIPES.silica_glass_batch[1]);
  game.craft();
  check('quatro areias, uma barrilha e uma cal dao quatro misturas', count(BATCH) === 4 && count(SODA) === 5 && count(LIME) === 0, { misturas: count(BATCH), barrilha: count(SODA) });

  // O molde vazado: a grade inteira sai.
  const table = [x + 4, y, z];
  set(table, TABLE);
  game.give([EMPTY, 1], [full(HAMMER), 1], [full(MALLET), 1]);
  open(table);
  for (const [at, item] of [EMPTY, full(HAMMER), full(MALLET)].entries()) put(item, [FIRST, FIRST + 2, FIRST + 3][at]);
  carve(game, 'block_mold', { keep: true });
  picture('mold');
  const drawn = slot(FIRST + 4)?.item;
  carve(game, 'block_mold');
  check('sem nenhuma celula, o molde vazio vira o de bloco', count(MOLD) === 1 && !slot(FIRST)?.item, { saida: drawn, moldes: count(MOLD) });
  take(FIRST + 2);
  take(FIRST + 3);
  close();

  // O vidro, a vapor.
  const smelter = [x + 5, y, z];
  set(smelter, `${SMELTER}[facing=south]{fluids:[{Fluid:"frg:steam",Amount:16000}]}`);
  open(smelter, 'south');
  put(BATCH, FIRST);
  put(MOLD, SECOND);
  game.sprint(3 * 242);
  picture('smelter');
  // Cada vidro custa 240 ticks a 32 mB: o tanque cheio paga dois.
  const paid = { vidros: slot(OUTPUT)?.count, vapor: Number(/\d+/.exec(read(smelter, 'fluids[0].Amount'))?.[0]) };
  check('um tanque cheio paga dois vidros e para no terceiro', paid.vidros === 2 && paid.vapor < 32, paid);
  command(`data merge block ${smelter.join(' ')} {fluids:[{Fluid:"frg:steam",Amount:16000}]}`);
  game.until(() => slot(OUTPUT)?.count >= 3, 400);
  check('cada mistura e o molde de bloco dao um vidro, e o molde fica', slot(OUTPUT)?.item === GLASS && slot(OUTPUT)?.count === 3 && slot(SECOND)?.item === MOLD, { saida: slot(OUTPUT), vapor: read(smelter, 'fluids[0].Amount') });
  for (const at of [OUTPUT, SECOND, FIRST]) if (slot(at)?.item) take(at);
  close();

  // A serra corta; o caminho facil do jogo base nao da nada.
  game.give([full(SAW), 1], [GLASS, 4], [CANE, 3]);
  lay(RECIPES[PANE][1]);
  game.craft();
  const cut = { vidracas: count(PANE), vidros: count(GLASS), serra: /damage/.test(stackOf(full(SAW))?.components ?? '') };
  check('a serra corta um vidro em duas vidracas, e se gasta', cut.vidracas === 2 && cut.vidros === 6 && cut.serra, cut);
  // O que ele diz ter e do cliente; quem conta de verdade e o servidor.
  const real = (item) => { command(`clear @s ${item} 0`); wait(2); return Number(game.message(/Found (\d+) matching|No items were found/)?.[1] ?? 0); };
  lay([[GLASS, [0, 1, 2, 3, 4, 5]]]);
  game.craft();
  check('seis vidros sem a serra nao dao vidraca', real(PANE) === 2, real(PANE));
  lay([[CANE, [0, 1, 2]]]);
  game.craft();
  check('a cana nao vira papel', real(PAPER) === 0, real(PAPER));
  command('clear @s');
  for (const item of [KELP, FLUX, SODA, LIME, BATCH, MOLD, GLASS, PANE]) call(['give', item, 1]);
  call(['open-inventory']);
  wait(10);
  picture('items');
  close();
}, { draws: true });
