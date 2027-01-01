// A media tensao, no jogo de verdade: as doze pecas na bancada, as receitas novas em cada maquina,
// quatro turbinas de baixa tensao que um transformador junta para o eletrolisador de media, a turbina
// de media que outro transformador parte para uma trefila, o cabo de estanho que pega fogo e a
// maquina de baixa tensao que explode. Grava imagens.
// Uso: node tools/ingame/medium-voltage.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { DRIVER, RECIPES, full } from './bench.mjs';
import { play } from './harness.mjs';

const ORDER = ['mv_machine_casing', 'mv_machine_hull', 'aluminium_huge_pipe', 'mv_electric_motor', 'magnalium_bolt', 'magnalium_screw', 'magnalium_ring', 'magnalium_rotor', 'polarizer', 'lv_transformer', 'mv_electrolyzer', 'mv_steam_turbine'];
const SCREEN = [176, 166];
/** O meio do tanque de hidrogenio do eletrolisador e o dos dois mostradores da turbina, em src. */
const [HYDROGEN, STEAM, POWER] = [[142, 56], [72, 40], [104, 40]];
/** O que um pacote de 128 V perde em dois cabos de cobre, e a reserva de cada tensao. */
const [ARRIVES, LOW, MEDIUM] = [128 - 2 * 2, 2048, 8192];

await play('medium-voltage', (game, [x, y, z]) => {
  const { call, check, command, count, wait } = game;
  const set = (at, block) => { command(`setblock ${at.join(' ')} ${block}`); wait(2); };
  const picture = (what) => call(['screenshot', join(game.home, `medium-voltage-${what}-${game.stamp}.png`)]);
  const view = (what) => { call(['key', 'f1', 'tap']); wait(5); picture(what); call(['key', 'f1', 'tap']); wait(5); };
  const read = (at, path) => (command(`data get block ${at.join(' ')} ${path}`).chat ?? []).join(' ').match(/block data: (.*)/)?.[1];
  const number = (at, path) => Number(/-?\d+/.exec(read(at, path) ?? '')?.[0] ?? 0);
  const held = (at) => {
    const found = {};
    for (const [entry] of (read(at, 'Items') ?? '').matchAll(/\{[^{}]*\}/g)) {
      const item = /id: "([^"]+)"/.exec(entry)?.[1].replace('frg:', '');
      found[item] = (found[item] ?? 0) + Number(/count: (\d+)/i.exec(entry)?.[1] ?? 1);
    }
    return found;
  };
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
  const tanks = (...list) => `fluids:[${list.map((entry) => (entry ? `{Fluid:"${entry[0].includes(':') ? entry[0] : full(entry[0])}",Amount:${entry[1]}}` : '{Fluid:"minecraft:empty",Amount:0}')).join(',')}]`;
  const same = (got, asked) => Object.keys({ ...got, ...asked }).every((name) => got[name] === asked[name]);
  const stand = (...to) => { command(`tp @s ${to.join(' ')}`); wait(5); };
  /** Um bloco invisivel embaixo, para quem olha do alto nao cair antes da imagem. */
  const perch = (px, py, pz, yaw, pitch) => { set([px, py, pz].map(Math.floor).map((axis, at) => axis - (at === 1)), 'minecraft:barrier'); stand(px, py, pz, yaw, pitch); };
  const is = (at, name) => game.block(at).includes(`frg:${name}`);
  const isUp = (at) => /up\\?"?\s*[:=]\s*\\?"?true/.test(game.block(at));

  // Da bancada.
  command('gamemode survival');
  const bench = [x - 2, y, z - 2];
  set(bench, 'minecraft:crafting_table');
  stand(x - 1.5, y, z + 0.2, 180, 40);
  const broken = [];
  for (const result of ORDER) {
    command('clear @s');
    const [amount, grid] = RECIPES[result];
    game.give(...grid.map(([item, slots]) => [full(item), slots.length]));
    game.click(bench);
    wait(4);
    for (const [item, slots] of grid) game.fill(full(item), slots);
    game.craft();
    if (count(full(result)) !== amount) broken.push(result);
  }
  check('as doze pecas de media tensao saem da bancada', !broken.length, broken);
  command('clear @s');
  command('gamemode creative');
  set(bench, 'minecraft:air');
  command(`fill ${x - 12} ${y - 1} ${z - 9} ${x + 16} ${y - 1} ${z + 7} minecraft:stone`);
  wait(5);

  // Cada receita nova, longe das turbinas, com a energia por comando. Um vao entre as maquinas, para
  // o gas de uma nao ir para a outra.
  const spot = (dx) => [x + dx, y, z - 7];
  const JOBS = {
    'aco magnetico': [spot(-10), 'polarizer', '', [['steel_rod', 1]], { magnetic_steel_rod: 1 }],
    'haste de aluminio': [spot(-8), 'lathe', '', [['aluminium_ingot', 1]], { aluminium_rod: 2 }],
    'chapa dupla': [spot(-6), 'forming_press', '', [['aluminium_plate', 2], ['flux', 1]], { aluminium_double_plate: 1 }],
    safira: [spot(-4), 'macerator', '', [['sapphire', 1]], { sapphire_dust: 1 }],
    magnesio: [spot(-2), 'electrolyzer', '', [['magnesia', 2]], { magnesium_dust: 1 }, { oxygen: 1000 }],
    aluminio: [spot(0), 'electrolyzer', '', [['sapphire_dust', 5]], { aluminium_dust: 2 }, { oxygen: 3000 }],
    magnalio: [spot(2), 'alloy_smelter', '', [['magnesium_dust', 1], ['aluminium_dust', 2]], { magnalium_ingot: 3 }],
    chapa: [spot(4), 'bender', 'Circuit:1', [['magnalium_ingot', 1]], { magnalium_plate: 1 }],
    'terra de pisao': [spot(6), 'mv_electrolyzer', '', [['fullers_earth_dust', 25]], { magnesium_dust: 2, silicon_dust: 4 }, { oxygen: 14000, hydrogen: 4000 }],
    cabo: [spot(8), 'assembler', tanks(['rubber', 144]), [['copper_wire', 1]], { copper_cable: 1 }],
    motor: [spot(10), 'assembler', '', [['copper_cable', 2], ['aluminium_rod', 2], ['magnetic_steel_rod', 1], ['cupronickel_double_wire', 4]], { mv_electric_motor: 1 }],
    caixa: [[x + 12, y, z - 7], 'assembler', 'Circuit:8', [['aluminium_plate', 8]], { mv_machine_casing: 1 }],
    carcaca: [[x + 14, y, z - 7], 'assembler', tanks(['bakelite', 576]), [['mv_machine_casing', 1], ['copper_cable', 2]], { mv_machine_hull: 1 }],
    transformador: [[x + 12, y, z - 5], 'assembler', '', [['lv_machine_hull', 1], ['copper_cable', 1], ['tin_cable', 4]], { lv_transformer: 1 }],
  };
  command('tick freeze');
  for (const [at, block, nbt, items] of Object.values(JOBS)) {
    set(at, `frg:${block}[facing=south]`);
    if (nbt) merge(at, nbt);
    items.forEach(([item, amount], slot) => load(at, slot, item, amount));
  }
  const charge = () => { for (const [at, block] of Object.values(JOBS)) merge(at, `Energy:${block.startsWith('mv_') ? MEDIUM : LOW}`); };

  // Sobe: tres turbinas encostadas e uma por um cabo, o transformador, dois cabos de cobre e o
  // eletrolisador.
  const up = [x - 1, y, z - 3];
  const [top, mill] = [[x - 1, y + 1, z - 3], [x + 2, y, z - 3]];
  const copper = [[x, y, z - 3], [x + 1, y, z - 3]];
  const turbines = [[[x - 2, y, z - 3], 'east'], [[x - 1, y, z - 4], 'south'], [[x - 1, y, z - 2], 'north'], [[x - 2, y + 1, z - 3], 'east']];
  set(up, 'frg:lv_transformer[facing=east]');
  const fresh = isUp(up);
  command('clear @s');
  game.give([full(DRIVER), 1]);
  stand(x - 0.5, y + 1, z - 0.6, 180, 50);
  call(['select', full(DRIVER)]);
  call(['interact', ...up, 'up']);
  wait(5);
  const told = game.message(/Up to 128 V.*/)?.[0];
  check('a chave de fenda faz o transformador subir a tensao, e ele avisa', !fresh && isUp(up) && Boolean(told), { antes: fresh, depois: isUp(up), aviso: told });
  for (const at of copper) set(at, 'frg:copper_cable');
  set(mill, 'frg:mv_electrolyzer[facing=south]');
  set(top, 'frg:tin_cable');
  for (const [at, facing] of turbines) { set(at, `frg:steam_turbine[facing=${facing}]`); merge(at, tanks(['steam', 16000])); }

  // Desce: a turbina de media tensao, um cabo de cobre, o transformador e uma trefila.
  const [big, lead, down, wiremill] = [-9, -8, -7, -6].map((dx) => [x + dx, y, z - 3]);
  set(big, 'frg:mv_steam_turbine[facing=east]');
  merge(big, tanks(['steam', 32000]));
  set(lead, 'frg:copper_cable');
  set(down, 'frg:lv_transformer[facing=west]');
  set(wiremill, 'frg:wiremill[facing=south]');

  charge();
  game.sprint(40);
  const arrived = number(mill, 'Energy');
  check('quatro turbinas de 32 V chegam ao eletrolisador como um pacote de 128 V por tick', arrived % ARRIVES === 0 && arrived >= 30 * ARRIVES && arrived <= 40 * ARRIVES, { energia: arrived, pacotes: arrived / ARRIVES });
  const split = number(wiremill, 'Energy');
  check('e uma turbina de media tensao chega a trefila em pacotes de 32 V', is(wiremill, 'wiremill') && split % 32 === 0 && split >= 30 * 32, { energia: split });
  const spent = 32000 - (liquids(big).steam ?? 0);
  check('com a fila parada, ela so gasta o vapor da energia que guarda', spent > 0 && spent < 32000, { vapor: spent, energia: number(big, 'Energy') });
  perch(x - 3.5, y + 3, z + 3.5, 180, 30);
  view('lines');
  perch(x + 1.5, y + 3, z - 0.5, 135, 48);
  view('transformer');

  // A mica, com a energia das turbinas.
  load(mill, 0, 'mica_dust', 19);
  const split_mica = { aluminium_dust: 3, silicon_dust: 3, potassium_dust: 1 };
  const ready = () => same(held(mill), split_mica) && Object.values(JOBS).every(([at, , , , asked]) => same(held(at), asked));
  for (let round = 0; round < 12 && !ready(); round += 1) { charge(); game.sprint(60); }
  check('dezenove micas viram aluminio, silicio e potassio, so com o vapor', same(held(mill), split_mica) && same(liquids(mill), { oxygen: 10000 }), { itens: held(mill), tanques: liquids(mill) });
  const wrong = Object.entries(JOBS).filter(([, [at, , , , asked, gas]]) => !same(held(at), asked) || !same(liquids(at), gas ?? {})).map(([name, [at, , , , asked, gas]]) => [name, held(at), liquids(at), asked, gas]);
  check('cada receita nova da o que a referencia diz', !wrong.length, wrong);

  // As telas. Um tanque com mais do que cabe em um numero do menu. A tela so muda com o mundo andando.
  const open = (at) => { stand(at[0] + 0.5, y, at[2] + 2.5, 180, 20); call(['select', game.emptySlot()]); call(['interact', ...at, 'south']); wait(5); };
  const close = () => { call(['close']); wait(5); };
  merge(mill, `Energy:${MEDIUM},${tanks(['minecraft:water', 47000], ['oxygen', 10000], ['hydrogen', 40123])}`);
  game.sprint(2);
  open(mill);
  game.press(SCREEN, HYDROGEN);
  wait(4);
  picture('electrolyzer');
  const slots = (call(['screen']).slots ?? []).length;
  close();
  check('a tela do eletrolisador tem quatro espacos', slots === 40, slots);
  merge(big, tanks(['steam', 31999]));
  game.sprint(2);
  open(big);
  game.press(SCREEN, STEAM);
  wait(4);
  picture('turbine');
  game.press(SCREEN, POWER);
  wait(4);
  picture('turbine-power');
  close();
  command('tick unfreeze');

  const places = [up, big, mill];
  const state = () => JSON.stringify(places.map((at) => [isUp(at), liquids(at).steam ?? 0, held(at)]));
  command('tick freeze');
  const before = state();
  game.reopen();
  check('mundo reaberto, o sentido, o vapor e os itens estao como antes', isUp(up) && !isUp(down) && before === state(), { before, after: state() });
  command('tick freeze');

  // O cabo de estanho leva 32 V: com 128 V ele esquenta ate pegar fogo.
  const row = (dx, ...blocks) => blocks.map((block, at) => { const place = [x + dx + at, y, z + 4]; set(place, `frg:${block}`); return place; });
  const [feeder, tin, safe] = row(-9, 'mv_steam_turbine[facing=east]', 'tin_cable', 'mv_electrolyzer[facing=south]');
  merge(feeder, tanks(['steam', 32000]));
  perch(x - 7.5, y + 2, z + 6.5, 180, 45);
  game.sprint(60);
  const early = is(tin, 'tin_cable');
  game.sprint(40);
  const late = game.block(tin);
  check('o cabo de estanho aguenta uns tres segundos de 128 V e pega fogo', early && !late.includes('tin_cable'), { antes: early, depois: late.slice(0, 120) });
  check('e a maquina do outro lado so recebeu 32 V por pacote', is(safe, 'mv_electrolyzer') && number(safe, 'Energy') > 0 && number(safe, 'Energy') < 100 * 32, number(safe, 'Energy'));
  view('burnt');

  // E a maquina de baixa tensao explode.
  const [source, wire, victim] = row(8, 'mv_steam_turbine[facing=east]', 'copper_cable', 'wiremill[facing=south]');
  perch(x + 9.5, y + 5, z - 2.5, 0, 45);
  view('before');
  merge(source, tanks(['steam', 32000]));
  game.sprint(20);
  const left = [victim, wire, source].map((at) => /wiremill|copper_cable|mv_steam_turbine/.test(game.block(at)));
  check('a trefila explode ao receber 128 V, e leva o que esta em volta', !left.some(Boolean), { trefila: left[0], cabo: left[1], turbina: left[2] });
  view('after');
  command('tick unfreeze');

  command('gamemode survival');
  command('clear @s');
  for (const item of [...ORDER, 'copper_cable', 'aluminium_rod', 'magnetic_steel_rod', 'aluminium_double_plate', 'magnesium_dust', 'sapphire_dust', 'magnalium_ingot', 'magnalium_plate', 'magnalium_rod']) call(['give', full(item), 1]);
  call(['open-inventory']);
  wait(10);
  picture('items');
  close();
}, { draws: true });
