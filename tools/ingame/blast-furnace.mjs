// Monta o alto-forno em cima de um cadinho, joga ferro, fundente e coque pela chamine, sopra o fole
// pela ventaneira e tira o ferro-gusa, no jogo de verdade, e grava imagens.
// Uso: node tools/ingame/blast-furnace.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { play } from './harness.mjs';

const FURNACE = 'frg:blast_furnace';
const CRUCIBLE = 'frg:crucible';
const DOUBLE_PLATE = 'frg:wrought_iron_double_plate';
const PLATE = 'frg:wrought_iron_plate';
const BRICKS = 'frg:fire_bricks';
const WALL = 'frg:insulated_fire_bricks';
const INSULATION = 'frg:furnace_insulation';
const FLUX = 'frg:flux';
const COKE = 'frg:coke';
const IRON = 'minecraft:iron_ingot';
const TUYERE = 'frg:copper_tuyere';
const BELLOWS = 'frg:bellows';
const FLINT = 'minecraft:flint_and_steel';
const STICK = 'minecraft:stick';
const MOLD = 'frg:ceramic_ingot_mold';
const PIG_INGOT = 'frg:pig_iron_ingot';
const PICKAXE = 'frg:wrought_iron_pickaxe';
// Os espacos dos menus: o da ventaneira, e o do molde da saida do cadinho.
const [PORT, OUTPUT] = [300, 309];

await play('blast-furnace', (game, base) => {
  const { call, check, command, wait, count } = game;
  const [x, y, z] = base;
  // O cadinho no chao, o alto-forno em cima dele e a chamine em cima do alto-forno.
  const furnace = [x, y + 1, z];
  const core = [x, y + 2, z];
  const bellows = [x, y + 1, z + 1];
  const at = ([bx, by, bz], block) => command(`setblock ${bx} ${by} ${bz} ${block}`);
  const set = (pos, block) => { at(pos, block); wait(3); };
  const is = (pos, block) => game.block(pos).includes(block);
  const property = (pos, name) => new RegExp(`${name}\\\\?"?\\s*[:=]\\s*\\\\?"?(\\w+)`).exec(game.block(pos))?.[1];
  const picture = (what) => call(['screenshot', join(game.home, `blast-furnace-${what}-${game.stamp}.png`)]);
  /** A imagem sem o texto, que cobriria os blocos. */
  const view = (what) => { call(['key', 'f1', 'tap']); wait(10); picture(what); call(['key', 'f1', 'tap']); };
  const ring = (level) => [[1, 0], [-1, 0], [0, 1], [0, -1]].map(([dx, dz]) => [x + dx, y + 1 + level, z + dz]);
  const go = (...to) => { command(`tp @s ${to.join(' ')}`); wait(10); };
  const front = () => { go(x - 2, y, z + 0.5); };
  const close = () => { call(['close']); wait(5); };
  const read = (pos, path) => {
    const said = command(`data get block ${pos.join(' ')} ${path}`).chat ?? [];
    return /block data: (.*)/.exec(said.join(' '))?.[1];
  };
  const number = (pos, path) => Number.parseInt(read(pos, path) ?? 'NaN', 10);
  /** Metais, coques e andares que o alto-forno conta. */
  const load = () => ({
    ferro: [...(read(furnace, 'Charge') ?? '').matchAll(/Item: "/g)].length,
    coque: number(furnace, 'Coke'),
    andares: number(furnace, 'Levels'),
  });
  const same = (ferro, coque, andares) => JSON.stringify(load()) === JSON.stringify({ ferro, coque, andares });
  const slot = (id) => (call(['screen']).slots ?? []).find((seen) => seen.slot === id);
  const stackOf = (item) => game.slots().find((seen) => seen.item === item);
  const put = (item, to) => {
    call(['click-slot', stackOf(item).slot]);
    call(['click-slot', to]);
    if (call(['menu']).carried?.item) call(['click-slot', game.slots().find((seen) => !seen.item).slot]);
    wait(4);
  };
  const open = (pos) => { call(['select', STICK]); call(['interact', ...pos, 'west']); wait(5); };
  /** Sobe na borda da chamine e larga os itens la dentro, como quem joga. */
  const toss = (levels, ...items) => {
    go(x + 0.5, y + 2 + levels, z + 1.05);
    for (const item of items) {
      call(['look-at', x + 0.5, y + 1 + levels, z + 0.4]);
      call(['select', item]);
      call(['drop', 'all']);
      wait(3);
    }
    // Quem fica na borda recolhe o que a coluna empurra para cima.
    front();
    wait(40);
  };
  const strike = () => { call(['select', FLINT]); call(['interact', ...furnace, 'west']); wait(5); };
  /** Sopra o fole `times` vezes, de cima dele. */
  const blow = (times) => {
    go(x + 0.5, y + 2, z + 2.6);
    for (let i = 0; i < times; i += 1) { call(['select', STICK]); call(['interact', ...bellows, 'south']); wait(3); }
  };

  command('gamemode survival');
  command('time set noon');
  game.give([PLATE, 12], [FLUX, 4], [BRICKS, 4], [DOUBLE_PLATE, 8], [CRUCIBLE, 2], [STICK, 1]);
  set(base, 'minecraft:crafting_table');
  const bench = (...recipe) => {
    game.click(base, STICK);
    wait(5);
    for (const [item, cells] of recipe) game.fill(item, cells);
    game.craft();
  };
  for (let i = 0; i < 4; i += 1) bench([PLATE, [0, 1, 2]], [FLUX, [4]]);
  check('tres chapas e um fundente fazem o isolamento', count(INSULATION) === 4 && count(PLATE) === 0, count(INSULATION));
  for (let i = 0; i < 4; i += 1) bench([BRICKS, [0]], [INSULATION, [1]]);
  check('com o tijolo refratario, vira parede de alto-forno', count(WALL) === 4 && count(BRICKS) === 0, count(WALL));
  bench([DOUBLE_PLATE, [0, 1, 2, 3, 5, 6, 7, 8]], [CRUCIBLE, [4]]);
  check('oito chapas duplas em volta de um cadinho fazem o alto-forno', count(FURNACE) === 1 && count(DOUBLE_PLATE) === 0, { forno: count(FURNACE), chapas: count(DOUBLE_PLATE) });

  set(base, 'minecraft:air');
  front();
  call(['place', ...base, '--item', CRUCIBLE]);
  wait(5);
  call(['place', ...furnace, '--item', FURNACE, '--sneak']);
  wait(25);
  check('o alto-forno fica em cima do cadinho', is(base, CRUCIBLE) && is(furnace, FURNACE) && property(furnace, 'lit') === 'false', game.block(furnace).slice(0, 120));

  // A estrutura.
  for (const pos of ring(1)) at(pos, BRICKS);
  wait(25);
  check('tijolo refratario sem isolamento nao serve de parede', load().andares === 0, load());
  game.give([IRON, 9], [FLUX, 6], [COKE, 12], [FLINT, 1], [TUYERE, 1], [MOLD, 1]);
  open(furnace);
  picture('bare');
  put(COKE, PORT);
  const refused = !slot(PORT)?.item;
  put(TUYERE, PORT);
  check('o espaco da tela so aceita ventaneira', refused && slot(PORT)?.item === TUYERE, { coque: refused, espaco: slot(PORT)?.item });
  call(['click-slot', PORT, 'shift']);
  wait(4);
  check('a ventaneira sai com um clique', count(TUYERE) === 1);
  close();
  for (const pos of ring(1)) at(pos, WALL);
  wait(25);
  check('com quatro paredes ha um andar', load().andares === 1, load());

  // A carga: metal e fundente entram em pares, e o coque nao entra sozinho.
  toss(1, COKE);
  check('so com coque nada entra', same(0, 0, 1) && is(core, 'minecraft:air'), load());
  toss(1, IRON);
  check('sem fundente o ferro fica na chamine, mas o coque entra', load().ferro === 0, load());
  /** Recomeca com a chamine e o bolso sem sobras, e joga estes montes. */
  const charge = (levels, iron, flux, coke) => {
    command('kill @e[type=item]');
    for (const item of [IRON, FLUX, COKE]) command(`clear @s ${item}`);
    game.give([IRON, iron], [FLUX, flux], [COKE, coke]);
    toss(levels, IRON, FLUX, COKE);
  };
  charge(1, 9, 6, 4);
  check('com fundente, entram quatro de cada', same(4, 4, 1), load());
  check('a coluna mostra a carga', is(core, 'frg:molten') && property(core, 'layers') === '4' && property(core, 'lit') === 'false', game.block(core).slice(0, 120));

  // Mais um andar, e cabem mais quatro de cada. O fundente so da para dois. A sobra sai antes: ela
  // ainda esta na chamine, e entraria assim que o andar ficasse pronto.
  command('kill @e[type=item]');
  for (const pos of ring(2)) at(pos, WALL);
  charge(2, 4, 2, 4);
  check('com dois andares cabe o dobro, e cada ferro pede um fundente', same(6, 8, 2), load());
  set([x + 1, y + 3, z], 'minecraft:air');
  wait(25);
  check('sem uma parede, o que passa de um andar cai', same(4, 4, 1), load());
  // Dois ferros nao tinham entrado; caem mais dois, com o fundente e o coque deles.
  const fallen = [IRON, FLUX, COKE].map((item) => game.owned(item));
  check('nada se cria nem se perde na queda', String(fallen) === '4,2,4', fallen);
  // Com a parede de volta, o que esta solto na chamine entraria de novo.
  command('kill @e[type=item]');
  wait(3);
  set([x + 1, y + 3, z], WALL);
  charge(2, 2, 2, 4);

  // Fogo e ar.
  strike();
  check('o isqueiro acende', property(furnace, 'lit') === 'true' && property(core, 'lit') === 'true', game.block(furnace).slice(0, 110));
  go(x - 2.5, y, z + 3);
  call(['look-at', x + 0.5, y + 1.8, z + 0.5]);
  view('lit');
  set([x, y, z + 1], 'minecraft:stone');
  set(bellows, BELLOWS);
  blow(1);
  check('sem ventaneira o ar nao entra', !!game.message(/needs a tuyere/) && number(furnace, 'AirTicks') === 0, { ar: number(furnace, 'AirTicks') });
  front();
  open(furnace);
  put(TUYERE, PORT);
  close();
  // O molde ja espera na saida do cadinho.
  call(['select', STICK]);
  call(['interact', ...base, 'west']);
  wait(5);
  put(MOLD, OUTPUT);
  close();
  blow(3);
  const air = number(furnace, 'AirTicks');
  check('com a ventaneira, cada sopro da 200 ticks de ar', air > 500 && air <= 600, air);

  // O lingote esquenta (2,5 - 0,5) / 1,429 grau por tick: uns 1100 ticks ate os 1535 graus.
  game.sprint(400);
  blow(2);
  front();
  open(furnace);
  picture('hot');
  close();
  check('antes dos 1535 graus nada derrete', load().ferro === 6 && number(furnace, 'PigIron') === 0, { ...load(), graus: number(furnace, 'Temperature') / 1000 });
  for (let i = 0; i < 6 && load().ferro > 0; i += 1) { blow(2); game.sprint(300); }
  check('o ferro derrete e o fundente vai com ele', load().ferro === 0, { ...load(), gusa: number(furnace, 'PigIron') });
  game.until(() => /Metal: ?144/.test(read(base, 'Items') ?? ''), 1200);
  // Medido enquanto pinga: sem gusa caindo, e sem forja embaixo, o cadinho esfria.
  const heat = number(base, 'Temperature') / 1000;
  check('o gusa leva o calor do alto-forno ao cadinho', heat > 1535, heat);
  // Um mB por tick: cinco lingotes levam 720.
  for (let i = 0; i < 3; i += 1) { blow(2); game.sprint(300); }
  check('seis lingotes viram seis de gusa: um no molde, cinco no cadinho', number(base, 'Metal') === 5 * 144 && number(furnace, 'PigIron') === 0 && /pig_iron/.test(read(base, 'Parts') ?? ''), { cadinho: number(base, 'Metal'), forno: number(furnace, 'PigIron'), partes: read(base, 'Parts') });
  const wear = Number(/minecraft:damage": (\d+)/.exec(read(furnace, 'Items') ?? '')?.[1]);
  check('a ventaneira se gasta uma vez por segundo de ar', wear >= 40 && wear <= 130, wear);
  front();
  call(['select', STICK]);
  call(['interact', ...base, 'west']);
  wait(5);
  picture('crucible');
  call(['click-slot', OUTPUT, 'shift']);
  close();
  game.until(() => { command(`data get entity @s Inventory`); return false; }, 5);
  // O molde esfria na mao ate o gusa endurecer.
  game.sprint(1200);
  call(['select', MOLD]);
  game.use();
  check('do molde sai o lingote de ferro-gusa', count(PIG_INGOT) === 1, count(PIG_INGOT));

  // Fecha e abre o mundo com carga dentro.
  charge(2, 4, 4, 8);
  if (property(furnace, 'lit') === 'false') strike();
  const before = load();
  game.reopen();
  check('a carga e o fogo ficam depois de reabrir o mundo', before.ferro === 4 && load().ferro === 4 && property(furnace, 'lit') === 'true', { antes: before, depois: load() });

  // Quebrado, devolve tudo e a coluna some.
  const inside = load();
  game.give([PICKAXE, 1]);
  for (const item of [IRON, FLUX, COKE]) command(`clear @s ${item}`);
  command('kill @e[type=item]');
  front();
  call(['select', PICKAXE]);
  call(['break', ...furnace]);
  wait(10);
  const back = Object.fromEntries([IRON, FLUX, COKE, TUYERE, FURNACE].map((item) => [item.split(':')[1], game.owned(item)]));
  check('quebrado aceso, devolve a carga, a ventaneira e o bloco',
    back.iron_ingot === inside.ferro && back.flux === inside.ferro && back.coke >= inside.coque - 1 && back.copper_tuyere === 1 && back.blast_furnace === 1, back);
  check('a coluna some', is(core, 'minecraft:air'), game.block(core).slice(0, 60));
}, { draws: true });
