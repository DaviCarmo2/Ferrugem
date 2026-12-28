// Alvo de cada receita da bigorna para uma semente, pelo sorteio do jogo base. E uma conta a
// parte da do mod, para conferi-la. Uso: node tools/ingame/targets.mjs SEMENTE NOME...
import { createHash } from 'node:crypto';
import { fileURLToPath } from 'node:url';

const MASK = (1n << 64n) - 1n;
const rotl = (value, by) => ((value << by) | (value >> (64n - by))) & MASK;
const mix = (value) => {
  let z = value;
  z = ((z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n) & MASK;
  z = ((z ^ (z >> 27n)) * 0x94d049bb133111ebn) & MASK;
  return z ^ (z >> 31n);
};
/** Xoroshiro128++ a partir de duas metades de 64 bits. */
export const random = ([lo, hi]) => () => {
  const out = (rotl((lo + hi) & MASK, 17n) + lo) & MASK;
  const crossed = hi ^ lo;
  lo = rotl(lo, 49n) ^ crossed ^ ((crossed << 21n) & MASK);
  hi = rotl(crossed, 28n);
  return out;
};

/** Um inteiro de 0 ate `bound`, sem ele e sem vies. */
export function below(next, bound) {
  for (;;) {
    const product = (next() & 0xffffffffn) * BigInt(bound);
    if ((product & 0xffffffffn) >= (1n << 32n) % BigInt(bound)) return Number(product >> 32n);
  }
}

export function target(seed, name) {
  const lo = (BigInt.asUintN(64, BigInt(seed)) ^ 0x6a09e667f3bcc909n) & MASK;
  const world = random([mix(lo), mix((lo + 0x9e3779b97f4a7c15n) & MASK)]);
  const digest = createHash('md5').update(name.includes(':') ? name : `tfc:anvil/${name}`).digest();
  const next = random([digest.readBigUInt64BE(0) ^ world(), digest.readBigUInt64BE(8) ^ world()]);
  return 40 + below(next, 74);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [seed, ...names] = process.argv.slice(2);
  for (const name of names) console.log(name, target(seed, name));
}
