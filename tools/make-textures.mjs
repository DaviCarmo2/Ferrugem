// Desenha os icones das pecas de argila e das cabecas de cobre a partir dos padroes de lascamento.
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

function png(pixels) {
  const chunk = (type, data) => {
    const body = Buffer.concat([Buffer.from(type, 'latin1'), data]);
    const [size, sum] = [Buffer.alloc(4), Buffer.alloc(4)];
    size.writeUInt32BE(data.length);
    sum.writeUInt32BE(crc32(body));
    return Buffer.concat([size, body, sum]);
  };
  const header = Buffer.alloc(13);
  header.writeUInt32BE(SIZE, 0);
  header.writeUInt32BE(SIZE, 4);
  header.set([8, 6, 0, 0, 0], 8);
  const rows = [];
  for (let y = 0; y < SIZE; y += 1) {
    rows.push(Buffer.from([0]));
    for (let x = 0; x < SIZE; x += 1) {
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
  // A cabeca tem a forma do vao, no meio da imagem.
  const holes = rows.flatMap((row, y) => [...row].flatMap((cell, x) => (cell === ' ' ? [[x, y]] : [])));
  const [left, top] = [0, 1].map((axis) => {
    const along = holes.map((hole) => hole[axis]);
    const [first, last] = [Math.min(...along), Math.max(...along)];
    return Math.floor((SIZE - (last - first + 1) * CELL) / 2) - first * CELL;
  });
  draw(`copper_${piece.replace('_mold', '')}`, (column, row) => !kept(column, row), COPPER, { left, top });
}
console.log(`${recipes.length} padroes desenhados em ${out}`);
