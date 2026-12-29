// Onde nasce cada veio, pelo sorteio do jogo base. E uma conta a parte da do mod, para conferi-la.
// Uso: node tools/ingame/vein-map.mjs SEMENTE VEIO [CHUNK_X CHUNK_Z [RAIO_EM_CHUNKS]]
import { createHash } from 'node:crypto';
import { fileURLToPath } from 'node:url';
import { below, random } from './targets.mjs';

const MASK = (1n << 64n) - 1n;
/** Tamanho, raridade e faixa de altura a partir da superficie, de docs/reference/STEEL.md. */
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
};

/** O veio que nasce neste pedaco de mapa: o centro e as bolas, ou nada. */
export function veinIn(seed, name, chunkX, chunkZ) {
  const { size, rarity, minY, maxY } = VEINS[name];
  const digest = createHash('md5').update(name).digest();
  const next = random([
    (BigInt(seed) ^ (BigInt(chunkX) * 61728364132n)) & MASK,
    (digest.readBigUInt64BE(0) ^ digest.readBigUInt64BE(8) ^ (BigInt(chunkZ) * 16298364123n)) & MASK,
  ]);
  if (below(next, rarity)) return undefined;
  const fraction = () => Number(next() >> 11n) / 2 ** 53;
  const center = [chunkX * 16 + below(next, 16), Math.trunc((minY + maxY) / 2), chunkZ * 16 + below(next, 16)];
  const [widest, radius] = [0.3, 0.5].map((part) => Math.fround(Math.fround(part) * size));
  const balls = Array.from({ length: 5 + below(next, 2) }, () => {
    const at = [0, 1, 2].map(() => { const first = fraction(); return (first - fraction()) * radius; });
    return { at, weight: fraction() * widest };
  });
  return { center, balls };
}

/** Se o ponto, com a altura a partir da superficie, esta dentro da forma. */
export const holds = ({ center, balls }, point) => balls.reduce((sum, { at, weight }) => {
  const far = at.reduce((total, ball, axis) => total + (point[axis] - center[axis] - ball) ** 2, 0);
  return sum + (weight * weight) / far;
}, 0) > 1;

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
  for (const { center, balls } of veinsAround(seed, name, Number(chunkX), Number(chunkZ), Number(reach))) {
    console.log(center.join(' '), balls.length);
  }
}
