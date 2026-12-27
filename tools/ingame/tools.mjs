// Funde cabecas de cobre, monta as ferramentas e usa cada uma no jogo de verdade.
// Uso: node tools/ingame/tools.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { play } from './harness.mjs';

const VESSEL = 'tfg:ceramic_vessel';
const STICK = 'minecraft:stick';
const TOOLS = ['pickaxe', 'axe', 'shovel', 'hoe'];
const mold = (tool) => `tfg:ceramic_${tool}_head_mold`;
const head = (tool) => `tfg:copper_${tool}_head`;
const copper = (tool) => `tfg:copper_${tool}`;
// Durabilidade do cobre no TerraFirmaGreg.
const USES = 660;

await play('tools', (game, pos) => {
  const { call, check, command, slots, swapHands } = game;
  const [x, y, z] = pos;
  const set = (block) => { command(`setblock ${pos.join(' ')} ${block}`); game.wait(3); };
  const is = (block) => game.block(pos).includes(block);
  const uses = (tool) => {
    const held = slots().find((slot) => slot.item === copper(tool));
    return held && (held.durability_left ?? USES);
  };
  const result = () => {
    game.wait(3);
    return call(['screen']).slots?.find(({ slot }) => slot === 200)?.item ?? null;
  };
  const dig = (tool, block) => {
    set(block);
    call(['select', copper(tool)]);
    const before = uses(tool);
    const { ticks } = call(['break', ...pos]);
    // O cliente some com o bloco na hora. O gasto vem do servidor, que pode atrasar.
    game.until(() => uses(tool) !== before);
    call(['collect', 6], { allowError: true });
    game.wait(5);
    return ticks;
  };

  command('time query gametime');
  game.wait(2);
  const now = Number(game.message(/time is (\d+)/i)?.[1]);
  const heat = (degrees) => `Temperature:${degrees}000000L,MeasuredAt:${now}L`;
  // Vaso com um lingote derretido e tres moldes ja cheios: a fusao e provada em copper.mjs.
  command(`give @s ${VESSEL}[tfg:vessel={Ores:[],Metal:144,${heat(1340)}}]`);
  for (const tool of ['pickaxe', 'shovel', 'hoe']) command(`give @s ${mold(tool)}[tfg:mold={Metal:144,${heat(900)}}]`);
  game.give([mold('axe'), 1], [STICK, 6]);
  command('gamemode survival');
  game.wait(5);

  call(['select', mold('axe')]);
  swapHands();
  call(['select', VESSEL]);
  // Encher leva 144 ticks. Sobra tempo para a maquina ocupada.
  game.use('--hold', 12);
  const poured = /Metal:(\d+)/.exec(call(['inventory']).offhand?.components)?.[1];
  check('o vaso enche um molde de cabeca', poured === '144', poured);
  swapHands();
  // O metal precisa endurecer antes de sair.
  game.sprint(1200);
  let broken = 0;
  for (const tool of TOOLS) {
    call(['select', mold(tool)]);
    game.use();
    broken += game.count(mold(tool)) === 0;
  }
  const heads = TOOLS.map((tool) => game.count(head(tool)));
  check('cada molde entrega a sua cabeca', heads.join() === '1,1,1,1', { cabecas: heads, moldes_quebrados: broken });

  for (const tool of TOOLS) {
    call(['open-inventory']);
    game.wait(5);
    game.fill(head(tool), [0]);
    game.fill(STICK, [3]);
    if (tool === 'pickaxe') call(['screenshot', join(game.home, `tools-craft-${game.stamp}.png`)]);
    game.craft();
  }
  const made = TOOLS.map(uses);
  check('cabeca e graveto montam as quatro ferramentas', made.every((left) => left === USES) && game.count(STICK) === 2, made);

  set('minecraft:crafting_table');
  const pattern = (material) => {
    game.click(pos);
    game.wait(5);
    game.fill(material, [0, 1, 2]);
    game.fill(STICK, [4, 7]);
    const item = result();
    call(['close']);
    game.wait(5);
    return item;
  };
  // O ouro ainda faz a dele: prova que a bancada leu a receita.
  game.give(['minecraft:copper_ingot', 3], ['minecraft:iron_ingot', 3], ['minecraft:gold_ingot', 3]);
  const shown = ['gold', 'copper', 'iron'].map((metal) => pattern(`minecraft:${metal}_ingot`));
  check('lingotes na bancada nao fazem mais picareta de cobre nem de ferro', shown[0] === 'minecraft:golden_pickaxe' && shown[1] === null && shown[2] === null, shown);

  const stone = dig('pickaxe', 'minecraft:stone');
  dig('pickaxe', 'minecraft:diamond_ore');
  check('a picareta colhe minerio de diamante, como no nivel 2 da referencia', game.count('minecraft:diamond') >= 1);
  check('cada bloco quebrado gasta 1 uso', uses('pickaxe') === USES - 2, uses('pickaxe'));

  set('minecraft:oak_log');
  game.click(pos, copper('axe'));
  game.wait(3);
  check('o machado descasca a tora', is('stripped_oak_log') && uses('axe') === USES - 1, uses('axe'));
  const log = dig('axe', 'minecraft:oak_log');
  // Dureza x 30 / velocidade, arredondado para cima: 1,5 a 6 na pedra e 2 a 4 na tora. Do segundo
  // bloco em diante, o jogo espera 5 ticks antes de comecar.
  check('pedra e tora saem no tempo da referencia', stone === 8 && log === 15 + 5, { pedra: stone, tora: log });
  set('minecraft:grass_block');
  game.click(pos, copper('shovel'));
  game.wait(3);
  check('a pa faz caminho', is('dirt_path') && uses('shovel') === USES - 1, uses('shovel'));
  set('minecraft:dirt');
  game.click(pos, copper('hoe'));
  game.wait(3);
  check('a enxada ara a terra', is('farmland') && uses('hoe') === USES - 1, uses('hoe'));

  command(`setblock ${x} ${y - 1} ${z} minecraft:grass_block`);
  dig('hoe', 'minecraft:short_grass');
  check('a enxada de cobre tira palha do capim', game.count('tfg:straw') === 1, game.count('tfg:straw'));

  // A picareta nas maos e as quatro na barra, para conferir os modelos.
  call(['select', copper('pickaxe')]);
  call(['screenshot', join(game.home, `tools-held-${game.stamp}.png`)]);
}, { draws: true });
