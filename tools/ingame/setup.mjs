// Monta fogueira e forja no jogo de verdade, com o que o jogador acha e fabrica.
// Uso: node tools/ingame/setup.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { play } from './harness.mjs';

const CHARCOAL = 'minecraft:charcoal';
const FLINT = 'minecraft:flint_and_steel';
const LOG = 'minecraft:oak_log';
const STICK = 'minecraft:stick';
const FIRESTARTER = 'tfg:firestarter';
const COPPER = 'tfg:small_native_copper';
const PLANKS = 'minecraft:oak_planks';
const LEATHER = 'minecraft:leather';
const BELLOWS = 'tfg:bellows';

await play('setup', (game, pos) => {
  const { call, check, command } = game;
  const [x, y, z] = pos;
  const floor = [x, y - 1, z];
  const top = [x, y + 1, z];
  const walls = [[x - 1, y, z], [x + 1, y, z], [x, y, z + 1], [x, y, z - 1]];
  const set = (at, block, ...mode) => { command(`setblock ${at.join(' ')} ${[block, ...mode].join(' ')}`); game.wait(3); };
  const is = (at, block) => game.block(at).includes(block);
  const said = (pattern) => !!game.message(pattern);
  // Sem desgaste, o jogo nao informa a durabilidade.
  const uses = () => {
    const held = call(['inventory']).hotbar.find((slot) => slot.item === FIRESTARTER);
    return held && (held.durability_left ?? 8);
  };
  const loose = () => call(['entities', 6, 'item']).entities.length;
  const layers = () => Number(/layers=(\d)/.exec(game.block(pos))?.[1] ?? 0);
  const click = (at, item) => { game.click(at, item); game.wait(3); };
  /** Esfrega os gravetos ate o fim, olhando para o topo de `at`. */
  const rub = (at) => {
    call(['select', FIRESTARTER]);
    call(['look-at', at[0] + 0.5, at[1] + 1, at[2] + 0.5]);
    call(['use-item', '--hold', 4]);
    game.wait(5);
  };
  const picture = (what) => {
    call(['look-at', x + 0.5, y + 0.3, z + 0.5]);
    game.wait(3);
    call(['screenshot', join(game.home, `setup-${what}-${game.stamp}.png`)]);
  };
  /** Quebra de mao vazia e entra no lugar do bloco para recolher o que caiu. */
  const bare = (at) => {
    call(['select', game.emptySlot()]);
    call(['break', ...at]);
    call(['tp', at[0] + 0.5, at[1], at[2] + 0.5]);
    game.wait(40);
  };
  const throwDown = (item, count) => command(`summon item ${x + 0.5} ${y + 0.1} ${z + 0.5} {Item:{id:"${item}",count:${count}},PickupDelay:200}`);

  game.give([STICK, 2], ['tfg:straw', 1], [LOG, 4], [FLINT, 1], [CHARCOAL, 24], [PLANKS, 6], [LEATHER, 3]);
  command('gamemode survival');
  game.wait(5);

  /** Poe uma unidade do item em cada espaco da grade aberta, que comeca no 100. */
  const fill = (item, slots) => {
    call(['click-slot', call(['inventory']).hotbar.find((slot) => slot.item === item).slot]);
    for (const slot of slots) call(['click-slot', 100 + slot, 'right']);
  };
  const craft = () => { game.wait(3); call(['click-slot', 200, 'shift']); call(['close']); game.wait(5); };

  // Dois gravetos em diagonal na grade 2x2 do inventario.
  call(['key', 'e', 'tap']);
  game.wait(5);
  fill(STICK, [1, 2]);
  craft();
  check('dois gravetos em diagonal fazem o acendedor', game.count(FIRESTARTER) === 1 && game.count(STICK) === 0 && uses() === 8, uses());

  set(pos, 'minecraft:crafting_table');
  game.click(pos);
  game.wait(5);
  fill(PLANKS, [0, 1, 2, 6, 7, 8]);
  fill(LEATHER, [3, 4, 5]);
  craft();
  check('tabuas e couro fazem o fole na bancada', game.count(BELLOWS) === 1 && game.count(PLANKS) === 0 && game.count(LEATHER) === 0);
  set(pos, 'minecraft:air');

  rub(floor);
  check('sem material no chao, avisa e gasta 1 uso', said(/drop 3 sticks and a log/) && uses() === 7, uses());
  throwDown(STICK, 3);
  throwDown(LOG, 1);
  throwDown('tfg:straw', 5);
  game.wait(10);
  rub(floor);
  check('gravetos, tora e palha viram fogueira acesa', is(pos, 'tfg:fire_pit') && game.isLit(pos) && uses() === 6, uses());
  check('os itens do chao foram usados', loose() === 0, loose());

  picture('fire-pit');
  click(pos, LOG);
  click(pos, LOG);
  check('a fogueira aceita toras', game.count(LOG) === 2, game.count(LOG));
  set(floor, 'minecraft:air');
  game.wait(10);
  // A primeira tora ja queima e se perde; as duas guardadas voltam.
  check('sem chao, a fogueira cai e devolve as toras', !is(pos, 'tfg:fire_pit') && game.owned(LOG) === 4, game.owned(LOG));
  set(floor, 'minecraft:stone');
  command('kill @e[type=item]');

  for (let i = 0; i < 9; i += 1) click(i ? pos : floor, CHARCOAL);
  check('o carvao empilha ate 8 camadas', layers() === 8 && game.count(CHARCOAL) === 16, { camadas: layers(), carvao: game.count(CHARCOAL) });
  picture('pile');
  set(floor, 'minecraft:air');
  check('sem chao, a pilha cai e devolve o carvao', layers() === 0 && game.owned(CHARCOAL) === 24, game.owned(CHARCOAL));
  command('kill @e[type=item]');
  set(floor, 'minecraft:stone');

  for (let i = 0; i < 6; i += 1) click(i ? pos : floor, CHARCOAL);
  click(pos, FLINT);
  check('6 camadas nao acendem', said(/at least 7 layers/) && layers() === 6);
  click(pos, CHARCOAL);
  click(pos, FLINT);
  check('sem paredes nao vira forja', said(/needs stone on all sides/) && layers() === 7);
  for (const wall of walls) set(wall, 'minecraft:stone');
  set(walls[1], 'minecraft:oak_planks');
  // Em cima da parede oeste, olhando para dentro.
  call(['tp', x - 0.5, y + 1, z + 0.5]);
  game.wait(5);
  click(pos, FLINT);
  check('parede de madeira nao serve', layers() === 7);
  set(walls[1], 'minecraft:stone');
  click(pos, FLINT);
  check('7 camadas entre pedras viram forja acesa', is(pos, 'tfg:charcoal_forge') && game.isLit(pos), game.block(pos).slice(0, 160));
  picture('forge');
  click(pos, CHARCOAL);
  set(top, 'minecraft:glass');
  check('tampar a forja apaga o fogo', !game.isLit(pos));
  set(top, 'minecraft:air');
  rub(pos);
  check('o acendedor reacende a forja com carvao', game.isLit(pos) && uses() === 5, uses());

  const before = game.count(CHARCOAL);
  bare(pos);
  check('quebrar a forja com a mao devolve as 7 camadas', game.count(CHARCOAL) - before >= 7, game.count(CHARCOAL) - before);

  set(pos, 'minecraft:air');
  command(`place feature tfg:small_native_copper ${pos.join(' ')}`);
  game.wait(5);
  const placed = is(pos, COPPER);
  picture('copper');
  call(['tp', x - 0.5, y + 1, z + 0.5]);
  bare(pos);
  check('o cobre solto sai com a mao', placed && game.count(COPPER) === 1, { placed, cobre: game.count(COPPER) });
  click(floor, COPPER);
  check('e pode voltar para o chao', is(pos, COPPER) || game.count(COPPER) === 0);
}, { draws: true });
