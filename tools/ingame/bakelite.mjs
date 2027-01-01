// Do creosoto ao circuito de media tensao, no jogo de verdade: a destilaria, o eletrolisador e a
// prensa de moldar na bancada, sete maquinas encostadas que passam os liquidos uma a outra ate a
// chapa de baquelite, a sobra que transborda, a placa fenolica na mesa de artesao e o circuito no
// braco. Grava imagens.
// Uso: node tools/ingame/bakelite.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { CRAFTS, CUTTER, DRIVER, RECIPES, carve, full } from './bench.mjs';
import { play } from './harness.mjs';

const ORDER = ['distillery', 'electrolyzer', 'forming_press'];
const SCREEN = [176, 166];
/** O meio dos dois tanques de entrada, em src/electric.rs. */
const [UPPER, LOWER] = [[30, 29], [30, 56]];
const [PRINTED, HALF, GOOD, BUCKET] = ['phenolic_printed_circuit_board', 'unfinished_good_electronic_circuit', 'good_electronic_circuit', 'minecraft:bucket'].map(full);
const PARTS = ['diode', 'diode', 'copper_wire', 'copper_wire', 'basic_electronic_circuit', 'basic_electronic_circuit', 'basic_electronic_circuit', 'steel_plate'];

await play('bakelite', (game, [x, y, z]) => {
  const { call, check, command, count, wait } = game;
  const set = (at, block) => { command(`setblock ${at.join(' ')} ${block}`); wait(2); };
  const picture = (what) => call(['screenshot', join(game.home, `bakelite-${what}-${game.stamp}.png`)]);
  const view = (what) => { call(['key', 'f1', 'tap']); wait(5); picture(what); call(['key', 'f1', 'tap']); wait(5); };
  const read = (at, path) => (command(`data get block ${at.join(' ')} ${path}`).chat ?? []).join(' ').match(/block data: (.*)/)?.[1];
  const number = (at, path) => Number(/-?\d+/.exec(read(at, path) ?? '')?.[0] ?? NaN);
  const held = (at) => {
    const found = {};
    for (const [entry] of (read(at, 'Items') ?? '').matchAll(/\{[^{}]*\}/g)) {
      const item = /id: "([^"]+)"/.exec(entry)?.[1].replace('frg:', '');
      found[item] = (found[item] ?? 0) + Number(/count: (\d+)/i.exec(entry)?.[1] ?? 1);
    }
    return found;
  };
  /** Os liquidos de um bloco: { liquido: mB }. */
  const liquids = (at) => {
    const found = {};
    for (const [entry] of (read(at, 'fluids') ?? '').matchAll(/\{[^{}]*\}/g)) {
      const mb = Number(/Amount: (\d+)/.exec(entry)?.[1] ?? 0);
      if (mb) found[/Fluid: "[a-z]+:([^"]+)"/.exec(entry)?.[1]] = mb;
    }
    return found;
  };
  const load = (at, slot, item, amount = 1) => command(`item replace block ${at.join(' ')} container.${slot} with ${full(item)} ${amount}`);
  const merge = (at, data) => command(`data merge block ${at.join(' ')} {${data}}`);
  /** Os tanques de uma maquina, na ordem dela: pares [liquido, mB], ou `null` para um vazio. */
  const tanks = (...list) => `fluids:[${list.map((entry) => (entry ? `{Fluid:"${entry[0].includes(':') ? entry[0] : full(entry[0])}",Amount:${entry[1]}}` : '{Fluid:"minecraft:empty",Amount:0}')).join(',')}]`;
  const same = (got, asked) => Object.keys({ ...got, ...asked }).every((name) => got[name] === asked[name]);
  const stand = (...to) => { command(`tp @s ${to.join(' ')}`); wait(5); };

  // Da bancada.
  command('gamemode survival');
  const bench = [x - 2, y, z - 2];
  set(bench, 'minecraft:crafting_table');
  stand(x - 1.5, y, z + 0.2, 180, 40);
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
  check('a destilaria, o eletrolisador e a prensa de moldar saem da bancada', !broken.length, broken);
  command('clear @s');
  set(bench, 'minecraft:air');

  // A linha: cada maquina so encosta na que usa o que ela faz. Duas ficam em cima dos reatores. O que
  // levaria dezenas de voltas ja vem quase cheio, e a ultima volta e delas.
  const line = { metano: [x - 3, y, z - 3], formaldeido: [x - 2, y, z - 3], resina: [x - 1, y, z - 3], misturador: [x, y, z - 3], solidificador: [x + 1, y, z - 3], agua: [x - 2, y + 1, z - 3], fenol: [x - 1, y + 1, z - 3] };
  const LINE = [
    [line.solidificador, 'fluid_solidifier', '', [['plate_mold', 1]]],
    [line.misturador, 'mixer', '', [['treated_chipboard_composite', 6]]],
    [line.resina, 'chemical_reactor', tanks(['phenol', 475], null, null, null), [['sodium_hydroxide_dust', 1]]],
    [line.formaldeido, 'chemical_reactor', `Circuit:1,${tanks(['methane', 950], null, null, null)}`, []],
    [line.metano, 'distillery', `Circuit:4,${tanks(['creosote', 200], null)}`, []],
    [line.fenol, 'distillery', `Circuit:2,${tanks(['creosote', 500], null)}`, []],
    [line.agua, 'electrolyzer', tanks(['minecraft:water', 1000], null, null), []],
  ];
  // Cada receita que nao esta na linha.
  const spot = (dx) => [x + dx, y, z - 1];
  const JOBS = {
    'soda caustica': [spot(-4), 'distillery', tanks(['lye', 1000], null), [], { sodium_hydroxide_dust: 1 }],
    'madeira moida': [spot(-3), 'macerator', '', [['treated_wood', 2]], { treated_wood_dust: 2 }],
    aglomerado: [spot(-2), 'mixer', '', [['treated_wood_dust', 4], ['sticky_resin', 1]], { treated_chipboard_composite: 4 }],
    folha: [spot(-1), 'bender', 'Circuit:1', [['bakelite_plate', 1]], { bakelite_foil: 4 }],
    'fio de prata': [spot(0), 'wiremill', 'Circuit:1', [['silver_ingot', 1]], { silver_wire: 2 }],
    'fio de ouro': [spot(1), 'wiremill', 'Circuit:1', [['minecraft:gold_ingot', 1]], { gold_wire: 2 }],
    'haste longa': [spot(2), 'forge_hammer', '', [['copper_rod', 2]], { copper_long_rod: 1 }],
    mola: [spot(3), 'bender', 'Circuit:1', [['copper_long_rod', 1]], { copper_spring: 1 }],
    'placa fenolica': [spot(4), 'forming_press', '', [['bakelite_foil', 2], ['minecraft:paper', 2], ['resin_circuit_board', 1]], { phenolic_circuit_board: 1 }],
  };
  // A sobra: um com o hidrogenio quase cheio, no fim de uma volta, e um com o oxigenio quase cheio. Os
  // tanques dele sao de 32 baldes.
  const [spills, waits] = [[x + 3, y, z - 3], [x + 4, y + 1, z - 3]];
  const WATER = 'gtceu:electrolyzer/water_electrolysis';
  const LEFT = [
    [spills, 'electrolyzer', `Recipe:"${WATER}",Progress:1490,${tanks(null, null, ['hydrogen', 31500])}`, []],
    [waits, 'electrolyzer', tanks(['minecraft:water', 1000], ['oxygen', 31500], null), []],
  ];
  const ALL = [...LINE, ...Object.values(JOBS), ...LEFT];
  command('tick freeze');
  for (const [at, block] of ALL) set(at, `frg:${block}[facing=south]`);
  for (const [at, , nbt, items] of ALL) {
    if (nbt) merge(at, nbt);
    items.forEach(([item, amount], slot) => load(at, slot, item, amount));
  }
  stand(x + 0.5, y + 1, z + 3.5, 180, 25);
  // Uma carga dura 68 ticks a 30 EU. Parado, o mundo nao a gasta enquanto as outras se enchem.
  const made = () => held(line.solidificador).bakelite_plate === 6 && Object.values(JOBS).every(([at, , , , asked]) => same(held(at), asked));
  for (let round = 0; round < 60 && !made(); round += 1) {
    for (const [at] of ALL) merge(at, 'Energy:2048');
    game.sprint(65);
    if (round === 1) { view('machines'); stand(x - 0.5, y + 2.2, z - 0.4, 180, 35); view('line'); }
  }
  const wrong = Object.entries(JOBS).map(([name, [at, , , , asked]]) => [name, held(at), liquids(at), asked]).filter(([, got, , asked]) => !same(got, asked));
  check('cada receita solta da o que a referencia diz', !wrong.length, wrong);
  check('do creosoto e da agua saem seis chapas de baquelite, sem ninguem mexer', same(held(line.solidificador), { plate_mold: 1, bakelite_plate: 6 }), held(line.solidificador));
  const rest = Object.fromEntries(Object.entries(line).map(([name, at]) => [name, liquids(at)]));
  const asked = { metano: {}, formaldeido: { hydrogen: 2000 }, resina: {}, misturador: { phenolic_resin: 136 }, solidificador: {}, agua: { hydrogen: 2000 }, fenol: {} };
  check('o que sobra em cada tanque fecha a conta', Object.keys(asked).every((name) => same(rest[name], asked[name])), rest);
  check('a soda caustica nao se gasta, e o aglomerado vai um por chapa', held(line.resina).sodium_hydroxide_dust === 1 && !held(line.misturador).treated_chipboard_composite, [held(line.resina), held(line.misturador)]);
  check('o hidrogenio que nao cabe se perde, e o eletrolisador termina', same(liquids(spills), { oxygen: 1000, hydrogen: 32000 }), liquids(spills));
  check('sem lugar para o oxigenio ele nem comeca', same(liquids(waits), { water: 1000, oxygen: 31500 }), liquids(waits));
  command('tick unfreeze');

  // As telas. Parado, cada um diz por que.
  const open = (at) => { stand(at[0] + 0.5, y, at[2] + 2.5, 180, 20); call(['select', game.emptySlot()]); call(['interact', ...at, 'south']); wait(5); };
  const screen = (at, what, over) => { open(at); if (over) { game.press(SCREEN, over); wait(4); } picture(what); const slots = (call(['screen']).slots ?? []).length; call(['close']); wait(5); return slots; };
  const still = JOBS['soda caustica'][0];
  merge(still, `Circuit:0,Energy:2048,${tanks(['creosote', 3000], ['methane', 1500])}`);
  const slots = [screen(still, 'distillery', [88, 61]), screen(waits, 'electrolyzer'), screen(line.misturador, 'mixer'), screen(JOBS['placa fenolica'][0], 'press')];
  check('a destilaria mostra so a saida, e o eletrolisador, a entrada e as tres saidas', slots.join() === '37,40,46,46', slots);
  const reactor = line.formaldeido;
  merge(reactor, tanks(['methane', 3000], ['oxygen', 500], ['formaldehyde', 2000], ['hydrogen', 4000]));
  open(reactor);
  game.press(SCREEN, LOWER);
  wait(4);
  picture('reactor');
  const untouched = same(liquids(reactor), { methane: 3000, oxygen: 500, hydrogen: 4000, formaldehyde: 2000 }) || liquids(reactor);
  game.press(SCREEN, UPPER, 'right');
  wait(10);
  const thrown = liquids(reactor);
  call(['close']);
  wait(5);
  check('o clique direito no tanque joga fora o metano, e so ele', thrown.methane === undefined && thrown.oxygen === 500 && thrown.hydrogen === 4000, { antes: untouched, depois: thrown });

  // Os baldes: o creosoto entra, e o oxigenio sai antes da sobra.
  command('clear @s');
  merge(still, tanks(null, null));
  game.give(['frg:creosote_bucket', 1]);
  stand(still[0] + 0.5, y, still[2] + 1.8, 180, 30);
  call(['select', 'frg:creosote_bucket']);
  call(['interact', ...still, 'south']);
  wait(5);
  check('o balde de creosoto enche a destilaria', liquids(still).creosote === 1000 && count(BUCKET) === 1, { tanque: liquids(still), baldes: count(BUCKET) });
  stand(spills[0] + 0.5, y, spills[2] + 1.8, 180, 30);
  call(['select', BUCKET]);
  call(['interact', ...spills, 'south']);
  wait(5);
  check('e um balde vazio leva o oxigenio', count('frg:oxygen_bucket') === 1 && liquids(spills).oxygen === undefined && liquids(spills).hydrogen === 32000, { balde: count('frg:oxygen_bucket'), tanque: liquids(spills) });

  // A placa impressa, na mesa de artesao, com fios de prata.
  command('clear @s');
  const table = [x - 1, y, z + 2];
  set(table, 'frg:artisan_table');
  stand(x - 0.5, y, z + 4.4, 180, 40);
  const { materials } = CRAFTS.phenolic_printed_circuit_board;
  game.give(...materials.map(([item, amount]) => [full(item), amount]), [full(DRIVER), 1], [full(CUTTER), 1]);
  call(['interact', ...table, 'up']);
  wait(5);
  for (const item of [...materials.map(([name]) => name), DRIVER, CUTTER]) { call(['click-slot', game.slots().find((seen) => seen.item === full(item)).slot, 'shift']); wait(3); }
  carve(game, 'phenolic_printed_circuit_board', { keep: true });
  picture('table');
  call(['close']);
  wait(5);
  call(['interact', ...table, 'up']);
  wait(5);
  game.press([176, 204], [141, 84]);
  wait(5);
  call(['close']);
  wait(5);
  check('a mesa imprime a placa fenolica com oito fios de prata', count(PRINTED) === 1, count(PRINTED));

  // O circuito, no braco.
  const [depot, arm, side] = [[x + 3, y, z + 2], [x + 3, y + 2, z + 2], [x + 3, y + 2, z + 3]];
  for (const [at, block] of [[depot, 'frg:depot'], [arm, 'frg:deployer[facing=north]'], [side, 'frg:hand_crank[facing=south]']]) set(at, block);
  const items = () => read(depot, 'Items') ?? '';
  const missing = () => /damage": ?(\d)/.exec(items())?.[1] ?? '?';
  stand(x + 1.6, y, z + 4);
  call(['select', PRINTED]);
  call(['interact', ...depot, 'up']);
  wait(4);
  const steps = PARTS.map((part, at) => {
    command(`item replace block ${arm.join(' ')} container.0 with ${full(part)}`);
    merge(side, 'InUse:40');
    game.sprint(42);
    if (at === 3) picture('circuit');
    return missing();
  });
  check('oito pecas, na ordem, fecham o circuito de media tensao', steps.slice(0, 7).join() === '7,6,5,4,3,2,1' && items().includes(GOOD) && !items().includes(HALF), { faltam: steps, suporte: items() });

  const before = [reactor, line.misturador, spills].map((at) => JSON.stringify(liquids(at)));
  game.reopen();
  const after = [reactor, line.misturador, spills].map((at) => JSON.stringify(liquids(at)));
  check('mundo reaberto, os tanques estao como antes', before.join() === after.join(), { before, after });

  command('clear @s');
  for (const item of ['distillery', 'electrolyzer', 'forming_press', 'silver_wire', 'gold_wire', 'copper_long_rod', 'copper_spring', 'sodium_hydroxide_dust', 'treated_wood_dust', 'treated_chipboard_composite', 'bakelite_plate', 'bakelite_foil', 'phenolic_circuit_board', PRINTED, HALF, GOOD, ...['phenol', 'methane', 'oxygen', 'hydrogen', 'formaldehyde', 'phenolic_resin', 'bakelite'].map((fluid) => `${fluid}_bucket`)]) call(['give', full(item), 1]);
  call(['open-inventory']);
  wait(10);
  picture('items');
  call(['close']);
}, { draws: true });
