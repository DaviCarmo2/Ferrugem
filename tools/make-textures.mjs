// Desenha os icones das pecas de argila e das cabecas de ferramenta a partir dos padroes de
// lascamento, mais os poucos itens sem icone no jogo base e os simbolos dos golpes da bigorna.
// Uso: node tools/make-textures.mjs
// O desenho sai de mods/tfg/src/sim/knapping.rs, entao o molde sempre mostra o que se lasca nele.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { crc32, deflateSync } from 'node:zlib';

const mod = resolve(dirname(fileURLToPath(import.meta.url)), '..', 'mods', 'tfg');
const out = join(mod, 'assets', 'tfg', 'textures', 'item');
const SIZE = 16;
const SIDE = 5;
const CELL = 3;

// [luz, meio, sombra, fundo do vao]
const RAW = ['c3c9d6', '9fa5b4', '6f7587', '474c5c'];
const FIRED = ['d48f6c', 'b5674a', '85452f', '4c241a'];
const COPPER = ['f5b08e', 'd3754f', '8f4329'];
const STONE = ['a9a9a9', '7f7f7f', '565656'];

function png(pixels, side = SIZE) {
  const chunk = (type, data) => {
    const body = Buffer.concat([Buffer.from(type, 'latin1'), data]);
    const [size, sum] = [Buffer.alloc(4), Buffer.alloc(4)];
    size.writeUInt32BE(data.length);
    sum.writeUInt32BE(crc32(body));
    return Buffer.concat([size, body, sum]);
  };
  const header = Buffer.alloc(13);
  header.writeUInt32BE(side, 0);
  header.writeUInt32BE(side, 4);
  header.set([8, 6, 0, 0, 0], 8);
  const rows = [];
  for (let y = 0; y < side; y += 1) {
    rows.push(Buffer.from([0]));
    for (let x = 0; x < side; x += 1) {
      const color = pixels(x, y);
      rows.push(color ? Buffer.from(`${color}ff`, 'hex') : Buffer.alloc(4));
    }
  }
  return Buffer.concat([
    Buffer.from('89504e470d0a1a0a', 'hex'), chunk('IHDR', header),
    chunk('IDAT', deflateSync(Buffer.concat(rows))), chunk('IEND', Buffer.alloc(0)),
  ]);
}

/** Pinta as celulas de `solid` com luz em cima e a esquerda e sombra do outro lado. */
function draw(name, solid, [light, base, dark], { rest, left = 0, top = 0 } = {}) {
  const inside = (x, y) => {
    const [column, row] = [Math.floor((x - left) / CELL), Math.floor((y - top) / CELL)];
    return column >= 0 && column < SIDE && row >= 0 && row < SIDE ? solid(column, row) : undefined;
  };
  writeFileSync(join(out, `${name}.png`), png((x, y) => {
    const here = inside(x, y);
    if (here === undefined) return undefined;
    if (!here) return rest;
    if (!inside(x - 1, y) || !inside(x, y - 1)) return light;
    return !inside(x + 1, y) || !inside(x, y + 1) ? dark : base;
  }));
}

/** Deslocamento que poe no meio da imagem as celulas `mark` do desenho. */
function centered(rows, mark) {
  const cells = rows.flatMap((row, y) => [...row].flatMap((cell, x) => (cell === mark ? [[x, y]] : [])));
  const [left, top] = [0, 1].map((axis) => {
    const along = cells.map((cell) => cell[axis]);
    const [first, last] = [Math.min(...along), Math.max(...along)];
    return Math.floor((SIZE - (last - first + 1) * CELL) / 2) - first * CELL;
  });
  return { left, top };
}

const source = readFileSync(join(mod, 'src', 'sim', 'knapping.rs'), 'utf8');
const recipes = [...source.matchAll(/result: "tfg:unfired_ceramic_(\w+)",\s*count: \d+,\s*rows: &\[([^\]]+)\]/g)];
if (!recipes.length) throw new Error('nenhum padrao encontrado em knapping.rs');
mkdirSync(out, { recursive: true });

for (const [, piece, text] of recipes) {
  const rows = [...text.matchAll(/"([X ]+)"/g)].map((found) => found[1]);
  // Fora do desenho a argila fica.
  const kept = (column, row) => (rows[row]?.[column] ?? 'X') === 'X';
  const isMold = piece.endsWith('_mold');
  draw(`unfired_ceramic_${piece}`, kept, RAW, { rest: isMold ? RAW[3] : undefined });
  if (isMold) draw(`ceramic_${piece}`, kept, FIRED, { rest: FIRED[3] });
  if (!piece.endsWith('_head_mold')) continue;
  // A cabeca de cobre tem a forma do vao.
  draw(`copper_${piece.replace('_mold', '')}`, (column, row) => !kept(column, row), COPPER, centered(rows, ' '));
}

// Cabecas de pedra: o proprio desenho. A mesma cabeca aparece em mais de um; vale o que faz uma so.
const heads = [...source.matchAll(/result: "tfg:(stone_\w+_head)",\s*count: 1,\s*rows: &\[([^\]]+)\]/g)];
if (heads.length !== 5) throw new Error(`esperava 5 cabecas de pedra, achei ${heads.length}`);
for (const [, head, text] of heads) {
  const rows = [...text.matchAll(/"([X ]+)"/g)].map((found) => found[1]);
  draw(head, (column, row) => rows[row]?.[column] === 'X', STONE, centered(rows, 'X'));
}

// `#` e cabo escuro, `+` cabo claro. Em luz, meio e sombra: `a`, `b` e `c` sao pedra, `d`, `e` e
// `f` cobre, `u`, `v` e `w` fundente.
const INK = {
  '#': '49361a', '+': '896727', a: STONE[0], b: STONE[1], c: STONE[2],
  d: COPPER[0], e: COPPER[1], f: COPPER[2], u: 'f4f1e6', v: 'd6d0bd', w: 'a59e89',
};
const SPRITES = {
  loose_rock: [
    '', '', '', '', '', '', '      aaaa', '    aaabbbb', '   aabbbbbbc', '   abbbbbbbcc', '   bbbbbbbccc',
    '    bbbbcccc', '      cccc',
  ],
  stone_hammer: [
    '', '      aaa', '     abbbc', '      bbbbc', '       bbbbc', '       +bbbbc', '      +#cbbbc', '     +#  cbc',
    '    +#    c', '   +#', '  +#', ' +#', ' #',
  ],
  stone_knife: [
    '', '', '', '          aa', '         abb', '        abbc', '       abbc', '      abbc', '      bbc',
    '     +#c', '    +#', '   +#', '   #',
  ],
  copper_double_ingot: [
    '', '', '', '    dddddddddd', '   deeeeeeeeef', '   deeeeeeeeef', '   deeeeeeeeef', '  ddddddddddff',
    ' deeeeeeeeef', ' deeeeeeeeef', ' deeeeeeeeef', ' fffffffffff',
  ],
  copper_plate: [
    '', '', ' dddddddddddddd', ...Array(9).fill(' deeeeeeeeeeeef'), ' ffffffffffffff',
  ],
  flux: [
    '', '', '', '', '', '', '       uu', '      uuvu', '     uuvvvv', '    uuvvuvvw', '   uvvuvvvvvw', '  uvvvvvwvvvww',
    '  vvwvvvvvwwww', '   wwwwwwwww',
  ],
};
for (const [name, rows] of Object.entries(SPRITES)) {
  writeFileSync(join(out, `${name}.png`), png((x, y) => INK[rows[y]?.[x]]));
}
// Simbolos da tela da bigorna, em 10 x 10. `#` e o traco e `+` a peca.
const STEPS = {
  hit: ['  ####', ' ######', '  ####', '    ##', '     ##', '      ##', '       ##', '', '++++++++++'],
  draw: ['', '', '  #    #', ' #      #', '##########', ' #      #', '  #    #', '', '++++++++++'],
  punch: ['    ##', '    ##', '    ##', '  ######', '   ####', '    ##', '', '++++  ++++', '++++  ++++'],
  bend: ['', '++++++', '+++++++', '     ++++', '      +++', '    # +++', '   ## +++', ' #####+++', '   ##', '    #'],
  upset: ['    ##', '  ######', '   ####', '    ##', '++++++++++', '++++++++++', '    ##', '   ####', '  ######', '    ##'],
  shrink: ['', '', '  #    #', '   #  #', '#### ####', '   #  #', '  #    #', '', ' ++++++++', ' ++++++++'],
  weld: ['', '    ##', '  #    #', '    ##', '', '++++++++++', '+++++ ++++', '++++ +++++', '++++++++++'],
};
const symbols = join(mod, 'assets', 'tfg', 'textures', 'gui', 'sprites', 'anvil');
mkdirSync(symbols, { recursive: true });
for (const [name, rows] of Object.entries(STEPS)) {
  const ink = { '#': '26262b', '+': COPPER[1] };
  writeFileSync(join(symbols, `${name}.png`), png((x, y) => ink[rows[y]?.[x]], 10));
}
console.log(`${recipes.length + heads.length} padroes desenhados em ${out}`);
