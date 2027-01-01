// Da torneira ao latex vulcanizado e ao breu, no jogo de verdade: bigorna, arvore, panela na
// fogueira e enxofre. Grava imagens.
// Uso: node tools/ingame/latex.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { ENDINGS, SCREEN, STEPS, cell, solve } from './forging.mjs';
import { play } from './harness.mjs';
import { target } from './targets.mjs';

const TAP = 'frg:tree_tap';
const POT = 'frg:ceramic_pot';
const BARREL = 'frg:barrel';
const INGOT = 'minecraft:copper_ingot';
const HAMMER = 'frg:stone_hammer';
const LOG = 'minecraft:oak_log';
const FLINT = 'minecraft:flint_and_steel';
const STICK = 'minecraft:stick';
const BUCKET = 'minecraft:bucket';
const [SULFUR, CHARCOAL, ROSIN, ASH, STICKY] = ['sulfur_powder', 'charcoal_powder', 'conifer_rosin', 'wood_ash', 'sticky_resin'].map((item) => `frg:${item}`);
const [LATEX, VULCANIZED, PITCH] = ['frg:latex', 'frg:vulcanized_latex', 'frg:conifer_pitch'];
/** O primeiro espaco de um menu, e o do martelo na bigorna. */
const [FIRST, HAMMER_SLOT] = [300, 302];

await play('latex', (game, pos) => {
  const { call, check, command, count, wait } = game;
  const [x, y, z] = pos;
  const set = (at, block) => { command(`setblock ${at.join(' ')} ${block}`); wait(3); };
  const picture = (what) => call(['screenshot', join(game.home, `latex-${what}-${game.stamp}.png`)]);
  const slot = (number) => (call(['screen']).slots ?? []).find((seen) => seen.slot === number);
  const close = () => { call(['close']); wait(5); };
  const stackOf = (item) => game.slots().find((seen) => seen.item === item);
  const put = (item, to) => {
    call(['click-slot', stackOf(item).slot]);
    call(['click-slot', to, 'right']);
    if (call(['menu']).carried?.item) call(['click-slot', stackOf(item)?.slot ?? game.slots().find((seen) => !seen.item).slot]);
    wait(4);
  };
  const read = (at, path) => (command(`data get block ${at.join(' ')} ${path}`).chat ?? []).join(' ').match(/block data: (.*)/)?.[1];
  const tank = (at) => { const said = read(at, 'fluids[0]') ?? ''; return [said.match(/Fluid: ?"([^"]*)"/)?.[1], Number(said.match(/Amount: ?(\d+)/)?.[1] ?? 0)]; };
  const number = (at, path) => Number(read(at, path) ?? NaN);
  const now = () => { command('time query gametime'); wait(2); return Number(game.message(/time is (\d+)/i)?.[1]); };
  const stand = (to) => { command(`tp @s ${to.join(' ')}`); wait(5); };
  /** Clica na face `face` de `at`. */
  const poke = (at, face, item) => { call(['select', item ?? game.emptySlot()]); call(['interact', ...at, face]); wait(5); };
  /** A altura do tronco plantado em `at`, contada de baixo. */
  const trunk = ([tx, ty, tz], log) => { let height = 0; while (game.block([tx, ty + height, tz]).includes(log)) height += 1; return height; };
  const plant = (feature, at) => {
    const [tx, ty, tz] = at;
    command(`fill ${tx - 1} ${ty - 1} ${tz - 1} ${tx + 1} ${ty - 1} ${tz + 1} minecraft:dirt`);
    command(`place feature minecraft:${feature} ${tx} ${ty} ${tz}`);
    // A altura e sorteada: na mais baixa, as folhas ficam entre o jogador e a fogueira.
    command(`fill ${tx - 3} ${ty} ${tz - 3} ${tx + 3} ${ty + 2} ${tz + 3} minecraft:air replace #minecraft:leaves`);
    wait(10);
  };
  /** Quanto pinga em `at` em pelo menos `ticks`, e quantos passaram: ler o tanque tambem leva alguns. */
  const gather = (at, ticks) => {
    const [before, from] = [tank(at)[1], now()];
    game.sprint(ticks);
    return { mb: tank(at)[1] - before, ticks: now() - from };
  };
  /** Se caem 4 mB a cada `every` ticks, com folga de uma gota no comeco e outra no fim. */
  const drips = ({ mb, ticks }, every) => mb > 0 && Math.abs(mb - (4 * ticks) / every) <= 8;

  // A torneira sai da bigorna de cobre, e a escolha dela fica fora da grade dos golpes.
  set(pos, 'frg:copper_anvil');
  game.give([HAMMER, 1], [STICK, 2], [LOG, 12], [FLINT, 1], [BUCKET, 4]);
  command(`give @s ${INGOT}[frg:heat={Temperature:1000000000L,MeasuredAt:${now()}L}]`);
  command('gamemode survival');
  wait(5);
  poke(pos, 'up', STICK);
  put(HAMMER, HAMMER_SLOT);
  put(INGOT, FIRST);
  picture('choices');
  game.press(SCREEN, cell(8));
  wait(4);
  command('tick freeze');
  for (const name of solve(target(7, 'afc:anvil/tree_tap'), ENDINGS.tap)) { game.press(SCREEN, cell(STEPS[name][1])); wait(4); }
  const made = slot(FIRST);
  command('tick unfreeze');
  check('um lingote de cobre vira a torneira, pela nona escolha da bigorna', made?.item === TAP, made?.item);
  for (const from of [FIRST, HAMMER_SLOT]) { call(['click-slot', from, 'shift']); wait(4); }
  close();
  command(`clear @s ${TAP}`);
  game.give([TAP, 4], [POT, 1], [SULFUR, 2], [CHARCOAL, 1]);

  // Uma arvore da selva, com a torneira na segunda tora e a panela debaixo dela.
  set(pos, 'minecraft:air');
  const tree = [x + 3, y, z];
  plant('jungle_tree_no_vine', tree);
  const height = trunk(tree, 'jungle_log');
  const log = [tree[0], y + 1, z];
  const [tap, pot] = [[tree[0] - 1, y + 1, z], [tree[0] - 1, y, z]];
  set(pot, 'frg:fire_pit');
  stand([x + 0.2, y, z + 0.5]);
  for (let i = 0; i < 3; i += 1) poke(pot, 'up', LOG);
  poke(pot, 'up', FLINT);
  wait(40);
  const pit = { graus: number(pot, 'Temperature') / 1000, toras: (read(pot, 'Fuel') ?? '').split(',').length };
  poke(pot, 'up', POT);
  const loose = call(['entities', 12, 'item']).entities.length;
  check('a panela vai sobre a fogueira acesa sem perder calor nem toras', game.block(pot).includes('frg:pot') && game.isLit(pot) && count(POT) === 0
    && number(pot, 'Temperature') / 1000 >= pit.graus && (read(pot, 'Fuel') ?? '').split(',').length === pit.toras && loose === 0, { antes: pit, depois: number(pot, 'Temperature') / 1000, soltos: loose });
  poke(log, 'west', TAP);
  check('a torneira se prende ao tronco da arvore', height >= 4 && /tree_tap/.test(game.block(tap)) && /facing[^a-z]*west/.test(game.block(tap)), { toras: height, bloco: game.block(tap).slice(0, 200) });
  stand([x + 0.6, y, z - 1.6]);
  call(['look-at', tap[0] + 0.5, y - 0.6, z + 0.5]);
  wait(5);
  picture('tree');
  stand([x + 0.2, y, z + 0.5]);
  const alone = gather(pot, 400);
  check('sozinha, pinga 4 mB de latex por segundo', tank(pot)[0] === LATEX && drips(alone, 20), { liquido: tank(pot), pingou: alone });
  // Duas na mesma tora dividem a seiva, e a segunda enche um barril.
  const [other, barrel] = [[tree[0], y + 1, z + 1], [tree[0], y, z + 1]];
  set(barrel, BARREL);
  stand([x + 1.5, y, z + 2.5]);
  poke(log, 'south', TAP);
  const shared = gather(pot, 400);
  const second = tank(barrel);
  check('duas torneiras na mesma tora dividem a seiva', drips(shared, 40) && second[0] === LATEX && Math.abs(second[1] - shared.mb) <= 8, { panela: shared, barril: second });
  set(barrel, `${BARREL}[sealed=true]{Sealed:1}`);
  check('em barril fechado nao pinga nada', gather(barrel, 200).mb === 0, tank(barrel));

  // So arvore em pe da seiva: uma coluna de toras posta a mao, nao.
  const post = [x - 3, y, z];
  for (let up = 0; up < 5; up += 1) set([post[0], y + up, z], 'minecraft:jungle_log');
  stand([post[0] + 2.5, y, z + 0.5]);
  poke([post[0], y + 1, z], 'east', TAP);
  set([post[0] + 1, y, z], BARREL);
  check('toras empilhadas a mao nao dao latex', /tree_tap/.test(game.block([post[0] + 1, y + 1, z])) && gather([post[0] + 1, y, z], 200).mb === 0, tank([post[0] + 1, y, z]));
  const taps = game.owned(TAP);
  command(`setblock ${[post[0], y + 1, z].join(' ')} minecraft:air`);
  game.until(() => !/tree_tap/.test(game.block([post[0] + 1, y + 1, z])));
  check('sem a tora, a torneira cai', !!game.until(() => game.owned(TAP) === taps + 1), { antes: taps, depois: game.owned(TAP) });
  command('kill @e[type=item]');

  // Balde de latex sai e volta; com enxofre no fogo, vulcaniza. Sem a torneira: uma gota entre um
  // comando e outro ja tira o lugar do balde cheio.
  set(tap, 'minecraft:air');
  command(`data merge block ${pot.join(' ')} {fluids:[{Fluid:"${LATEX}",Amount:1000}]}`);
  stand([x + 0.2, y, z + 0.5]);
  poke(pot, 'up', BUCKET);
  check('o balde leva o latex', count('frg:latex_bucket') === 1 && tank(pot)[1] < 10, { baldes: count('frg:latex_bucket'), panela: tank(pot) });
  command(`data merge block ${pot.join(' ')} {fluids:[{Fluid:"minecraft:empty",Amount:0}]}`);
  poke(pot, 'up', 'frg:latex_bucket');
  check('e o devolve', count('frg:latex_bucket') === 0 && tank(pot).join() === `${LATEX},1000`, tank(pot));
  for (let i = 0; i < 4; i += 1) poke(pot, 'up', LOG);
  poke(pot, 'up', FLINT);
  game.until(() => number(pot, 'Temperature') >= 300_000, 400);
  poke(pot, 'up', STICK);
  const since = now();
  put(SULFUR, FIRST);
  check('cada espaco leva um item so', slot(FIRST)?.count === 1 && count(SULFUR) === 1, slot(FIRST));
  game.until(() => number(pot, 'Boiling') > 60, 400);
  picture('boiling');
  close();
  poke(pot, 'up', BUCKET);
  check('fervendo, o balde nao tira nada', count('frg:latex_bucket') === 0 && tank(pot).join() === `${LATEX},1000`, tank(pot));
  close();
  game.sprint(1301 - 40 - (now() - since));
  const early = tank(pot)[0];
  game.until(() => tank(pot)[0] === VULCANIZED, 200);
  const took = now() - since;
  check('em 1301 ticks o latex com enxofre vira latex vulcanizado', early === LATEX && tank(pot).join() === `${VULCANIZED},1000` && took >= 1301 && took < 1340, { levou: took, panela: tank(pot) });
  game.reopen();
  check('mundo reaberto, a panela continua igual', tank(pot).join() === `${VULCANIZED},1000` && game.isLit(pot), { panela: tank(pot), acesa: game.isLit(pot) });
  poke(pot, 'up', STICK);
  picture('vulcanized');
  close();
  poke(pot, 'up', BUCKET);
  check('o balde leva o latex vulcanizado', count('frg:vulcanized_latex_bucket') === 1, count('frg:vulcanized_latex_bucket'));

  // Resina de conifera com po de carvao vira breu.
  command(`data merge block ${pot.join(' ')} {fluids:[{Fluid:"${PITCH}",Amount:1000}]}`);
  for (let i = 0; i < 2; i += 1) poke(pot, 'up', LOG);
  poke(pot, 'up', STICK);
  put(CHARCOAL, FIRST + 2);
  close();
  game.sprint(1_260);
  poke(pot, 'up', STICK);
  game.until(() => slot(FIRST)?.item === ROSIN, 200);
  check('resina de conifera e po de carvao dao um breu', slot(FIRST)?.item === ROSIN && slot(FIRST)?.count === 1 && tank(pot)[1] < 40, { espaco: slot(FIRST), panela: tank(pot) });
  call(['click-slot', FIRST, 'shift']);
  close();

  // Cinza de madeira vira resina pegajosa. A cinza que o fogo ja deixou fica embaixo da panela.
  command(`data merge block ${pot.join(' ')} {Ash:5,fluids:[{Fluid:"${PITCH}",Amount:1000}]}`);
  game.give([ASH, 1]);
  poke(pot, 'up', LOG);
  poke(pot, 'up', STICK);
  put(ASH, FIRST + 4);
  picture('ash');
  close();
  game.sprint(1_260);
  poke(pot, 'up', STICK);
  game.until(() => slot(FIRST)?.item === STICKY, 200);
  check('cinza e resina de conifera dao uma resina pegajosa', slot(FIRST)?.item === STICKY && slot(FIRST)?.count === 1 && tank(pot)[1] < 40, { espaco: slot(FIRST), panela: tank(pot) });
  picture('sticky');
  close();

  // Agachado, a panela volta para a mao e a fogueira fica. Com a barra cheia nao ha mao vazia.
  for (const item of [HAMMER, BUCKET, 'frg:vulcanized_latex_bucket']) command(`clear @s ${item}`);
  const ash = number(pot, 'Ash');
  const before = { graus: number(pot, 'Temperature') / 1000, toras: read(pot, 'Fuel'), acesa: game.isLit(pot) };
  game.sneak(pot, game.emptySlot());
  wait(5);
  check('agachado, a panela sai com o que tinha, e a fogueira fica', game.block(pot).includes('frg:fire_pit') && count(POT) === 1 && game.owned(ROSIN) === 1
    && read(pot, 'Fuel') === before.toras && game.isLit(pot) === before.acesa && Math.abs(number(pot, 'Temperature') / 1000 - before.graus) < 40, { antes: before, bloco: game.block(pot).slice(0, 80), panela: count(POT), breu: game.owned(ROSIN) });
  check('a cinza fica na fogueira, e a acesa nao a entrega', ash >= 5 && number(pot, 'Ash') === ash && count(ASH) === 0, { antes: ash, depois: number(pot, 'Ash'), mao: count(ASH) });

  // O pinheiro da resina, e a mo moi carvao vegetal.
  const spruce = [x - 2, y, z + 4];
  command(`fill ${x - 5} ${y} ${z - 5} ${x + 7} ${y + 20} ${z + 5} minecraft:air`);
  plant('spruce', spruce);
  // As folhas podem nascer baixas. Com a cabeca nelas, o jogador se deita e nao ve o tronco.
  command(`fill ${spruce[0] + 1} ${y} ${spruce[2] - 1} ${spruce[0] + 4} ${y + 2} ${spruce[2] + 1} minecraft:air`);
  stand([spruce[0] + 2.5, y, spruce[2] + 0.5]);
  const [side, below] = [[spruce[0] + 1, y + 1, spruce[2]], [spruce[0] + 1, y, spruce[2]]];
  set(side, 'minecraft:air');
  set(below, BARREL);
  if (!count(TAP)) game.give([TAP, 1]);
  poke([spruce[0], y + 1, spruce[2]], 'east', TAP);
  const pitch = gather(below, 200);
  check('o pinheiro da resina de conifera', tank(below)[0] === PITCH && drips(pitch, 20), { pingou: pitch, toras: trunk(spruce, 'spruce_log'), torneira: game.block(side).slice(0, 80), barril: tank(below) });
  picture('spruce');
  const crystal = [x, y, z + 1];
  set(crystal, 'frg:sulfur');
  stand([x + 0.5, y, z - 0.5]);
  call(['look-at', x + 0.5, y - 0.9, z + 1.5]);
  wait(5);
  picture('sulfur');
  command('kill @e[type=item]');
  command(`setblock ${crystal.join(' ')} minecraft:air destroy`);
  check('o cristal de enxofre solta um po', !!game.until(() => game.owned(SULFUR) === 2), game.owned(SULFUR));
  const quern = [x + 2, y, z - 2];
  set(quern, 'frg:quern[handstone=true]{Turning:3,Items:[{Slot:0b,id:"frg:handstone",count:1},{Slot:1b,id:"minecraft:charcoal",count:1}]}');
  check('a mo tira quatro pos de um carvao vegetal', !!game.until(() => /charcoal_powder/.test(read(quern, 'Items') ?? '') && /count: 4/.test(read(quern, 'Items') ?? '')), read(quern, 'Items'));
}, { draws: true });
