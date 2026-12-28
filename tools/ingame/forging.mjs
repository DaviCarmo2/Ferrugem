// Como forjar uma peca na bigorna: golpes, onde ficam na tela e a menor sequencia ate um alvo.

// Medidas da tela, em src/anvil.rs.
export const SCREEN = [176, 207];
export const cell = (index) => {
  const row = Math.floor(index / 4);
  // Da nona receita em diante, as linhas sobem a partir da grade dos golpes.
  return [61 + 18 * (index % 4), row < 2 ? 58 + 18 * row : 58 - 18 * (row - 1)];
};
/** Trabalho e celula de cada golpe. */
export const STEPS = {
  hitLight: [-3, 0], hitMedium: [-6, 1], punch: [2, 2], bend: [7, 3],
  hitHard: [-9, 4], draw: [-15, 5], upset: [13, 6], shrink: [16, 7],
};

const HITS = ['hitLight', 'hitMedium', 'hitHard'];
/** As ultimas batidas que cada receita aceita. */
export const ENDINGS = {
  sheet: HITS.flatMap((a) => HITS.flatMap((b) => HITS.map((c) => [a, b, c]))),
  pickaxe: [['bend', 'draw', 'punch'], ['draw', 'bend', 'punch']],
  axe: HITS.map((hit) => ['upset', hit, 'punch']),
  shovel: HITS.map((hit) => [hit, 'punch']),
  hoe: HITS.flatMap((hit) => [[hit, 'bend', 'punch'], ['bend', hit, 'punch']]),
  tuyere: [['bend', 'bend']],
  tap: HITS.map((hit) => ['upset', 'upset', hit]),
  rod: [['draw']],
  bolt: [['draw', 'draw', 'punch']],
  screw: [['shrink', 'punch', 'punch']],
  spring: HITS.map((hit) => ['bend', 'bend', hit]),
  gear: HITS.map((hit) => ['draw', 'shrink', hit]),
  file: [['bend', 'punch', 'upset'], ['punch', 'bend', 'upset']],
  chisel: HITS.flatMap((a) => HITS.flatMap((b) => [['draw', a, b], [a, 'draw', b]])),
};

/** Menor sequencia de golpes ate `target` que termina em um dos `endings`, sem sair da barra. */
export function solve(target, endings) {
  const plans = endings.flatMap((ending) => {
    const goal = target - ending.reduce((sum, name) => sum + STEPS[name][0], 0);
    const from = new Map([[0, []]]);
    for (const [work, path] of from) {
      if (work === goal) return [[...path, ...ending]];
      for (const [name, [change]] of Object.entries(STEPS)) {
        const next = work + change;
        if (next >= 0 && next <= 150 && !from.has(next)) from.set(next, [...path, name]);
      }
    }
    return [];
  });
  const stays = plans.filter((plan) => {
    let work = 0;
    return plan.every((name) => { work += STEPS[name][0]; return work >= 0 && work <= 150; });
  });
  return stays.sort((a, b) => a.length - b.length)[0];
}
