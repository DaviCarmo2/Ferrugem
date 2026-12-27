// Tick em que cada minerio pequeno derrete em um vaso, em uma forja nova com cinco carvoes. E uma
// conta a parte da do mod, em ponto flutuante, para conferi-lo.
// Uso: node tools/ingame/melting.mjs cobre=6 bismuto=2 zinco=2
import { fileURLToPath } from 'node:url';

/** Fusao, capacidade do minerio pequeno e do metal por mB, em docs/reference/BRONZE.md. */
const ORES = {
  cobre: { melts: 1080, ore: 1.143, perMb: 0.00857 },
  bismuto: { melts: 270, ore: 2.857, perMb: 0.02143 },
  zinco: { melts: 420, ore: 1.905, perMb: 0.01429 },
};
const ALLOYS = [
  { name: 'bronze de bismuto', perMb: 0.00857, parts: { cobre: [0.5, 0.65], bismuto: [0.1, 0.2], zinco: [0.2, 0.3] } },
  { name: 'latao', perMb: 0.00857, parts: { cobre: [0.7, 0.8], zinco: [0.2, 0.3] } },
];
const UNKNOWN = { name: 'desconhecido', perMb: 0.006 };
const SMALL_ORE_MB = 16;

function result(metal) {
  const names = Object.keys(metal);
  if (names.length === 1) return { name: names[0], perMb: ORES[names[0]].perMb };
  const total = Object.values(metal).reduce((sum, amount) => sum + amount, 0);
  return ALLOYS.find(({ parts }) => Object.keys(parts).length === names.length
    && names.every((name) => parts[name] && metal[name] / total >= parts[name][0] - 1e-9 && metal[name] / total <= parts[name][1] + 1e-9)) ?? UNKNOWN;
}

/** Passos [{ tick, name, amount }], um por minerio derretido. */
export function melting(counts) {
  const ores = { ...counts };
  const metal = {};
  const steps = [];
  // A forja nasce com 200 ticks a 500 graus; depois queima carvao, 1800 ticks a 1350.
  let [device, flame, burn, temperature] = [0, 500, 200, 0];
  const capacity = () => {
    const kinds = Object.entries(ores);
    const count = kinds.reduce((sum, [, amount]) => sum + amount, 0);
    const total = kinds.reduce((sum, [name, amount]) => sum + ORES[name].ore * amount, 0);
    const melted = Object.values(metal).reduce((sum, amount) => sum + amount, 0);
    return 1.2 + (count ? 0.7 * total + (0.3 * total) / count : 0)
      + (melted ? result(metal).perMb * (1 + 0.7 * (melted - 1)) : 0);
  };
  for (let tick = 1; Object.keys(ores).length; tick += 1) {
    if (tick > 9000) throw new Error('nao derreteu com cinco carvoes');
    burn -= 1;
    if (burn <= 0) [burn, flame] = [burn + 1800, 1350];
    device = Math.min(flame, device + 1);
    // Ganha 2,5 e perde 0,5 por unidade de capacidade, sem passar da forja.
    const c = capacity();
    temperature = Math.max(0, temperature - (tick > 1 ? 0.5 / c : 0));
    temperature = Math.max(temperature, Math.min(device, temperature + 2.5 / c));
    for (const name of Object.keys(ores).filter((ore) => temperature >= ORES[ore].melts)) {
      metal[name] = ores[name] * SMALL_ORE_MB;
      delete ores[name];
      const amount = Object.values(metal).reduce((sum, part) => sum + part, 0);
      steps.push({ tick, name: result(metal).name, amount });
    }
  }
  return steps;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const counts = Object.fromEntries(process.argv.slice(2).map((pair) => pair.split('=')).map(([name, count]) => [name, Number(count)]));
  for (const { tick, name, amount } of melting(counts)) console.log(`tick ${tick}: ${amount} mB, ${name}`);
}
