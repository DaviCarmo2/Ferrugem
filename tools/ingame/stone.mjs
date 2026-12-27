// Recolhe pedra e graveto do chao, lasca as cinco cabecas de pedra e usa cada ferramenta.
// Uso: node tools/ingame/stone.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { play } from './harness.mjs';

const ROCK = 'tfg:loose_rock';
const STICK = 'minecraft:stick';
const LOG = 'minecraft:oak_log';
const COBBLE = 'minecraft:cobblestone';
const HEADS = {
  axe: [' X   ', 'XXXX ', 'XXXXX', 'XXXX ', ' X   '],
  hammer: ['XXXXX', 'XXXXX', '  X  ', '     ', '     '],
  hoe: ['XXXXX', '   XX', '     ', '     ', '     '],
  knife: ['X    ', 'XX   ', 'XX   ', 'XX   ', 'XX   '],
  shovel: ['XXX  ', 'XXX  ', 'XXX  ', 'XXX  ', ' X   '],
};
const TOOLS = Object.keys(HEADS);
const stone = (tool) => `tfg:stone_${tool}`;
// Durabilidade da pedra no TerraFirmaGreg.
const USES = 48;

await play('stone', (game, pos) => {
  const { call, check, command, slots, count } = game;
  const [x, y, z] = pos;
  const floor = [x, y - 1, z];
  const set = (block, at = pos) => { command(`setblock ${at.join(' ')} ${block}`); game.wait(3); };
  const is = (block) => game.block(pos).includes(block);
  const isOpen = () => call(['screen']).slots?.some(({ slot }) => slot === 300) ?? false;
  const uses = (tool) => {
    const held = slots().find((slot) => slot.item === stone(tool));
    return held && (held.durability_left ?? USES);
  };
  /** Quebra `block` com `tool`, ou de mao vazia, e devolve os ticks gastos. */
  const dig = (block, tool) => {
    set(block);
    call(['select', tool ? stone(tool) : game.emptySlot()]);
    const { ticks } = call(['break', ...pos]);
    call(['collect', 6], { allowError: true });
    game.wait(5);
    return ticks;
  };
  /** O que a bancada em `pos` mostra para `cells`, pares [item, espacos]. */
  const shown = (...cells) => {
    game.click(pos);
    game.wait(5);
    for (const [item, at] of cells) game.fill(item, at);
    const made = call(['screen']).slots?.find(({ slot }) => slot === 200)?.item ?? null;
    call(['close']);
    game.wait(5);
    return made;
  };

  command('gamemode survival');
  game.wait(5);
  dig(`${ROCK}[count=3]`);
  check('a pedra solta com tres devolve tres', count(ROCK) === 3, count(ROCK));
  dig('tfg:loose_stick');
  check('o graveto solto vira graveto', count(STICK) === 1, count(STICK));
  game.click(floor, ROCK);
  game.wait(3);
  check('a pedra na mao volta para o chao', is(`${ROCK}`) && count(ROCK) === 2, count(ROCK));
  // `collect` anda ate os itens, que saltam ao acaso; sem isto o jogador as vezes cai no buraco.
  call(['tp', x - 1.5, y, z + 0.5]);
  set('minecraft:air', floor);
  game.wait(5);
  check('sem chao, a pedra solta cai e volta a ser item', !is(ROCK) && game.owned(ROCK) === 3, game.owned(ROCK));
  set('minecraft:stone', floor);
  command('kill @e[type=item]');
  command('clear @s');
  game.give([ROCK, 2]);

  call(['select', ROCK]);
  game.use();
  check('duas pedras abrem a tela de lascamento', isOpen());
  game.carve([[2, 2]]);
  check('o primeiro golpe ja gasta uma pedra', count(ROCK) === 1, count(ROCK));
  game.carve([[1, 2], [3, 2]]);
  call(['close']);
  game.wait(5);
  check('os outros golpes nao gastam, e desistir nao devolve', count(ROCK) === 1, count(ROCK));
  call(['select', ROCK]);
  game.use();
  check('com uma pedra so a tela nao abre', !isOpen());

  game.give([ROCK, 9]);
  for (const tool of TOOLS) game.knap(ROCK, HEADS[tool]);
  const heads = TOOLS.map((tool) => count(`${stone(tool)}_head`));
  check('cada desenho entrega a sua cabeca por uma pedra', heads.join() === '1,1,1,1,1' && count(ROCK) === 5,
    { cabecas: heads, pedras: count(ROCK) });
  call(['select', ROCK]);
  game.use();
  game.carve([[2, 0], [2, 1], [2, 2], [2, 3], [2, 4], [1, 0], [4, 0]]);
  call(['screenshot', join(game.home, `stone-knapping-${game.stamp}.png`)]);
  call(['close']);
  game.wait(5);
  check('uma pedra tambem faz duas facas', count('tfg:stone_knife_head') === 3, count('tfg:stone_knife_head'));

  game.give([STICK, 5]);
  for (const tool of TOOLS) {
    call(['open-inventory']);
    game.wait(5);
    game.fill(`${stone(tool)}_head`, [0]);
    game.fill(STICK, [3]);
    game.craft();
  }
  const made = TOOLS.map(uses);
  check('cabeca e graveto montam as cinco ferramentas', made.every((left) => left === USES), made);

  const bare = dig(LOG);
  const nothing = game.owned(LOG);
  const chopped = dig(LOG, 'axe');
  check('tora so sai com machado', nothing === 0 && count(LOG) === 1, { na_mao: nothing, com_machado: count(LOG) });
  const mined = dig('minecraft:stone', 'hammer');
  check('o martelo quebra pedra', count(COBBLE) === 1 && uses('hammer') === USES - 1, { pedregulho: count(COBBLE), usos: uses('hammer') });
  // Dureza x 30 / velocidade, arredondado para cima: 2 a 3,2 na tora e 1,5 a 5,2 na pedra; sem
  // colher, x 100. Logo depois de outro bloco, o jogo espera ate 5 ticks antes de comecar.
  check('os tempos sao os da referencia', bare >= 200 && bare <= 205 && chopped === 19 + 5 && mined === 9 + 5,
    { tora_na_mao: bare, tora: chopped, pedra: mined });
  dig('minecraft:iron_ore', 'hammer');
  dig('minecraft:diamond_ore', 'hammer');
  check('o martelo colhe ferro e nao diamante', count('minecraft:raw_iron') === 1 && count('minecraft:diamond') === 0);

  const straw = ['knife', 'hoe', 'axe'].map((tool) => {
    const before = count('tfg:straw');
    set('minecraft:grass_block', floor);
    dig('minecraft:short_grass', tool);
    return count('tfg:straw') - before;
  });
  check('faca e enxada tiram palha do capim, e machado nao', straw.join() === '1,1,0', straw);
  set('minecraft:grass_block');
  game.click(pos, stone('shovel'));
  game.wait(3);
  check('a pa de pedra faz caminho', is('dirt_path') && uses('shovel') === USES - 1, uses('shovel'));
  set('minecraft:dirt');
  game.click(pos, stone('hoe'));
  game.wait(3);
  check('a enxada de pedra ara a terra', is('farmland'));

  set('minecraft:crafting_table');
  game.give([ROCK, 4], ['minecraft:oak_planks', 3], [COBBLE, 8], [STICK, 2]);
  const both = [shown([ROCK, [0, 1, 3, 4]]), shown([COBBLE, [0]])];
  check('quatro pedras soltas fazem um pedregulho, e ele se desfaz', both.join() === `${COBBLE},${ROCK}`, both);
  const off = {
    picareta_de_madeira: shown(['minecraft:oak_planks', [0, 1, 2]], [STICK, [4, 7]]),
    picareta_de_pedra: shown([COBBLE, [0, 1, 2]], [STICK, [4, 7]]),
    fornalha: shown([COBBLE, [0, 1, 2, 3, 5, 6, 7, 8]]),
  };
  check('madeira, pedregulho e fornalha saem do comeco', Object.values(off).every((item) => item === null), off);

  call(['select', stone('hammer')]);
  call(['screenshot', join(game.home, `stone-held-${game.stamp}.png`)]);
}, { draws: true });
