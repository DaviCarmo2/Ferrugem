// Monta a forja de lupas, joga minerio e carvao pela chamine, acende, espera e tira as lupas, no
// jogo de verdade, e grava imagens.
// Uso: node tools/ingame/bloomery.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { play } from './harness.mjs';

const GATE = 'frg:bloomery';
const DOUBLE_PLATE = 'frg:bismuth_bronze_double_plate';
const HEMATITE = 'frg:small_hematite';
const LIMONITE = 'frg:small_limonite';
const MAGNETITE = 'frg:small_magnetite';
const CHARCOAL = 'minecraft:charcoal';
const FLINT = 'minecraft:flint_and_steel';
const BLOOM = 'frg:raw_iron_bloom';
const PICKAXE = 'frg:bismuth_bronze_pickaxe';
const WALL = 'minecraft:stone_bricks';
// Fim da queima, em src/sim/bloomery.rs.
const BURN = 15_000;

await play('bloomery', (game, gate) => {
  const { call, check, command, wait, count } = game;
  const [x, y, z] = gate;
  // O jogador olha para o leste; o miolo fica atras do portao.
  const core = [x + 1, y, z];
  const [cx, , cz] = core;
  const at = ([bx, by, bz], block) => command(`setblock ${bx} ${by} ${bz} ${block}`);
  const set = (pos, block) => { at(pos, block); wait(3); };
  const property = (pos, name) => new RegExp(`${name}\\\\?"?\\s*[:=]\\s*\\\\?"?(\\w+)`).exec(game.block(pos))?.[1];
  const is = (pos, block) => game.block(pos).includes(block);
  const picture = (what) => call(['screenshot', join(game.home, `bloomery-${what}-${game.stamp}.png`)]);
  const ring = (level) => [[cx + 1, y + level, z], [cx - 1, y + level, z], [cx, y + level, z + 1], [cx, y + level, z - 1]];
  const base = [[cx + 1, y, z], [cx, y, z + 1], [cx, y, z - 1], [x, y, z + 1], [x, y, z - 1]];
  // Pelo servidor: ele recusa o salto do cliente que atravessa paredes.
  const go = (...to) => { command(`tp @s ${to.join(' ')}`); wait(10); };
  const front = () => go(x - 1.5, y, z + 0.5);
  /** Texto do que o bloco guarda. */
  const data = (pos) => {
    command(`data get block ${pos.join(' ')}`);
    wait(2);
    return game.message(/has the following block data: (.*)/)?.[1] ?? '';
  };
  /** Itens na carga, somados. */
  const load = () => [...(/Load: \[(.*?)\](?=[,}])/.exec(data(gate))?.[1] ?? '').matchAll(/Count: (\d+)/g)]
    .reduce((sum, [, amount]) => sum + Number(amount), 0);
  /** Sobe na borda da chamine de `levels` andares e larga os itens la dentro, como quem joga. */
  const toss = (levels, ...items) => {
    go(cx + 0.5, y + levels + 1, cz + 1.05);
    for (const item of items) {
      call(['look-at', cx + 0.5, y + levels, cz + 0.4]);
      call(['select', item]);
      call(['drop', 'all']);
      wait(3);
    }
    wait(40);
    front();
  };
  const now = () => { command('time query gametime'); wait(2); return Number(game.message(/time is (\d+)/i)?.[1]); };
  /** Clica no portao de mao vazia e devolve o que ele conta. */
  const ask = () => {
    call(['select', game.emptySlot()]);
    call(['interact', ...gate, 'west']);
    wait(5);
    return call(['messages', 1]).chat[0];
  };
  const strike = () => { call(['select', FLINT]); call(['interact', ...gate, 'west']); wait(5); };
  const health = () => { command('data get entity @s Health'); wait(2); return Number(game.message(/entity data: ([\d.]+)f/)?.[1]); };

  // Oito chapas duplas de bronze.
  set(gate, 'minecraft:crafting_table');
  game.give([DOUBLE_PLATE, 8]);
  command('gamemode survival');
  game.click(gate);
  wait(5);
  game.fill(DOUBLE_PLATE, [0, 1, 2, 3, 5, 6, 7, 8]);
  picture('craft');
  game.craft();
  check('oito chapas duplas fazem o portao', count(GATE) === 1 && count(DOUBLE_PLATE) === 0, { portao: count(GATE), chapas: count(DOUBLE_PLATE) });
  set(gate, 'minecraft:air');

  const put = () => { front(); call(['look', -90, 30]); call(['place', ...gate, '--item', GATE], { allowError: true, timeout: 10 }); wait(5); };
  put();
  check('sem paredes o portao nao fica', is(gate, 'minecraft:air') && count(GATE) === 1, game.block(gate).slice(0, 90));
  for (const pos of [...base, ...ring(1)]) at(pos, WALL);
  wait(5);
  put();
  check('entre paredes ele fica, de frente para o jogador', is(gate, GATE) && property(gate, 'facing') === 'west' && count(GATE) === 0,
    { frente: property(gate, 'facing') });

  // O clique abre, fecha e conta o que ha.
  const line = ask();
  check('o clique abre o portao e conta a carga', property(gate, 'open') === 'true' && /0 of 16 items/.test(line), line);
  ask();
  check('outro clique fecha', property(gate, 'open') === 'false');
  set([cx, y + 1, z + 1], 'minecraft:oak_planks');
  const wooden = ask();
  check('madeira nao serve de parede', /missing a wall/.test(wooden), wooden);
  set([cx, y + 1, z + 1], WALL);
  ask();

  // So comeca quando ve minerio e carvao.
  game.give([HEMATITE, 9], [CHARCOAL, 1], [FLINT, 1], [PICKAXE, 1]);
  toss(1, HEMATITE);
  check('so com minerio nada entra', load() === 0 && is(core, 'minecraft:air'), { carga: load(), miolo: game.block(core).slice(0, 60) });
  toss(1, CHARCOAL);
  const ready = ask();
  check('com carvao junto, a carga entra', load() === 10 && /10 of 16 items, 144 mB of iron and 1 charcoal. Blooms: 1/.test(ready), ready);
  check('a coluna mostra a carga', is(core, 'frg:molten') && property(core, 'layers') === '2' && property(core, 'lit') === 'false', game.block(core).slice(0, 120));
  picture('open');
  ask();
  game.give([LIMONITE, 9]);
  toss(1, LIMONITE);
  const loose = call(['entities', 12, 'item']).entities.filter((entity) => entity.item?.item === LIMONITE).reduce((sum, entity) => sum + entity.item.count, 0);
  check('cheia, o que sobra fica na chamine', load() === 16 && loose === 3, { carga: load(), soltos: loose });

  // Uma parede a menos na chamine: a carga cai no portao.
  strike();
  check('o isqueiro acende e fecha o portao', property(gate, 'lit') === 'true' && property(gate, 'open') === 'false' && property(core, 'lit') === 'true');
  set([cx + 1, y + 1, z], 'minecraft:air');
  wait(25);
  check('quebrar a chamine apaga e solta a carga', load() === 0 && property(gate, 'lit') === 'false' && is(core, 'minecraft:air') && is(gate, GATE),
    { carga: load(), acesa: property(gate, 'lit') });
  set([cx + 1, y + 1, z], WALL);
  command('kill @e[type=item]');
  command(`clear @s ${HEMATITE}`);
  command(`clear @s ${LIMONITE}`);
  command(`clear @s ${CHARCOAL}`);

  // Tres andares, com os tres minerios.
  for (const pos of [...ring(2), ...ring(3)]) at(pos, WALL);
  game.give([MAGNETITE, 12], [HEMATITE, 12], [LIMONITE, 12], [CHARCOAL, 4]);
  toss(3, MAGNETITE, CHARCOAL, HEMATITE, LIMONITE);
  const full = ask();
  ask();
  check('tres andares levam 40 itens e rendem quatro lupas', /40 of 48 items, 576 mB of iron and 4 charcoal. Blooms: 4/.test(full), full);
  const column = [0, 1, 2].map((up) => property([cx, y + up, z], 'layers'));
  check('a coluna tem dois blocos e meio', column.join() === '4,4,2', column);
  strike();
  const lit = call(['messages', 1]).chat[0];
  check('acesa, ela conta o tempo', /Blooms: 4. Time left: 12:30/.test(lit), lit);
  // F1 esconde o texto que cobriria os blocos.
  go(x - 2.5, y, z + 2.5);
  call(['look-at', cx + 0.5, y + 1, cz + 0.5]);
  call(['key', 'f1', 'tap']);
  wait(10);
  picture('lit');
  call(['key', 'f1', 'tap']);

  // Dentro da chamine, em cima da coluna acesa.
  const before = health();
  go(cx + 0.5, y + 4, cz + 1.05);
  call(['look', 180, 75]);
  call(['key', 'f1', 'tap']);
  wait(10);
  picture('column');
  call(['key', 'f1', 'tap']);
  go(cx + 0.5, y + 2.5, cz + 0.5);
  wait(20);
  const after = health();
  front();
  check('a coluna acesa fere quem pisa nela', before === 20 && after < before && after > 0, { antes: before, depois: after });

  // Fecha e abre o mundo com a forja acesa.
  game.reopen();
  check('a queima continua depois de reabrir o mundo', property(gate, 'lit') === 'true' && load() === 40, { carga: load() });
  game.sprint(BURN);
  game.until(() => is(core, 'frg:bloom'), 60);
  check('no fim ha quatro lupas no miolo e a forja apaga', is(core, 'frg:bloom') && property(core, 'layers') === '4' && property(gate, 'lit') === 'false' && load() === 0,
    { miolo: game.block(core).slice(0, 110) });
  check('a coluna some', is([cx, y + 1, z], 'minecraft:air') && is([cx, y + 2, z], 'minecraft:air'));

  // Com lupas dentro, a carga nova espera.
  game.give([HEMATITE, 9], [CHARCOAL, 1]);
  toss(3, HEMATITE, CHARCOAL);
  check('com lupas dentro nada entra', load() === 0 && is(core, 'frg:bloom') && property(core, 'layers') === '4', { carga: load() });

  const told = ask();
  check('o clique conta as lupas', property(gate, 'open') === 'true' && /Blooms ready: 4/.test(told), told);
  command('time set noon');
  call(['look', -90, 25]);
  call(['key', 'f1', 'tap']);
  wait(10);
  picture('bloom');
  call(['key', 'f1', 'tap']);
  const uses = () => { const held = game.slots().find((slot) => slot.item === PICKAXE); return held.durability_left ?? 975; };
  const fresh = uses();
  const pull = () => {
    front();
    call(['select', PICKAXE]);
    call(['break', ...core]);
    // Encosta no portao, onde a lupa cai, sem alcancar o que esta na chamine.
    go(x - 0.4, y, z + 0.5);
  };
  pull();
  check('cada quebra tira uma lupa', game.owned(BLOOM) === 1 && property(core, 'layers') === '3' && uses() === fresh - 1,
    { lupas: game.owned(BLOOM), camadas: property(core, 'layers'), usos: uses() });
  const hot = game.slots().find((slot) => slot.item === BLOOM)?.components ?? '';
  const degrees = Number(/Temperature["\s:=]*(\d+)/.exec(hot)?.[1]) / 1e6;
  check('a lupa nasce a 1534 graus', degrees === 1534, degrees);
  for (let i = 0; i < 3; i += 1) pull();
  check('as quatro saem, e o miolo fica vazio', game.owned(BLOOM) === 4 && !is(core, 'frg:bloom') && uses() === fresh - 4,
    { lupas: game.owned(BLOOM), usos: uses(), miolo: game.block(core).slice(0, 60) });
  // O minerio que esperava na chamine cai no miolo e entra.
  game.until(() => load() === 10, 80);
  check('com o miolo livre, a carga que esperava entra', load() === 10, load());

  // Quebrar o portao aceso devolve tudo.
  strike();
  check('acende de novo', property(gate, 'lit') === 'true');
  // Como se a regiao tivesse ficado longe: recua a hora em que acendeu.
  command(`data merge block ${gate.join(' ')} {LitAt:${now() - BURN - 400}L}`);
  game.until(() => is(core, 'frg:bloom'), 60);
  check('uma queima vencida ha muito termina na proxima conferida', property(core, 'layers') === '1' && property(gate, 'lit') === 'false');
  const cooled = data(core);
  const late = now() - Number(/MeasuredAt: (\d+)L/.exec(cooled)?.[1]);
  check('a lupa esfria desde a hora certa', late >= 400 && late < 600, { ticks_desde_o_fim: late });
  ask();
  pull();
  command(`clear @s ${HEMATITE}`);
  command(`clear @s ${CHARCOAL}`);
  game.give([HEMATITE, 9], [CHARCOAL, 1]);
  toss(3, HEMATITE, CHARCOAL);
  strike();
  call(['select', PICKAXE]);
  call(['break', ...gate]);
  wait(10);
  // O item pode cair dentro da forja, aonde o jogador nao chega andando.
  command('tp @e[type=item,distance=..8] @s');
  wait(5);
  const back = [HEMATITE, CHARCOAL, GATE].map((item) => game.owned(item));
  check('quebrar o portao aceso devolve a carga e o portao', back.join() === '9,1,1' && is(core, 'minecraft:air'), { volta: back, miolo: game.block(core).slice(0, 60) });

  // Sem uma parede do lado, o portao cai sozinho.
  put();
  check('o portao volta ao lugar', is(gate, GATE));
  set([x, y, z + 1], 'minecraft:air');
  wait(10);
  check('sem a parede do lado, o portao cai', !is(gate, GATE) && game.owned(GATE) === 1, game.block(gate).slice(0, 60));
}, { draws: true });
