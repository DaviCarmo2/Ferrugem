// Lasca argila na tela de verdade, clicando nas celulas, e grava imagens dela.
// Uso: node tools/ingame/knapping.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { play } from './harness.mjs';

const CLAY = 'minecraft:clay_ball';
const VESSEL = 'tfg:unfired_ceramic_vessel';
const MOLD = 'tfg:unfired_ceramic_ingot_mold';
// Medidas da tela, em src/knapping.rs.
const CELL = 16;
const GRID = [20, 12];
const SCREEN = [176, 186];
// Numero que o jogo da ao primeiro espaco de um menu.
const RESULT = 300;

await play('knapping', (game, pos) => {
  const { call, check, use } = game;
  const screen = () => call(['screen']);
  const isOpen = () => screen().slots?.some(({ slot }) => slot === RESULT) ?? false;
  const shown = () => screen().slots?.find(({ slot }) => slot === RESULT);
  const picture = (what) => call(['screenshot', join(game.home, `knapping-${what}-${game.stamp}.png`)]);
  let corner;
  /** Clica nas celulas [coluna, linha]. */
  const carve = (cells) => {
    for (const [column, row] of cells) {
      call(['click-at', corner[0] + GRID[0] + (column + 0.5) * CELL, corner[1] + GRID[1] + (row + 0.5) * CELL]);
    }
    game.wait(5);
  };

  game.give([CLAY, 12], ['minecraft:wooden_hoe', 1]);
  game.command('gamemode survival');
  game.wait(5);

  call(['select', CLAY]);
  use();
  check('a argila abre a tela de lascamento', isOpen());
  const { width, height } = picture('full');
  // A escala automatica da interface: a maior que deixa 320 x 240 na janela.
  const scale = Math.min(Math.floor(width / 320), Math.floor(height / 240));
  corner = [width, height].map((size, axis) => Math.floor((size / scale - SCREEN[axis]) / 2));
  carve([[0, 0], [4, 0], [0, 4]]);
  check('desenho incompleto nao mostra nada', !shown()?.item, shown());
  carve([[4, 4]]);
  game.until(() => shown()?.item);
  check('quatro cantos mostram o vaso cru', shown()?.item === VESSEL, shown());
  picture('vessel');
  call(['click-slot', RESULT]);
  game.wait(5);
  check('pegar o vaso fecha a tela e gasta 5 argilas', !isOpen() && game.count(VESSEL) === 1 && game.count(CLAY) === 7,
    { vaso: game.count(VESSEL), argila: game.count(CLAY) });

  call(['select', CLAY]);
  use();
  carve([[1, 1], [2, 1], [1, 2], [2, 2], [1, 3], [2, 3]]);
  game.until(() => shown()?.item);
  check('o vao no meio mostra dois moldes', shown()?.item === MOLD && shown()?.count === 2, shown());
  call(['close']);
  game.wait(5);
  check('fechar com o desenho pronto tambem entrega', game.count(MOLD) === 2 && game.count(CLAY) === 2,
    { moldes: game.count(MOLD), argila: game.count(CLAY) });

  call(['select', CLAY]);
  use();
  check('com menos de 5 argilas a tela nao abre', !isOpen());
  game.give([CLAY, 10]);
  call(['select', CLAY]);
  use();
  carve([[2, 2]]);
  call(['close']);
  game.wait(5);
  check('desistir nao gasta argila', game.count(CLAY) === 12, game.count(CLAY));

  call(['select', CLAY]);
  use();
  carve([[0, 0], [4, 0], [0, 4], [4, 4]]);
  game.until(() => shown()?.item);
  call(['click-slot', RESULT, 'shift']);
  game.wait(5);
  check('shift-clique entrega uma peca so', !isOpen() && game.count(VESSEL) === 2 && game.count(CLAY) === 7,
    { vasos: game.count(VESSEL), argila: game.count(CLAY) });

  // Capim sobre terra, ao lado da plataforma do jogador.
  const grass = (item) => {
    game.command(`setblock ${pos[0]} ${pos[1] - 1} ${pos[2]} minecraft:grass_block`);
    game.command(`setblock ${pos.join(' ')} minecraft:short_grass`);
    call(['select', item ?? game.emptySlot()]);
    call(['break', ...pos]);
    call(['collect', 6], { allowError: true });
    game.wait(10);
    return game.count('tfg:straw');
  };
  check('capim quebrado com a mao nao da palha', grass() === 0);
  check('capim cortado com enxada da palha', grass('minecraft:wooden_hoe') === 1, game.count('tfg:straw'));
}, { draws: true });
