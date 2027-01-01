// Onde nasce cada veio, pelo sorteio do jogo base. E uma conta a parte da do mod, para conferi-la.
// Uso: node tools/ingame/vein-map.mjs SEMENTE VEIO [CHUNK_X CHUNK_Z [RAIO_EM_CHUNKS]]
import { createHash } from 'node:crypto';
import { fileURLToPath } from 'node:url';
import { below, random } from './targets.mjs';

const MASK = (1n << 64n) - 1n;
/**
 * Tamanho, raridade e faixa de altura, de docs/reference/STEEL.md. A altura conta a partir da
 * superficie, menos nos fundos, em que e a do mundo.
 */
export const VEINS = {
  surface_native_copper: { size: 15, rarity: 70, minY: -20, maxY: -5 },
  surface_bismuth: { size: 15, rarity: 70, minY: -30, maxY: -10 },
  surface_sphalerite: { size: 15, rarity: 80, minY: -20, maxY: -5 },
  surface_hematite: { size: 15, rarity: 75, minY: -20, maxY: -5 },
  surface_limonite: { size: 15, rarity: 120, minY: -20, maxY: -5 },
  surface_magnetite: { size: 15, rarity: 120, minY: -20, maxY: -5 },
  surface_nickel: { size: 15, rarity: 90, minY: -20, maxY: -5 },
  surface_gold: { size: 15, rarity: 85, minY: -20, maxY: -5 },
  surface_cobaltite: { size: 15, rarity: 120, minY: -20, maxY: -5 },
  surface_mica: { size: 10, rarity: 120, minY: -20, maxY: -5 },
  high_tin: { size: 35, rarity: 50, minY: -50, maxY: 0 },
  high_lead: { size: 25, rarity: 60, minY: -30, maxY: 0 },
  high_realgar: { size: 20, rarity: 70, minY: -30, maxY: 1, disc: 12 },
  deep_magnetite_olivine: { size: 37, rarity: 160, minY: -50, maxY: 20, deep: true },
  deep_sapphire: {
    size: 30, rarity: 180, minY: -50, maxY: 20, deep: true,
    pipe: { height: 60, radius: 10, skew: [7, 20], slant: [2, 5] },
  },
};

/** O veio que nasce neste pedaco de mapa: o centro e as bolas, o cano ou o disco, ou nada. */
export function veinIn(seed, name, chunkX, chunkZ) {
  const { size, rarity, minY, maxY, pipe, disc } = VEINS[name];
  const digest = createHash('md5').update(name).digest();
  const next = random([
    (BigInt(seed) ^ (BigInt(chunkX) * 61728364132n)) & MASK,
    (digest.readBigUInt64BE(0) ^ digest.readBigUInt64BE(8) ^ (BigInt(chunkZ) * 16298364123n)) & MASK,
  ]);
  if (below(next, rarity)) return undefined;
  const fraction = () => Number(next() >> 11n) / 2 ** 53;
  const short = () => Number(next() >> 40n) / 2 ** 24;
  // O cano pende para um lado, sorteado antes do lugar.
  const angle = pipe && Math.fround(Math.fround(short() * 2) * Math.fround(Math.PI));
  const center = [chunkX * 16 + below(next, 16), Math.trunc((minY + maxY) / 2), chunkZ * 16 + below(next, 16)];
  if (pipe) {
    // De que ponta ele afina: com o sinal zero destes veios, sempre a de cima.
    short();
    const [skew, slant] = [pipe.skew, pipe.slant].map(([least, most]) => least + below(next, 1 + most - least));
    const lean = [Math.cos(angle), Math.sin(angle)].map((side) => skew * side);
    return { center, pipe: { ...pipe, lean, slant } };
  }
  const [least, widest, radius] = [0.1, 0.3, 0.5].map((part) => Math.fround(Math.fround(part) * size));
  // O disco e um punhado de circulos, sem altura, e nenhum pequeno demais.
  const [axes, few, more, smallest] = disc ? [[0, 1], 3, 5, least] : [[0, 1, 2], 5, 2, 0];
  const balls = Array.from({ length: few + below(next, more) }, () => {
    const at = axes.map(() => { const first = fraction(); return (first - fraction()) * radius; });
    return { at, weight: fraction() * (widest - smallest) + smallest };
  });
  return { center, balls, disc };
}

/** Se o ponto esta dentro da forma. */
export function holds({ center, balls, pipe, disc }, point) {
  const from = point.map((at, axis) => at - center[axis]);
  if (disc) return Math.abs(from[1]) <= disc && pullOf(balls, [from[0], from[2]]) > 1;
  if (pipe) {
    const up = from[1] / pipe.height;
    const [x, z] = [Math.trunc(from[0] + pipe.lean[0] * up), Math.trunc(from[2] + pipe.lean[1] * up)];
    const part = up + 0.5;
    const wide = pipe.radius * (1 - part) + (pipe.radius - pipe.slant) * part;
    return Math.abs(up) < 1 && x * x + z * z < wide * wide;
  }
  return pullOf(balls, from) > 1;
}

/** Quanto as bolas, ou os circulos, puxam o ponto. */
function pullOf(balls, from) {
  return balls.reduce((sum, { at, weight }) => {
    const far = at.reduce((total, ball, axis) => total + (from[axis] - ball) ** 2, 0);
    return sum + (weight * weight) / far;
  }, 0);
}

/** Que parte da densidade vale no ponto, que esta dentro. So no disco ela varia. */
export function richness({ center, balls, disc }, point) {
  if (!disc) return 1;
  const [x, y, z] = point.map((at, axis) => at - center[axis]);
  const slide = (value, [from, to], [first, last]) => first + Math.min(1, Math.max(0, (value - from) / (to - from))) * (last - first);
  return slide(Math.abs(y - disc), [0.7 * disc, disc], [1, 0.4]) * slide(pullOf(balls, [x, z]), [2, 1], [1, 0.6]);
}

/** Os blocos da forma dentro da faixa de altura. */
export function* cells(name, vein) {
  const { size, minY, maxY } = VEINS[name];
  const [x, y, z] = vein.center;
  for (let dx = -size; dx <= size; dx += 1) {
    for (let dz = -size; dz <= size; dz += 1) {
      for (let at = minY; at <= maxY; at += 1) {
        const cell = [x + dx, at, z + dz];
        if ((vein.pipe || Math.abs(at - y) <= size) && holds(vein, cell)) yield cell;
      }
    }
  }
}

/** Quantos blocos sao. */
export function volume(name, vein) {
  let count = 0;
  for (const _ of cells(name, vein)) count += 1;
  return count;
}

/** Os veios a ate `reach` pedacos daqui, do mais perto ao mais longe. */
export function veinsAround(seed, name, chunkX, chunkZ, reach) {
  const found = [];
  for (let x = chunkX - reach; x <= chunkX + reach; x += 1) {
    for (let z = chunkZ - reach; z <= chunkZ + reach; z += 1) {
      const vein = veinIn(seed, name, x, z);
      if (vein) found.push(vein);
    }
  }
  const far = ({ center: [x, , z] }) => Math.hypot(x - chunkX * 16 - 8, z - chunkZ * 16 - 8);
  return found.sort((a, b) => far(a) - far(b));
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [seed, name, chunkX = 0, chunkZ = 0, reach = 20] = process.argv.slice(2);
  for (const vein of veinsAround(seed, name, Number(chunkX), Number(chunkZ), Number(reach))) {
    console.log(vein.center.join(' '), volume(name, vein));
  }
}
