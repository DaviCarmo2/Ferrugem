// A lavadora e as duas centrifugas, no jogo de verdade: o que cada uma separa, e com que frequencia,
// as saidas cheias, a chave de boca que esvazia as tres, o po que a agua do mundo limpa, e o caminho
// do realgar e da esfalerita ate o diodo. Grava imagens.
// Uso: node tools/ingame/refining.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { RECIPES, full } from './bench.mjs';
import { play } from './harness.mjs';

const ORDER = ['ore_washer', 'centrifuge', 'thermal_centrifuge', 'small_gallium_arsenide_dust'];
const WATER = 'fluids:[{Fluid:"minecraft:water",Amount:8000}]';

await play('refining', (game, [x, y, z]) => {
  const { call, check, command, count, wait } = game;
  const set = (at, block) => { command(`setblock ${at.join(' ')} ${block}`); wait(2); };
  const picture = (what) => call(['screenshot', join(game.home, `refining-${what}-${game.stamp}.png`)]);
  const view = (what) => { call(['key', 'f1', 'tap']); wait(5); picture(what); call(['key', 'f1', 'tap']); wait(5); };
  const read = (at, path) => (command(`data get block ${at.join(' ')} ${path}`).chat ?? []).join(' ').match(/block data: (.*)/)?.[1];
  const number = (at, path) => Number(/-?\d+/.exec(read(at, path) ?? '')?.[0] ?? NaN);
  /** Quanto ha de cada item em um bloco, a partir do espaco `from`: { item: quantos }. */
  const held = (at, from = 0) => {
    const found = {};
    for (const [entry] of (read(at, 'Items') ?? '').matchAll(/\{[^{}]*\}/g)) {
      const item = /id: "([^"]+)"/.exec(entry)?.[1].replace('frg:', '');
      if (Number(/Slot: (\d+)/.exec(entry)?.[1]) >= from) found[item] = (found[item] ?? 0) + Number(/count: (\d+)/i.exec(entry)?.[1] ?? 1);
    }
    return found;
  };
  const load = (at, slot, item, amount = 1) => command(`item replace block ${at.join(' ')} container.${slot} with ${full(item)} ${amount}`);
  const merge = (at, data) => command(`data merge block ${at.join(' ')} {${data}}`);
  const same = (got, asked) => Object.keys({ ...got, ...asked }).every((item) => got[item] === asked[item]);

  // Da bancada.
  command('gamemode survival');
  const bench = [x - 2, y, z - 2];
  set(bench, 'minecraft:crafting_table');
  command(`tp @s ${x - 1.5} ${y} ${z + 0.2} 180 40`);
  wait(5);
  const broken = [];
  for (const result of ORDER) {
    const [amount, grid] = RECIPES[result];
    game.give(...grid.map(([item, slots]) => [full(item), slots.length]));
    game.click(bench);
    wait(4);
    for (const [item, slots] of grid) game.fill(full(item), slots);
    game.craft();
    if (count(full(result)) !== amount) broken.push(result);
  }
  check('as tres maquinas e o montinho de semicondutor saem da bancada', !broken.length, broken);
  command('clear @s');
  set(bench, 'minecraft:air');

  // Cada receita em uma maquina: o que entra, e o que tem que haver no fim, sem o que e sorte.
  const spot = (dx, dz = -4) => [x + dx, y, z + dz];
  const JOBS = {
    'lavadora, circuito 2': [spot(-5), 'ore_washer', `Circuit:2,${WATER}`, [['crushed_native_copper', 5]], { washed_native_copper: 5 }],
    'po impuro na lavadora': [spot(-4), 'ore_washer', `Circuit:2,${WATER}`, [['impure_hematite_dust', 5]], { hematite_dust: 5 }],
    'realgar na centrifuga': [spot(-3), 'centrifuge', '', [['realgar_dust', 4]], { arsenic_dust: 2, sulfur_powder: 2 }],
    'triturado no triturador': [spot(-2), 'macerator', '', [['crushed_sphalerite', 3]], { impure_sphalerite_dust: 3 }],
    'lavado no triturador': [spot(-1), 'macerator', '', [['washed_sphalerite', 3]], { pure_sphalerite_dust: 3 }],
    'refinado no triturador': [spot(0), 'macerator', '', [['refined_sphalerite', 3]], { sphalerite_dust: 3 }],
    'realgar no triturador': [spot(1), 'macerator', '', [['realgar', 2]], { realgar_dust: 2 }],
    'realgar no martelo': [spot(2), 'forge_hammer', '', [['rich_realgar', 2]], { realgar: 4 }],
    semicondutor: [spot(3), 'mixer', 'Circuit:1', [['gallium_dust'], ['arsenic_dust']], { gallium_arsenide_dust: 2 }],
    'fio fino': [spot(4), 'wiremill', 'Circuit:3', [['minecraft:copper_ingot']], { copper_fine_wire: 8 }],
    'cobalto no forno': [spot(5), 'electric_furnace', '', [['cobalt_dust', 2]], { cobalt_ingot: 2 }],
    diodo: [spot(-4, -2), 'assembler', '', [['copper_fine_wire', 4], ['small_gallium_arsenide_dust']], { diode: 1 }],
  };
  for (const [at, block, nbt, items] of Object.values(JOBS)) {
    set(at, `frg:${block}[facing=south]`);
    if (nbt) merge(at, nbt);
    items.forEach(([item, amount = 1], slot) => load(at, slot, item, amount));
  }
  // O extrator, encostado na montadora, passa a ela o vidro derretido.
  const extractor = spot(-3, -2);
  set(extractor, 'frg:extractor[facing=south]');
  load(extractor, 0, 'glass_dust');
  // As que dependem de sorte levam uma pilha, para a conta dar perto do que se espera.
  const washer = spot(-1, -2);
  set(washer, 'frg:ore_washer[facing=south]');
  merge(washer, `Circuit:1,${WATER}`);
  load(washer, 0, 'crushed_native_copper', 64);
  // Um nono e pouco: duas pilhas, para distinguir azar de defeito.
  const spinners = [spot(0, -2), spot(2, -2)];
  for (const at of spinners) { set(at, 'frg:centrifuge[facing=south]'); load(at, 0, 'pure_sphalerite_dust', 64); }
  const heater = spot(1, -2);
  set(heater, 'frg:thermal_centrifuge[facing=south]');
  load(heater, 0, 'crushed_sphalerite', 2);
  // Uma com as tres saidas ocupadas, e uma com um bau do lado por onde ela entrega.
  const full3 = spot(3, -2);
  set(full3, 'frg:ore_washer[facing=south]');
  merge(full3, `Circuit:1,${WATER}`);
  ['minecraft:dirt', 'minecraft:gravel', 'minecraft:sand'].forEach((item, at) => load(full3, 1 + at, item));
  load(full3, 0, 'crushed_mica');
  const giver = spot(5, -2);
  set([giver[0] + 1, y, giver[2]], 'minecraft:chest');
  set(giver, 'frg:ore_washer[facing=south,exit=east]');
  merge(giver, `Circuit:1,${WATER}`);
  load(giver, 0, 'crushed_native_gold', 12);
  command(`tp @s ${x + 0.5} ${y + 2} ${z + 1.5} 180 35`);
  wait(5);
  const all = [...Object.values(JOBS).map(([at]) => at), extractor, washer, ...spinners, heater, full3, giver];
  // Uma carga dura 68 ticks a 30 EU. Parado, o mundo nao a gasta enquanto as outras se enchem.
  command('tick freeze');
  for (let round = 0; round < 15; round += 1) { for (const at of all) merge(at, 'Energy:2048'); game.sprint(60); if (round === 1) view('machines'); }
  // A lavadora gasta 15 EU por tick e a centrifuga, 5: a mesma carga dura o dobro. A termica ja acabou.
  const slow = [washer, ...spinners, heater];
  for (let round = 0; round < 60 && slow.some((at) => Object.keys(held(at)).some((item) => /crushed|pure/.test(item)) || number(at, 'Progress') > 0); round += 1) {
    for (const at of slow) merge(at, 'Energy:2048');
    game.sprint(130);
  }
  command('tick unfreeze');
  const wrong = Object.entries(JOBS).map(([name, [at, , , , made]]) => [name, held(at), made]).filter(([, got, made]) => !same(got, made));
  check('cada receita da o que a referencia diz', !wrong.length, wrong);

  // Da sorte: um terco de 64 e 21, e um nono de 128, 14. A folga e de quatro desvios.
  const [bath, first, second, hot] = slow.map((at) => held(at));
  const gallium = (first.gallium_dust ?? 0) + (second.gallium_dust ?? 0);
  check('a lavadora da 64 lavados, 64 pos de pedra e cobalto em um terco das vezes', bath.washed_native_copper === 64 && bath.stone_dust === 64 && bath.cobalt_dust >= 6 && bath.cobalt_dust <= 36 && Object.keys(bath).length === 3, bath);
  check('e gasta 100 mB de agua em cada um', number(washer, 'fluids[0].Amount') === 8000 - 6400, number(washer, 'fluids[0].Amount'));
  check('duas centrifugas dao 128 pos limpos e galio em um nono das vezes', first.sphalerite_dust === 64 && second.sphalerite_dust === 64 && gallium >= 2 && gallium <= 28, [first, second]);
  check('a termica da o refinado e o po de pedra, e galio quando ha sorte', hot.refined_sphalerite === 2 && hot.stone_dust === 2 && (hot.gallium_dust ?? 0) <= 2, hot);
  check('com as tres saidas ocupadas ela nao comeca', held(full3).crushed_mica === 1 && number(full3, 'fluids[0].Amount') === 8000, held(full3));
  const chest = held([giver[0] + 1, y, giver[2]]);
  check('pelo lado aberto as tres saidas vao ao bau', chest.washed_native_gold === 12 && chest.stone_dust === 12 && !Object.keys(held(giver)).length, { bau: chest, maquina: held(giver) });

  // As telas.
  const screen = (at, what) => { call(['interact', ...at, 'south']); wait(5); picture(what); const slots = (call(['screen']).slots ?? []).length; call(['close']); wait(5); return slots; };
  command(`tp @s ${washer[0] + 0.5} ${y} ${washer[2] + 2.5} 180 20`);
  wait(5);
  call(['select', game.emptySlot()]);
  const slots = [screen(washer, 'washer'), screen(spinners[0], 'centrifuge'), screen(heater, 'thermal')];
  check('cada tela tem um espaco de entrada e tres de saida', slots.every((seen) => seen === 40), slots);
  // Parada com minerio dentro, a tela diz por que: saida cheia, outro circuito, falta de liquido.
  command(`tp @s ${full3[0] + 0.5} ${y} ${full3[2] + 2.5} 180 20`);
  wait(5);
  screen(full3, 'full');
  // O circuito muda antes de a saida esvaziar: com o 1, ela recomecaria na hora.
  merge(full3, 'Circuit:7');
  for (let slot = 1; slot < 4; slot += 1) load(full3, slot, 'minecraft:air', 1);
  wait(5);
  screen(full3, 'other-circuit');
  merge(full3, 'Circuit:1,fluids:[{Fluid:"minecraft:water",Amount:50}]');
  wait(5);
  screen(full3, 'dry');
  check('com outro circuito ou pouca agua ela nao gasta nada', held(full3).crushed_mica === 1 && number(full3, 'fluids[0].Amount') === 50, held(full3));

  // O po largado na agua sai limpo.
  const pool = [x + 2, y - 1, z + 3];
  command(`fill ${pool[0] - 1} ${y - 2} ${pool[2] - 1} ${pool[0] + 1} ${y - 1} ${pool[2] + 1} minecraft:stone`);
  set(pool, 'minecraft:water');
  for (const item of ['impure_native_silver_dust', 'pure_cassiterite_dust']) command(`summon minecraft:item ${pool[0] + 0.5} ${y - 0.4} ${pool[2] + 0.5} {Item:{id:"frg:${item}",count:7},PickupDelay:32767}`);
  const thrown = () => Object.fromEntries(call(['entities', 12, 'item']).entities.map(({ item }) => [item.item.replace('frg:', ''), item.count]));
  const clean = game.until(() => { const seen = thrown(); return seen.native_silver_dust && seen.cassiterite_dust && seen; }, 100) || thrown();
  check('o po impuro e o puro largados na agua saem limpos', clean.native_silver_dust === 7 && clean.cassiterite_dust === 7, clean);

  // Os itens, em duas telas.
  command('kill @e[type=item]');
  for (const [at, items] of [
    ['forms', ['native_copper', 'sphalerite', 'hematite', 'garnierite', 'native_gold', 'cobaltite'].flatMap((ore) => [`crushed_${ore}`, `washed_${ore}`, `refined_${ore}`, `impure_${ore}_dust`, `pure_${ore}_dust`, `${ore}_dust`])],
    ['products', ['cobalt', 'nickel', 'gallium', 'yellow_garnet', 'calcium', 'goethite', 'iron', 'lead', 'tin', 'potassium', 'aluminium', 'silicon', 'stone', 'arsenic', 'realgar', 'gallium_arsenide', 'small_gallium_arsenide'].map((name) => `${name}_dust`).concat(['realgar', 'poor_realgar', 'normal_realgar', 'rich_realgar', 'realgar_ore', 'small_realgar', 'copper_fine_wire', 'diode', 'molten_glass_bucket', ...ORDER.slice(0, 3)])],
  ]) {
    command('clear @s');
    for (const item of items) call(['give', full(item), 1]);
    call(['open-inventory']);
    wait(10);
    picture(at);
    call(['close']);
    wait(5);
  }
}, { draws: true });
